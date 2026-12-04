/*
* Copyright (c) 2026. caoccao.com Sam Cao
* All rights reserved.

* Licensed under the Apache License, Version 2.0 (the "License");
* you may not use this file except in compliance with the License.
* You may obtain a copy of the License at

* http://www.apache.org/licenses/LICENSE-2.0

* Unless required by applicable law or agreed to in writing, software
* distributed under the License is distributed on an "AS IS" BASIS,
* WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
* See the License for the specific language governing permissions and
* limitations under the License.
*/

//! Byte streams of NAL units (ITU-T H.264, annex B.1.1 and B.2; H.265 and H.266, annex B.2): leading zero bytes, then
//! NAL units, each behind a start code prefix 0x000001, whose headers H.264 sections 7.3.1 and 7.4.1, table 7-1,
//! H.265 sections 7.3.1.2 and 7.4.2.2, table 7-1, and H.266 sections 7.3.1.2 and 7.4.2.2, table 5, give. A run's units
//! have valid headers of types that are neither reserved nor unspecified, and no coded slice before the run's first
//! sequence parameter set, which the run must hold. The input's end ends the last NAL unit (annex B.2), so a unit whose
//! header the bytes hold is whole where the input ends after it, as the review of the G3.5 proposal asked.
//!
//! A NAL unit ends before the first byte-aligned 0x000000 or 0x000001 after its first byte (annex B.2,
//! `NumBytesInNALunit`), zero bytes may follow it up to the next start code prefix, and no NAL unit holds 0x000002, or
//! 0x000003 before a byte above 0x03 (H.264, section 7.4.1; H.265 and H.266, section 7.4.2). So a unit is searched for
//! its end from its header's first byte, and one whose end comes before its header does is ruled out, as the fourth
//! review of the proposal asked, which read `6E 80 00 00 01 68` after a sequence parameter set, a start code that
//! begins inside the extension that type 14 presumes, take its zero bytes as the header's and identify at `High`.

use crate::constants::video::{
  AVC_DEPTH_EXTENSION_LENGTH, AVC_DEPTH_TYPE, AVC_EXTENDED_TYPES, AVC_EXTENSION_LENGTH, AVC_INVALID_TYPES,
  AVC_NONZERO_REFERENCE_TYPES, AVC_REFERENCE_BITS, AVC_SEQUENCE_PARAMETER_SET, AVC_SLICE_TYPES, AVC_TYPE_BITS,
  AVC_ZERO_REFERENCE_TYPES, EMULATION_PREVENTION_BYTE, FORBIDDEN_THIRD_BYTE, HEVC_LAYER_BITS,
  HEVC_SEQUENCE_PARAMETER_SET, HEVC_STEP_TYPES, HEVC_SWITCHING_TYPES, HEVC_TYPE_BITS, HEVC_VALID_TYPES, HEVC_VCL_TYPES,
  HEVC_ZERO_TEMPORAL_TYPES, LARGEST_AVC_HEADER, NETWORK_ABSTRACTION_UNIT_RUN, START_CODE, START_CODE_ZEROS,
  TEMPORAL_BITS, TWO_BYTE_HEADER, VVC_LARGEST_LAYER, VVC_LAYER_BITS, VVC_SEQUENCE_PARAMETER_SET, VVC_TYPE_BITS,
  VVC_VALID_TYPES, VVC_VCL_TYPES, VVC_ZERO_TEMPORAL_TYPES,
};
use crate::evaluation::Evaluation;
use crate::fields::Fields;
use crate::input::Cut;
use crate::run::{Shape, Unit, run};
use crate::view::{View, sum};

/// What a NAL unit's header says, for the run's order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
  SequenceParameterSet,
  Slice,
  Other,
}

/// What a NAL unit's header gives: its kind, where the bytes read hold its type, and its length in bytes.
type Header = (Option<Kind>, usize);

