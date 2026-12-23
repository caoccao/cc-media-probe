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

//! ITU-T H.264, sections 7.3.2.11, 7.3.3, 7.4.1, 7.4.3 and 9.1: the first three fields of the first coded slice's
//! header, `first_mb_in_slice`, `slice_type` and `pic_parameter_set_id`, read byte by byte as the walk meets the bytes
//! of the slice's payload, each byte once, whatever the deliveries, with each `emulation_prevention_three_byte` skipped
//! and the byte sequences that a NAL unit may not hold refused. The fields after them depend on the parameter sets and
//! are not read (the maintainer's choice at plan Phase 4, task 8, part 8b). The payload's last bit of 1 is its
//! `rbsp_stop_one_bit`, so each field holds only once a bit of 1 follows it: a slice whose bytes end before a bit of 1
//! follows the three has its stop bit within the fields, or before them, and is malformed, however its end shows (the
//! review of revision 223 of plan Phase 4, task 8), those that a bit of 1 follows holding beside the malformation (the
//! review of revision 231). A slice whose stated length leaves fewer bits than the fields still to read and that bit
//! take at their fewest, the six zero bits that follow an emulation prevention byte among them, is malformed as soon as
//! the bytes read show it (the reviews of revisions 224 and 225), and one whose emulation prevention byte forces more
//! leading zero bits than a code holds is malformed at that byte, whatever its length, in a byte stream too (the review
//! of revision 233). Once a field holds, the mapping judges it: a `slice_type` beyond 9, or of a P, B or SP slice in an
//! IDR picture or beside a primary set without reference frames, and a `first_mb_in_slice` beyond the primary set's
//! picture are warnings (the review of revision 225). The state is the header's, so that a call after a wait reads on
//! from the next byte, decoding no byte again.

use super::activation::Activation;
use super::constants::{
  FIELDS_PER_FRAME, FIRST_MACROBLOCK, FIRST_MACROBLOCK_PLACE, INTRA_SLICE_TYPES, LARGEST_SLICE_TYPE, SLICE_FIELDS,
  SLICE_TYPE, SLICE_TYPE_PLACE,
};
use super::parser::H264Header;
use super::unit::UnitHeader;
use super::warnings::Warnings;
use crate::codecs::reading::Stop;
use crate::codecs::video::parameter_sets::rbsp::{BitFields, Code, Escapes, Halt};
use crate::details::h264::H264SequenceParameterSetFields;

/// The reading of the first fields of a slice header, which the header keeps between calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SliceFields {
  /// Whether the slice is of an IDR picture, whose `slice_type` names an I or SI slice.
  refresh: bool,
  /// The Exp-Golomb codes read whole, of the three.
  read: u8,
  /// The codes read whole that a bit of 1 follows, so that none of their bits is the stop bit and they hold.
  held: u8,
  /// The code being read.
  code: Code,
  /// The judgment of the bytes read, with the emulation prevention bytes among them.
  escapes: Escapes,
  /// `first_mb_in_slice`, once read.
  first_macroblock: Option<u32>,
  /// `slice_type`, once read.
  slice_type: Option<u32>,
  /// `pic_parameter_set_id`, once read, which holds once a bit of 1 follows it.
  identifier: Option<u32>,
}

impl SliceFields {
  /// Reads `byte`, the next of the slice's payload after its NAL unit header: gives `pic_parameter_set_id` once a bit
  /// of 1 follows it, and nothing while the bytes read hold no such bit; malformed where an Exp-Golomb code has more
  /// than 31 leading zero bits, the six zero bits that an emulation prevention byte forces on the next byte among them
  /// whatever the unit's length (the review of revision 233 of plan Phase 4, task 8), or where the byte makes a
  /// sequence that a NAL unit may not hold.
  pub(super) fn read(&mut self, byte: u8) -> Result<Option<u32>, Halt> {
    // No NAL unit holds 0x000000, 0x000001 or 0x000002, nor 0x000003 before a byte above 0x03, and an
    // emulation_prevention_three_byte belongs to no field, the next byte, 0x00 to 0x03, starting with six zero bits
    // (section 7.4.1).
    if !self.escapes.byte(byte)? {
      return self.forced().map(|_| None).ok_or(Halt::Malformed);
    }
    for shift in (0..u8::BITS).rev() {
      if let Some(identifier) = self.bit(byte.wrapping_shr(shift) & 1 == 1)? {
        return Ok(Some(identifier));
      }
    }
    Ok(None)
  }

  /// Reads the next bit of the payload: of the code being read, or, after the third, the bit of 1 that shows the stop
  /// bit to come after it.
  fn bit(&mut self, bit: bool) -> Result<Option<u32>, Halt> {
    if bit {
      self.held = self.read;
    }
    if let Some(identifier) = self.identifier {
      return Ok(bit.then_some(identifier));
    }
    if let Some(code) = self.code.bit(bit)? {
      self.read = self.read.saturating_add(1);
      // first_mb_in_slice, slice_type, then pic_parameter_set_id
      match self.read {
        FIRST_MACROBLOCK_PLACE => self.first_macroblock = Some(code),
        SLICE_TYPE_PLACE => self.slice_type = Some(code),
        _ => self.identifier = Some(code),
      }
    }
    Ok(None)
  }

