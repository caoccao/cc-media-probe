/*
* Copyright (c) 2026-2027. caoccao.com Sam Cao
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
//! H.265 sections 7.3.1.2 and 7.4.2.2, table 7-1, and H.266 sections 7.3.1.2 and 7.4.2.2, table 5, give
//! (`docs/design/detection.md` section 6). A run's units have valid headers of types that are neither reserved nor
//! unspecified, and no coded slice before the run's first sequence parameter set, which the run must hold. The input's
//! end ends the last NAL unit (annex B.2), so a unit whose header the bytes hold is whole where the input ends after
//! it, as the review of the G3.5 proposal asked.
//!
//! A second access unit delimiter before a coded slice rules the run out, as AV1's run rules out a second temporal
//! delimiter, which the maintainer chose at G3.6 on 2026-12-09: an access unit holds a coded picture and at most one
//! delimiter, its first NAL unit (H.264 section 7.4.1.2.3, which annexes F and G keep; H.265 sections 7.4.2.4.4 and
//! F.7.4.2.4.4; H.266 sections 7.4.2.4.3 and 7.4.2.4.4), so two delimiters with no coded slice between them stand in
//! one access unit without a picture. In H.265 only the delimiters with `nuh_layer_id` 0 count, since a decoder of
//! a profile of annex A ignores the others in finding where an access unit starts (section 7.4.2.4.4, note 3). A run
//! of three units that holds a sequence parameter set, which no coded slice precedes, has no room for a coded slice
//! between two delimiters, so a second delimiter in the run rules it out.
//!
//! A NAL unit ends before the first byte-aligned 0x000000 or 0x000001 after its first byte (annex B.2,
//! `NumBytesInNALunit`), zero bytes may follow it up to the next start code prefix, and no NAL unit holds 0x000002, or
//! 0x000003 before a byte above 0x03 (H.264, section 7.4.1; H.265 and H.266, section 7.4.2). So a unit is searched for
//! its end from its header's first byte, and one whose end comes before its header does is ruled out, as the fourth
//! review of the proposal asked, which read `6E 80 00 00 01 68` after a sequence parameter set, a start code that
//! begins inside the extension that type 14 presumes, take its zero bytes as the header's and identify at `High`.
//! Where the bytes held end with zero bytes that begin inside the header, the byte after them can make them an end, so
//! the unit waits for it, unless the input's end ends the NAL unit there; the review of the task's second part read the
//! same bytes identify at `High` where the bytes held ended with the header. So does 0x000003 that begins inside the
//! header, which a byte above 0x03 after it makes a sequence that no NAL unit holds, and which may end the last NAL
//! unit, as a final 0x03 after a `cabac_zero_word` does: the review of that part's fixes read `6E 00 00 03 04` after
//! the fixture's parameter sets identify at `High`.
//!
//! A unit's length has no bound, so its search keeps its place between passes, and so do the zero bytes before a
//! start code, as the maintainer chose before the second part of plan Phase 3, task 18 (`Walker::Search` and
//! `Walker::Zeros`): each pass examines only the bytes that the last one added. Both are facts of the bytes from a
//! start, whatever rule asks, so the three rules share them. Where either reaches the end of the bytes held before the
//! input's end, the place of the next header is not known, so the run waits there rather than read a header where the
//! bytes held would put it, which may be bytes that another rule read inside the unit.

use crate::detect::constants::video::{
  AVC_ACCESS_UNIT_DELIMITER, AVC_DEPTH_EXTENSION_LENGTH, AVC_DEPTH_TYPE, AVC_EXTENDED_TYPES, AVC_EXTENSION_LENGTH,
  AVC_INVALID_TYPES, AVC_NONZERO_REFERENCE_TYPES, AVC_REFERENCE_BITS, AVC_SEQUENCE_PARAMETER_SET, AVC_SLICE_TYPES,
  AVC_TYPE_BITS, AVC_ZERO_REFERENCE_TYPES, EMULATION_PREVENTION, EMULATION_PREVENTION_BYTE, FORBIDDEN_THIRD_BYTE,
  HEVC_ACCESS_UNIT_DELIMITER, HEVC_LAYER_BITS, HEVC_SEQUENCE_PARAMETER_SET, HEVC_STEP_TYPES, HEVC_SWITCHING_TYPES,
  HEVC_TYPE_BITS, HEVC_VALID_TYPES, HEVC_VCL_TYPES, HEVC_ZERO_TEMPORAL_TYPES, LARGEST_AVC_HEADER,
  NETWORK_ABSTRACTION_UNIT_RUN, START_CODE, START_CODE_ZEROS, TEMPORAL_BITS, TWO_BYTE_HEADER,
  VVC_ACCESS_UNIT_DELIMITER, VVC_LARGEST_LAYER, VVC_LAYER_BITS, VVC_SEQUENCE_PARAMETER_SET, VVC_TYPE_BITS,
  VVC_VALID_TYPES, VVC_VCL_TYPES, VVC_ZERO_TEMPORAL_TYPES,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::held::Cut;
use crate::detect::progress::{Progress, Walker};
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::{View, sum};

/// What a NAL unit's header says, for the run's order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
  SequenceParameterSet,
  Slice,
  /// An access unit delimiter that counts toward the rule of one in an access unit.
  Delimiter,
  Other,
}

/// What a NAL unit's header gives: its kind, where the bytes read hold its type, and its length in bytes.
type Header = (Option<Kind>, usize);

/// H.264: NAL unit headers of one byte, or four or three with an extension.
pub(crate) fn h264(view: &View) -> Evaluation {
  byte_stream(view, 1, LARGEST_AVC_HEADER, avc_header)
}

/// H.265: two-byte NAL unit headers.
pub(crate) fn h265(view: &View) -> Evaluation {
  byte_stream(view, TWO_BYTE_HEADER, TWO_BYTE_HEADER, hevc_header)
}

/// H.266: two-byte NAL unit headers.
pub(crate) fn h266(view: &View) -> Evaluation {
  byte_stream(view, TWO_BYTE_HEADER, TWO_BYTE_HEADER, vvc_header)
}

/// `forbidden_zero_bit`, `nal_ref_idc` and `nal_unit_type`, with the rules of section 7.4.1 for `nal_ref_idc`, and
/// for the types 14, 20 and 21 the extension after them, of three bytes, or two where `avc_3d_extension_flag` is
/// set, whose bytes the unit must hold (section 7.3.1, `nalUnitHeaderBytes`). While that flag is unread, the header
/// is at least the shorter, as the review of the second part's fixes asked, which read a header of type 21 cut after
/// its first byte ask for four, where `80 FF` after it completes a header of three.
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
    // An unread flag leaves the shorter extension possible, which the length needed counts.
    let flag = fields.read(1);
    let extension = if extended == AVC_DEPTH_TYPE && flag != Some(0) {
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
  let types = (AVC_SEQUENCE_PARAMETER_SET, AVC_SLICE_TYPES, AVC_ACCESS_UNIT_DELIMITER);
  (kind.map(|kind| classify(kind, types, true)), length)
}

/// Records the rules of section 7.4.2.2 of H.265 and H.266 that a header alone decides for `nuh_temporal_id_plus1`:
/// not 0; 1, a `TemporalId` of 0, for the types of `zero`; and not 1 for those that `nonzero` takes.
fn temporal_rules(fields: &mut Fields, kind: Option<u32>, zero: &[u32], nonzero: impl Fn(u32) -> bool) {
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
      .map(|(kind, temporal)| !nonzero(kind) || temporal != 1),
  );
}

/// `forbidden_zero_bit`, `nal_unit_type`, `nuh_layer_id` and `nuh_temporal_id_plus1`, by the rules of section
/// 7.4.2.2 that the header decides: an STSA picture's `TemporalId` is not 0 in the base layer alone.
fn hevc_header(fields: &mut Fields) -> Header {
  fields.expect(1, 0);
  let kind = fields.read(HEVC_TYPE_BITS);
  fields.check(kind.map(|kind| HEVC_VALID_TYPES.contains(&kind)));
  let base = fields.read(HEVC_LAYER_BITS) == Some(0);
  let nonzero = |kind: u32| HEVC_SWITCHING_TYPES.contains(&kind) || (base && HEVC_STEP_TYPES.contains(&kind));
  temporal_rules(fields, kind, HEVC_ZERO_TEMPORAL_TYPES, nonzero);
  let types = (HEVC_SEQUENCE_PARAMETER_SET, HEVC_VCL_TYPES, HEVC_ACCESS_UNIT_DELIMITER);
  (kind.map(|kind| classify(kind, types, base)), TWO_BYTE_HEADER)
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
  temporal_rules(fields, kind, VVC_ZERO_TEMPORAL_TYPES, |_| false);
  let types = (VVC_SEQUENCE_PARAMETER_SET, VVC_VCL_TYPES, VVC_ACCESS_UNIT_DELIMITER);
  (kind.map(|kind| classify(kind, types, true)), TWO_BYTE_HEADER)
}

/// A codec's types of the sequence parameter set, of the coded slices and of the access unit delimiter.
type Types = (u32, &'static [u32], u32);

/// The kind of a unit of the type `kind` among a codec's `types`: a sequence parameter set, a coded slice, an access
/// unit delimiter where `counted` says that it counts toward the rule of one in an access unit, or none of them.
fn classify(kind: u32, (sequence_parameter_set, slices, delimiter): Types, counted: bool) -> Kind {
  if kind == sequence_parameter_set {
    Kind::SequenceParameterSet
  } else if slices.contains(&kind) {
    Kind::Slice
  } else if counted && kind == delimiter {
    Kind::Delimiter
  } else {
    Kind::Other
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

/// Searches the bytes of a NAL unit for where it ends, from the offset `from`, before which the bytes hold neither its
/// end nor a sequence that no NAL unit holds; with the offset from which a search over more bytes goes on: where it
/// found what it gives, or the last three bytes, whose sequence the bytes after them can still decide.
fn search_from(bytes: &[u8], from: usize) -> (Search, usize) {
  for index in from..bytes.len() {
    let Some([0, 0, third]) = bytes.get(index..index.saturating_add(START_CODE.len())) else {
      continue;
    };
    let emulated = bytes.get(index.saturating_add(START_CODE.len()));
    match *third {
      0 | 1 => return (Search::Ends(index, *third), index),
      FORBIDDEN_THIRD_BYTE => return (Search::Forbidden, index),
      EMULATION_PREVENTION_BYTE if emulated.is_some_and(|next| *next > EMULATION_PREVENTION_BYTE) => {
        return (Search::Forbidden, index);
      }
      _ => {}
    }
  }
  (Search::Open, bytes.len().saturating_sub(START_CODE.len()).max(from))
}

/// The search of the NAL unit at `start` from the input's start, whose bytes held are `bytes`, from where the last
/// pass stopped.
fn search(progress: &Progress, start: usize, bytes: &[u8]) -> Search {
  let from = progress.resume(Walker::Search, start).min(bytes.len());
  let (found, stopped) = search_from(bytes, from);
  progress.scan(stopped.saturating_sub(from));
  progress.keep(Walker::Search, start, stopped);
  found
}

/// The zero bytes that `bytes`, at `start` from the input's start, begin with, counted on from where the last pass
/// stopped.
fn zeros(progress: &Progress, start: usize, bytes: &[u8]) -> usize {
  let known = progress.resume(Walker::Zeros, start).min(bytes.len());
  let more = bytes.get(known..).unwrap_or_default();
  let count = more.iter().take_while(|byte| **byte == 0).count();
  progress.scan(count);
  let zeros = known.saturating_add(count);
  progress.keep(Walker::Zeros, start, zeros);
  zeros
}

/// The NAL unit at `offset` of the run's unit `position`, whose header was read whole, and whose end the bytes held
/// do not show beginning inside it, up to the next unit's header: its end, any zero bytes after it, and the start code
/// prefix. Where the input's end ends it first, the next unit needs a start code prefix, or what its zero bytes leave
/// of one, before its header. Where the bytes held end before either, the unit waits, at least as long as the bytes
/// held and the rest of a start code prefix, and the run reads no header after it, whose place those bytes do not
/// fix: the review of the second part's fixes read the bytes of a supplemental enhancement information message that
/// the transport stream's rule had read, where a search that the bytes held ended placed the next header, taken for
/// one, which ruled H.264 out, or identified it where a byte 0x68 stood there.
fn network_abstraction_unit(view: &View, shape: &Shape, offset: usize, position: usize) -> Unit {
  let bytes = view.rest(offset);
  let start = view.absolute(offset);
  let ended = view.cut_at(offset.saturating_add(bytes.len())) == Cut::InputEnd;
  match search(view.progress(), start, bytes) {
    Search::Forbidden => Unit::Invalid,
    Search::Ends(at, 1) => Unit::Valid(at.saturating_add(START_CODE.len())),
    Search::Ends(at, _) => {
      let after = bytes.get(at..).unwrap_or_default();
      let next = at.saturating_add(zeros(view.progress(), start.saturating_add(at), after));
      match bytes.get(next) {
        Some(1) => Unit::Valid(next.saturating_add(1)),
        Some(_) => Unit::Invalid,
        None if ended => {
          shape.unterminated(position, 1);
          Unit::Valid(next)
        }
        None => Unit::short(next.saturating_add(1)),
      }
    }
    Search::Open if ended => {
      shape.unterminated(position, start_code_left(bytes));
      Unit::Valid(bytes.len())
    }
    Search::Open => Unit::short(bytes.len().saturating_add(start_code_left(bytes))),
  }
}

/// Whether the bytes held from a NAL unit's first, `bytes`, which hold its header of `length` bytes, end with bytes
/// that begin inside the header and whose sequence the byte after them decides: zero bytes fewer than an end's three,
/// which it can make an end, 0x000000 or 0x000001, that would cut the header short, or 0x000003, which a byte above
/// 0x03 makes a sequence that no NAL unit holds.
fn open_end(bytes: &[u8], length: usize) -> bool {
  let zeros = bytes.iter().rev().take_while(|byte| **byte == 0).count();
  let open = if bytes.ends_with(EMULATION_PREVENTION) {
    EMULATION_PREVENTION.len()
  } else if zeros < START_CODE.len() {
    zeros
  } else {
    0
  };
  open > 0 && bytes.len().saturating_sub(open) < length
}

/// The bytes that complete a start code prefix after `rest`, which may end with its first zero bytes.
fn start_code_left(rest: &[u8]) -> usize {
  let zeros = rest
    .iter()
    .rev()
    .take(START_CODE_ZEROS)
    .take_while(|byte| **byte == 0)
    .count();
  START_CODE.len().saturating_sub(zeros)
}

/// Where the first NAL unit's header starts, and whether the bytes held place it: after the leading zero bytes and the
/// start code prefix, the zeros before its two being leading zero bytes; while the bytes held are zeros alone, the
/// least start that they allow, where the header waits for the byte after them.
fn first_header(view: &View) -> Result<(usize, bool), Evaluation> {
  let zeros = zeros(view.progress(), view.absolute(0), view.rest(0));
  if zeros == view.end() {
    return Ok((zeros.max(START_CODE_ZEROS).saturating_add(1), false));
  }
  let leading = zeros.checked_sub(START_CODE_ZEROS).ok_or(Evaluation::NoMatch)?;
  view.expect(leading, START_CODE)?;
  sum(leading, START_CODE.len()).map(|first| (first, true))
}

/// A run of NAL units after the leading zero bytes: each header of at least `header_length` bytes and at most
/// `largest`, read by `header`, each unit up to the next start code prefix, or to the input's end, which ends the
/// last NAL unit (annex B.2), except the run's last, which counts by its header. Where a limit or the pinned prefix
/// ends the bytes read inside a unit, the unit is at least as long as the start code that it still needs, and a unit
/// whose header is cut short is at least its header and the next start code; the run reads no header whose place the
/// bytes held do not fix. A unit whose end, or a sequence that no NAL unit holds, begins inside its header is no unit,
/// the run's last unit's included: the unit waits for the bytes that show whether one does. A unit whose type is read
/// and is no sequence parameter set is known to be of another kind, so that the run's last rules the run out where
/// none came before. A delimiter that counts, after another, is no unit.
fn byte_stream(view: &View, header_length: usize, largest: usize, header: fn(&mut Fields) -> Header) -> Evaluation {
  let (first, placed) = match first_header(view) {
    Ok(first) => first,
    Err(evaluation) => return evaluation,
  };
  let smallest = header_length.saturating_add(START_CODE.len());
  let shape = Shape::new(NETWORK_ABSTRACTION_UNIT_RUN, smallest, header_length)
    .requiring()
    .ended_by_the_input(header_length);
  let mut parameter_set = false;
  let mut delimiter = false;
  run(view, first, &shape, |view, offset, position| {
    if position == 0 && !placed {
      view.available(view.end(), 1);
      return Unit::short_of(header_length, smallest);
    }
    let mut fields = Fields::at(view, offset, largest);
    let (kind, header_length) = header(&mut fields);
    if kind == Some(Kind::Slice) && !parameter_set || kind == Some(Kind::Delimiter) && delimiter {
      return Unit::Invalid;
    }
    if kind.is_some_and(|kind| kind != Kind::SequenceParameterSet) {
      shape.other(position);
    }
    // The header and the three bytes after it hold every end, and every sequence that no NAL unit holds, that begins
    // inside the header.
    let held = view.peek(offset, header_length.saturating_add(EMULATION_PREVENTION.len()));
    let (read, at) = search_from(held, 0);
    if read != Search::Open && at < header_length {
      return Unit::Invalid;
    }
    let least = header_length.saturating_add(START_CODE.len());
    fields.verdict().unit(header_length, least, || {
      if open_end(held, header_length) {
        let deciding = held.len().saturating_add(1);
        let ended = view.cut_at(offset.saturating_add(held.len())) == Cut::InputEnd;
        if view.available(offset, deciding).len() < deciding && !ended {
          return Unit::short_of(deciding, least);
        }
      }
      if kind == Some(Kind::SequenceParameterSet) {
        parameter_set = true;
        shape.hold(position);
      }
      delimiter |= kind == Some(Kind::Delimiter);
      if position.saturating_add(1) == NETWORK_ABSTRACTION_UNIT_RUN {
        return Unit::Valid(header_length);
      }
      network_abstraction_unit(view, &shape, offset, position)
    })
  })
}