/// H.264: NAL unit headers of one byte, or four or three with an extension.
pub fn h264(view: &View) -> Evaluation {
  byte_stream(view, 1, LARGEST_AVC_HEADER, avc_header)
}

/// H.265: two-byte NAL unit headers.
pub fn h265(view: &View) -> Evaluation {
  byte_stream(view, TWO_BYTE_HEADER, TWO_BYTE_HEADER, hevc_header)
}

/// H.266: two-byte NAL unit headers.
pub fn h266(view: &View) -> Evaluation {
  byte_stream(view, TWO_BYTE_HEADER, TWO_BYTE_HEADER, vvc_header)
}

/// `forbidden_zero_bit`, `nal_ref_idc` and `nal_unit_type`, with the rules of section 7.4.1 for `nal_ref_idc`, and
/// for the types 14, 20 and 21 the extension after them, of three bytes, or two where `avc_3d_extension_flag` is
/// set, whose bytes the unit must hold (section 7.3.1, `nalUnitHeaderBytes`).
fn avc_header(fields: &mut Fields) -> Header {
  fields.expect(1, 0);
  let reference = fields.read(AVC_REFERENCE_BITS);
  let kind = fields.read(AVC_TYPE_BITS);
  fields.check(kind.map(|kind| !AVC_INVALID_TYPES.contains(&kind)));
  fields.check(
    reference
      .zip(kind)
      .map(|(reference, kind)| reference != 0 || !AVC_NONZERO_REFERENCE_TYPES.contains(&kind)),
  );
  fields.check(
    reference
      .zip(kind)
      .map(|(reference, kind)| reference == 0 || !AVC_ZERO_REFERENCE_TYPES.contains(&kind)),
  );
  let mut length = 1_usize;
  if let Some(extended) = kind.filter(|kind| AVC_EXTENDED_TYPES.contains(kind)) {
    let flag = fields.read(1);
    let extension = if extended == AVC_DEPTH_TYPE && flag == Some(1) {
      AVC_DEPTH_EXTENSION_LENGTH
    } else {
      AVC_EXTENSION_LENGTH
    };
    // The flag's bit is the extension's first; the rest of its bytes must be there.
    let rest = extension
      .saturating_mul(usize::try_from(u8::BITS).unwrap_or_default())
      .saturating_sub(1);
    fields.skip(u32::try_from(rest).unwrap_or(u32::MAX));
    length = length.saturating_add(extension);
  }
  (
    kind.map(|kind| classify(kind == AVC_SEQUENCE_PARAMETER_SET, AVC_SLICE_TYPES.contains(&kind))),
    length,
  )
}

/// Records the rules of section 7.4.2.2 of H.265 and H.266 that a header alone decides for `nuh_temporal_id_plus1`:
/// not 0; 1, a `TemporalId` of 0, for the types of `zero`; and not 1 for those of `nonzero`.
fn temporal_rules(fields: &mut Fields, kind: Option<u32>, zero: &[u32], nonzero: &[u32]) {
  let temporal = fields.read(TEMPORAL_BITS);
  fields.check(temporal.map(|temporal| temporal != 0));
  fields.check(
    kind
      .zip(temporal)
      .map(|(kind, temporal)| !zero.contains(&kind) || temporal == 1),
  );
  fields.check(
    kind
      .zip(temporal)
      .map(|(kind, temporal)| !nonzero.contains(&kind) || temporal != 1),
  );
}