  /// `first_mb_in_slice` and `slice_type`, each once a bit of 1 follows it, which shows that it holds.
  fn held_fields(&self) -> (Option<u32>, Option<u32>) {
    let held = |place, field: Option<u32>| field.filter(|_| self.held >= place);
    (
      held(FIRST_MACROBLOCK_PLACE, self.first_macroblock),
      held(SLICE_TYPE_PLACE, self.slice_type),
    )
  }

  /// The fewest bits of the payload that the fields still to read and the bit of 1 after them take: the bits that the
  /// bytes read force on the next byte, then those that the fields take whatever bits come next; more than any payload
  /// holds where the forced bits contradict the syntax.
  pub(super) fn fewest_bits(&self) -> u64 {
    self.forced().map_or(u64::MAX, |(after, forced)| {
      after.unconstrained_fewest().saturating_add(forced)
    })
  }

  /// The rest of the code being read, its bit of 1 and as many bits of suffix as its leading zero bits where they are
  /// still read, one bit for each code after it, and the bit of 1 (section 9.1).
  fn unconstrained_fewest(&self) -> u64 {
    if self.identifier.is_some() {
      return 1;
    }
    let later = SLICE_FIELDS.saturating_sub(self.read).saturating_sub(1);
    u64::from(self.code.fewest())
      .saturating_add(u64::from(later))
      .saturating_add(1)
  }
}

/// The payload's bits as the reading meets them.
impl BitFields for SliceFields {
  fn next_bit(&mut self, bit: bool) -> Result<(), Halt> {
    self.bit(bit).map(|_| ())
  }

  fn escapes(&self) -> Escapes {
    self.escapes
  }
}

impl H264Header {
  /// Starts the reading of the first coded slice, whose header, `unit_header`, the walk judged.
  pub(super) fn start_slice(&mut self, unit_header: UnitHeader) {
    self.slice = SliceFields {
      refresh: unit_header.refresh(),
      ..SliceFields::default()
    };
  }

  /// Reads `byte`, the next of the first slice's payload: notes each of the three fields as the first picture's once a
  /// bit of 1 follows it, which shows that it holds, the first two with whether the picture is an IDR picture, so that
  /// their warnings stand beside a later malformation (plan section 7.4; the review of revision 231 of plan Phase 4,
  /// task 8), and gives `pic_parameter_set_id` once it holds.
  pub(super) fn slice_byte(&mut self, byte: u8) -> Result<Option<u32>, Stop> {
    let read = self.slice.read(byte);
    let slice = self.slice;
    (self.activation.first_macroblock, self.activation.slice_type) = slice.held_fields();
    self.activation.refresh = slice.refresh;
    let identifier = read.map_err(|_| Stop::Malformed)?;
    if identifier.is_some() {
      self.activation.picture = identifier;
    }
    Ok(identifier)
  }
}

/// Adds to `warnings` those of the first slice's fields that `activation` holds, beside the fields of the primary set
/// where there is one: a `slice_type` beyond 9 (Table 7-6), or other than an I or SI slice in an IDR picture or beside
/// a `max_num_ref_frames` of 0, and a `first_mb_in_slice` beyond the macroblocks of the primary set's picture, its
/// frame's or, where the set lets frames hold macroblock pairs, half of them (section 7.4.3).
pub(super) fn slice_warnings<Origin>(
  activation: &Activation,
  primary: Option<&H264SequenceParameterSetFields<Origin>>,
  warnings: &mut Warnings,
) {
  if let Some(slice_type) = activation.slice_type {
    let without_references = primary.is_some_and(|set| set.maximum_number_of_reference_frames == Some(0));
    let intra = INTRA_SLICE_TYPES.contains(&slice_type);
    if slice_type > LARGEST_SLICE_TYPE || ((activation.refresh || without_references) && !intra) {
      warnings.add(SLICE_TYPE);
    }
  }
  let Some((set, first)) = primary.zip(activation.first_macroblock) else {
    return;
  };
  let (Some(width), Some(height), Some(frames_only)) = (
    set.picture_width_in_macroblocks_minus_one,
    set.picture_height_in_map_units_minus_one,
    set.frame_macroblocks_only_flag,
  ) else {
    return;
  };
  // PicWidthInMbs × FrameHeightInMbs (equations 7-13 and 7-18), halved for a first macroblock pair of MbaffFrameFlag 1
  // and for a field, which a set that allows macroblock pairs codes alone.
  let fields = if frames_only { 1 } else { FIELDS_PER_FRAME };
  let macroblocks = u64::from(width)
    .saturating_add(1)
    .saturating_mul(u64::from(height).saturating_add(1))
    .saturating_mul(fields);
  let pairs = !frames_only && set.macroblock_adaptive_frame_field_flag == Some(true);
  let bound = if pairs {
    macroblocks.saturating_div(FIELDS_PER_FRAME)
  } else {
    macroblocks
  };
  if u64::from(first) >= bound {
    warnings.add(FIRST_MACROBLOCK);
  }
}
