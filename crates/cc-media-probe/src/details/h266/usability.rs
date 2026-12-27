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

//! The VUI of an H.266 sequence parameter set (ITU-T H.274, section 7.2), within the payload whose size the set states
//! before it (ITU-T H.266, section 7.3.2.4), as `layout` visits it. Its reader stops at a size beyond 1,024 bytes, and
//! at the field that shows the payload too short: the bits of the fields through that one, and the fewest that those
//! after it take along the branch, pass the payload's end. What the payload holds after its fields, an extension and the
//! bits that end it, is a run that the details pass over.

use super::H266SequenceParameterSetFields;
use super::constants::{
  ASPECT_RATIO_BITS, COLOR_DESCRIPTION_BITS, FEWEST_USABILITY_BITS, FIELD_LOCATION_BITS,
  LARGEST_USABILITY_BYTES_MINUS_ONE, SAMPLE_ASPECT_RATIO_PAIR_BITS,
};
use crate::details::parameter_sets::constants::{
  BYTE_BITS, EXTENDED_SAMPLE_ASPECT_RATIO, FEWEST_CODE_BITS, SAMPLE_ASPECT_RATIO_BITS,
};
use crate::details::parameter_sets::layout::{Role, Value, Walk, bits};

/// The bits of an unsigned Exp-Golomb code of `value`: a bit of 1 between as many leading zero bits and bits of suffix
/// (ITU-T H.266, section 9.2).
fn code_bits(value: u32) -> u64 {
  let zeros = bits(value.saturating_add(1).ilog2());
  zeros.saturating_add(zeros).saturating_add(1)
}

/// The payload of the VUI while a walk visits its fields.
struct Payload<'walk, 'visit> {
  /// The walk over the set's fields.
  walk: &'walk mut Walk<'visit>,
  /// The bits of the payload.
  size: u64,
  /// The bits of its fields: of those visited as their values take them, and of the others at their fewest.
  needed: u64,
}

impl Payload<'_, '_> {
  /// A kept field of `width` bits, which the branch reads where `taken`, and behind whose value the fields after it
  /// take `behind` more bits: one after which the fields pass the payload's end stops the reader.
  fn field(&mut self, taken: bool, width: u64, present: bool, behind: u64) {
    self.needed = self.needed.saturating_add(behind);
    let value = if self.passed() { Value::Stopping } else { Value::Read };
    self.walk.judged(Role::Kept, taken, width, present, value);
  }

  /// A kept flag as `field` visits one, whose fields behind it take `behind` bits where it is set: whether it is.
  fn flag(&mut self, taken: bool, value: Option<bool>, behind: u64) -> bool {
    let set = taken && value == Some(true);
    self.field(taken, 1, value.is_some(), if set { behind } else { 0 });
    set
  }

  /// A kept code as `field` visits one: a code that passes the payload's end is longer than its fewest bits, so that its
  /// value is above 0.
  fn code(&mut self, taken: bool, value: Option<u32>) {
    let read = value.filter(|_| taken).map_or(FEWEST_CODE_BITS, code_bits);
    self.needed = self.needed.saturating_add(read).saturating_sub(FEWEST_CODE_BITS);
    self.walk.count(taken, value, if self.passed() { 0 } else { u32::MAX });
  }

  /// Whether the fields pass the payload's end.
  fn passed(&self) -> bool {
    self.needed > self.size
  }

  /// The bits of the payload after its fields; more than any unit holds where the fields pass its end, which makes the
  /// set malformed whatever bytes come after them.
  fn rest(&self) -> u64 {
    self.size.checked_sub(self.needed).unwrap_or(u64::MAX)
  }
}

/// Visits the VUI behind its flag, and the size of its payload.
pub(super) fn usability_items(walk: &mut Walk<'_>, fields: &H266SequenceParameterSetFields) {
  let vui = walk.flag(true, fields.video_usability_information_present_flag);
  let size = walk.count(
    vui,
    fields.video_usability_information_payload_size_minus_one,
    LARGEST_USABILITY_BYTES_MINUS_ONE,
  );
  let bytes = u64::from(size.unwrap_or_default()).saturating_add(1);
  let mut payload = Payload {
    walk,
    size: bytes.saturating_mul(bits(BYTE_BITS)),
    needed: FEWEST_USABILITY_BITS,
  };
  payload_items(&mut payload, fields, vui);
  let rest = payload.rest();
  walk.run(vui, rest);
}

/// Visits the fields of `vui_parameters( )`, which the branch reads where `vui`.
fn payload_items(payload: &mut Payload<'_, '_>, fields: &H266SequenceParameterSetFields, vui: bool) {
  let progressive = payload.flag(vui, fields.progressive_source_flag, 0);
  let interlaced = payload.flag(vui, fields.interlaced_source_flag, 0);
  payload.flag(vui, fields.non_packed_constraint_flag, 0);
  payload.flag(vui, fields.non_projected_constraint_flag, 0);
  let aspect = payload.flag(vui, fields.aspect_ratio_information_present_flag, ASPECT_RATIO_BITS);
  payload.flag(aspect, fields.aspect_ratio_constant_flag, 0);
  let indication = fields.aspect_ratio_indication;
  let extended = aspect && indication == Some(EXTENDED_SAMPLE_ASPECT_RATIO);
  let behind = if extended { SAMPLE_ASPECT_RATIO_PAIR_BITS } else { 0 };
  payload.field(aspect, bits(BYTE_BITS), indication.is_some(), behind);
  for size in [fields.sample_aspect_ratio_width, fields.sample_aspect_ratio_height] {
    payload.field(extended, bits(SAMPLE_ASPECT_RATIO_BITS), size.is_some(), 0);
  }
  let overscan = payload.flag(vui, fields.overscan_information_present_flag, 1);
  payload.flag(overscan, fields.overscan_appropriate_flag, 0);
  let described = payload.flag(vui, fields.color_description_present_flag, COLOR_DESCRIPTION_BITS);
  for code_point in [
    fields.color_primaries,
    fields.transfer_characteristics,
    fields.matrix_coefficients,
  ] {
    payload.field(described, bits(BYTE_BITS), code_point.is_some(), 0);
  }
  payload.flag(described, fields.video_full_range_flag, 0);
  let frames = progressive && !interlaced;
  let codes = if frames { FEWEST_CODE_BITS } else { FIELD_LOCATION_BITS };
  let location = payload.flag(vui, fields.chroma_location_information_present_flag, codes);
  payload.code(location && frames, fields.chroma_sample_location_type_frame);
  payload.code(location && !frames, fields.chroma_sample_location_type_top_field);
  payload.code(location && !frames, fields.chroma_sample_location_type_bottom_field);
}