/// `forbidden_zero_bit`, `nal_unit_type`, `nuh_layer_id` and `nuh_temporal_id_plus1`, by the rules of section
/// 7.4.2.2 that the header decides: an STSA picture's `TemporalId` is not 0 in the base layer alone.
fn hevc_header(fields: &mut Fields) -> Header {
  fields.expect(1, 0);
  let kind = fields.read(HEVC_TYPE_BITS);
  fields.check(kind.map(|kind| HEVC_VALID_TYPES.contains(&kind)));
  let layer = fields.read(HEVC_LAYER_BITS);
  let base = layer == Some(0);
  let nonzero: Vec<u32> = HEVC_SWITCHING_TYPES
    .iter()
    .chain(HEVC_STEP_TYPES.iter().filter(|_| base))
    .copied()
    .collect();
  temporal_rules(fields, kind, HEVC_ZERO_TEMPORAL_TYPES, &nonzero);
  (
    kind.map(|kind| classify(kind == HEVC_SEQUENCE_PARAMETER_SET, HEVC_VCL_TYPES.contains(&kind))),
    TWO_BYTE_HEADER,
  )
}

/// `forbidden_zero_bit`, `nuh_reserved_zero_bit`, `nuh_layer_id` of at most 55, `nal_unit_type` and
/// `nuh_temporal_id_plus1`, by the rules of section 7.4.2.2 that the header decides.
fn vvc_header(fields: &mut Fields) -> Header {
  fields.expect(1, 0);
  fields.expect(1, 0);
  let layer = fields.read(VVC_LAYER_BITS);
  fields.check(layer.map(|layer| layer <= VVC_LARGEST_LAYER));
  let kind = fields.read(VVC_TYPE_BITS);
  fields.check(kind.map(|kind| VVC_VALID_TYPES.contains(&kind)));
  temporal_rules(fields, kind, VVC_ZERO_TEMPORAL_TYPES, &[]);
  (
    kind.map(|kind| classify(kind == VVC_SEQUENCE_PARAMETER_SET, VVC_VCL_TYPES.contains(&kind))),
    TWO_BYTE_HEADER,
  )
}

fn classify(sequence_parameter_set: bool, slice: bool) -> Kind {
  match (sequence_parameter_set, slice) {
    (true, _) => Kind::SequenceParameterSet,
    (false, true) => Kind::Slice,
    (false, false) => Kind::Other,
  }
}

/// What a search of a NAL unit's bytes for its end found.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Search {
  /// The unit ends before the three bytes at this offset, 0x000000 or 0x000001, whose third byte is the second.
  Ends(usize, u8),
  /// The bytes hold a sequence that no NAL unit holds.
  Forbidden,
  /// The bytes end first.
  Open,
}

/// Searches the bytes of a NAL unit, from its first, for where it ends.
fn search(bytes: &[u8]) -> Search {
  for index in 0..bytes.len() {
    let Some([0, 0, third]) = bytes.get(index..index.saturating_add(START_CODE.len())) else {
      continue;
    };
    let emulated = bytes.get(index.saturating_add(START_CODE.len()));
    match *third {
      0 | 1 => return Search::Ends(index, *third),
      FORBIDDEN_THIRD_BYTE => return Search::Forbidden,
      EMULATION_PREVENTION_BYTE if emulated.is_some_and(|next| *next > EMULATION_PREVENTION_BYTE) => {
        return Search::Forbidden;
      }
      _ => {}
    }
  }
  Search::Open
}

/// The NAL unit at `offset` of the run's unit `position`, whose header of `header_length` bytes was read whole, up
/// to the next unit's header: its end, any zero bytes after it, and the start code prefix. Where the input's end ends
/// it first, the next unit needs a start code prefix, or what its zero bytes leave of one, before its header.
fn network_abstraction_unit(view: &View, shape: &Shape, offset: usize, header_length: usize, position: usize) -> Unit {
  let bytes = view.rest(offset);
  let ended = view.cut_at(offset.saturating_add(bytes.len())) == Cut::InputEnd;
  match search(bytes) {
    Search::Forbidden => Unit::Invalid,
    Search::Ends(at, _) if at < header_length => Unit::Invalid,
    Search::Ends(at, 1) => Unit::Valid(at.saturating_add(START_CODE.len())),
    Search::Ends(at, _) => {
      let zeros = bytes
        .get(at..)
        .unwrap_or_default()
        .iter()
        .take_while(|byte| **byte == 0)
        .count();
      let next = at.saturating_add(zeros);
      match bytes.get(next) {
        Some(1) => Unit::Valid(next.saturating_add(1)),
        Some(_) => Unit::Invalid,
        None if ended => {
          shape.unterminated(position, 1);
          Unit::Valid(next)
        }
        None => Unit::Valid(next.saturating_add(1)),
      }
    }
    Search::Open if ended => {
      shape.unterminated(position, start_code_left(bytes));
      Unit::Valid(bytes.len())
    }
    Search::Open => Unit::Valid(bytes.len().saturating_add(start_code_left(bytes))),
  }
}

/// The bytes that complete a start code prefix after `rest`, which may end with its first zero bytes.
fn start_code_left(rest: &[u8]) -> usize {
  let zeros = rest.iter().rev().take_while(|byte| **byte == 0).count();
  START_CODE.len().saturating_sub(zeros.min(START_CODE_ZEROS))
}

/// Where the first NAL unit's header starts: after the leading zero bytes and the start code prefix, the zeros before
/// its two being leading zero bytes; while the bytes read are zeros alone, the least start that they allow.
fn first_header(view: &View) -> Result<usize, Evaluation> {
  let zeros = view.rest(0).iter().take_while(|byte| **byte == 0).count();
  if zeros == view.end() {
    return Ok(zeros.max(START_CODE_ZEROS).saturating_add(1));
  }
  let leading = zeros.checked_sub(START_CODE_ZEROS).ok_or(Evaluation::NoMatch)?;
  view.expect(leading, START_CODE)?;
  sum(leading, START_CODE.len())
}

/// A run of NAL units after the leading zero bytes: each header of at least `header_length` bytes and at most
/// `largest`, read by `header`, each unit up to the next start code prefix, or to the input's end, which ends the
/// last NAL unit (annex B.2), except the run's last, which counts by its header. Where a limit or the pinned prefix
/// ends the bytes read inside a unit, the unit is at least as long as the start code that it still needs, and a unit
/// whose header is cut short is at least its header and the next start code. A unit whose end begins inside its header
/// is no unit, where the bytes held show that end, the run's last unit's included. A unit whose type is read and is no
/// sequence parameter set is known to be of another kind, so that the run's last rules the run out where none came
/// before.
fn byte_stream(view: &View, header_length: usize, largest: usize, header: fn(&mut Fields) -> Header) -> Evaluation {
  let first = match first_header(view) {
    Ok(first) => first,
    Err(evaluation) => return evaluation,
  };
  let smallest = header_length.saturating_add(START_CODE.len());
  let shape = Shape::new(NETWORK_ABSTRACTION_UNIT_RUN, smallest, header_length)
    .requiring()
    .ended_by_the_input(header_length);
  let mut parameter_set = false;
  run(view, first, &shape, |view, offset, position| {
    let mut fields = Fields::at(view, offset, largest);
    let (kind, header_length) = header(&mut fields);
    if kind == Some(Kind::Slice) && !parameter_set {
      return Unit::Invalid;
    }
    if kind.is_some_and(|kind| kind != Kind::SequenceParameterSet) {
      shape.other(position);
    }
    let read = view.peek(offset, header_length.saturating_add(START_CODE_ZEROS));
    if matches!(search(read), Search::Forbidden) || matches!(search(read), Search::Ends(at, _) if at < header_length) {
      return Unit::Invalid;
    }
    let least = header_length.saturating_add(START_CODE.len());
    fields.verdict().unit(header_length, least, || {
      if kind == Some(Kind::SequenceParameterSet) {
        parameter_set = true;
        shape.hold(position);
      }
      if position.saturating_add(1) == NETWORK_ABSTRACTION_UNIT_RUN {
        return Unit::Valid(header_length);
      }
      network_abstraction_unit(view, &shape, offset, header_length, position)
    })
  })
}
