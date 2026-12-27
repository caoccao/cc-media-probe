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

//! The Dolby TrueHD high-level bitstream description, sections 3.3, 4.2 and 4.4, and `dolby-truehd-isobmff` section
//! 2.5: the fields that a major sync or the MLP specific box can give together, and the cut that each prefix allows.
//! The box holds `format_info` and `peak_data_rate` alone; the major sync's 16-channel fields follow its
//! `channel_meaning()` only where `substream_info` marks a 16-channel presentation, and their branches follow
//! `dyn_object_only` and `16ch_content_description`.

use super::TrueHdValues;
use super::constants::{
  CHANNEL_MEANING_BITS, CONTENT_DESCRIPTION_BITS, DYNAMIC_OBJECT_COUNT_BITS, DYNAMIC_OBJECTS,
  EIGHT_CHANNEL_ASSIGNMENT_BITS, EXTENDED_SUBSTREAM_INFORMATION_BITS, EXTRA_LENGTH_BITS, FORMAT_RESERVED_BITS,
  INTERMEDIATE_SPATIAL_FORMAT, INTERMEDIATE_SPATIAL_FORMAT_BITS, LOUDSPEAKER_FEEDS, LOW_FREQUENCY_EFFECTS_ONLY_BITS,
  MODIFIER_BITS, PEAK_DATA_RATE_BITS, SAMPLE_RATE_CODE_BITS, SIX_CHANNEL_ASSIGNMENT_BITS,
  SIXTEEN_CHANNEL_ASSIGNMENT_BITS, SIXTEEN_CHANNEL_ASSIGNMENT_FIELD_BITS, SIXTEEN_CHANNEL_COUNT_BITS,
  SIXTEEN_CHANNEL_DIALOGUE_BITS, SIXTEEN_CHANNEL_MIX_BITS, SIXTEEN_CHANNEL_PRESENTATION, SUBSTREAM_INFORMATION_BITS,
  SUBSTREAMS_BITS, SUBSTREAMS_RESERVED_BITS, SYNCHRONIZATION_BITS, WORD_BITS,
};
use crate::details::Shape;

pub(super) fn shape(values: &TrueHdValues) -> Shape {
  if !widths(values) {
    return Shape::Invalid;
  }
  let major = values.flags.is_some()
    || values.variable_rate.is_some()
    || values.substream_count.is_some()
    || values.extended_substream_information.is_some()
    || values.substream_information.is_some()
    || sixteen_channel_fields(values);
  if !major && values.peak_data_rate.is_some() {
    // The MLP specific box: `format_info`, then `peak_data_rate` (`dolby-truehd-isobmff` section 2.5).
    let mut fields = format_information(values);
    fields.push((PEAK_DATA_RATE_BITS, true));
    return Shape::bit_sequence(0, &fields);
  }
  // A prefix of `format_info` alone is a prefix of either form, which give its fields the same places in their bytes.
  let mut fields = format_information(values);
  fields.extend([
    (WORD_BITS.saturating_add(WORD_BITS), values.flags.is_some()), // signature, flags
    (WORD_BITS.saturating_add(1), values.variable_rate.is_some()), // reserved, variable_rate
    (PEAK_DATA_RATE_BITS, values.peak_data_rate.is_some()),
    (SUBSTREAMS_BITS, values.substream_count.is_some()),
    (
      SUBSTREAMS_RESERVED_BITS.saturating_add(EXTENDED_SUBSTREAM_INFORMATION_BITS),
      values.extended_substream_information.is_some(),
    ),
    (SUBSTREAM_INFORMATION_BITS, values.substream_information.is_some()),
  ]);
  match Shape::bit_sequence(SYNCHRONIZATION_BITS, &fields) {
    Shape::Complete => sixteen_channel_meaning(values, fields.iter().map(|&(width, _)| width).sum()),
    _ if sixteen_channel_fields(values) => Shape::Invalid,
    shape => shape,
  }
}

/// Whether every field fits its width.
fn widths(values: &TrueHdValues) -> bool {
  Shape::fits_width(values.sample_rate_code, SAMPLE_RATE_CODE_BITS)
    && Shape::fits_width(values.six_channel_multichannel_type, 1)
    && Shape::fits_width(values.eight_channel_multichannel_type, 1)
    && Shape::fits_width(values.two_channel_presentation_modifier, MODIFIER_BITS)
    && Shape::fits_width(values.six_channel_presentation_modifier, MODIFIER_BITS)
    && Shape::fits_width(values.six_channel_presentation_assignment, SIX_CHANNEL_ASSIGNMENT_BITS)
    && Shape::fits_width(values.eight_channel_presentation_modifier, MODIFIER_BITS)
    && Shape::fits_width(
      values.eight_channel_presentation_assignment,
      EIGHT_CHANNEL_ASSIGNMENT_BITS,
    )
    && Shape::fits_width(values.peak_data_rate, PEAK_DATA_RATE_BITS)
    && Shape::fits_width(values.substream_count, SUBSTREAMS_BITS)
    && Shape::fits_width(
      values.extended_substream_information,
      EXTENDED_SUBSTREAM_INFORMATION_BITS,
    )
    && Shape::fits_width(values.sixteen_channel_count_minus_one, SIXTEEN_CHANNEL_COUNT_BITS)
    && Shape::fits_width(values.sixteen_channel_content_description, CONTENT_DESCRIPTION_BITS)
    && Shape::fits_width(values.sixteen_channel_assignment, SIXTEEN_CHANNEL_ASSIGNMENT_BITS)
    && Shape::fits_width(
      values.sixteen_channel_intermediate_spatial_format,
      INTERMEDIATE_SPATIAL_FORMAT_BITS,
    )
    && Shape::fits_width(
      values.sixteen_channel_dynamic_object_count_minus_one,
      DYNAMIC_OBJECT_COUNT_BITS,
    )
}

/// The fields of `format_info` in stored order (section 4.2.2, table 2), its reserved bits before the 2-channel
/// modifier.
fn format_information(values: &TrueHdValues) -> Vec<(u32, bool)> {
  vec![
    (SAMPLE_RATE_CODE_BITS, values.sample_rate_code.is_some()),
    (1, values.six_channel_multichannel_type.is_some()),
    (1, values.eight_channel_multichannel_type.is_some()),
    (
      FORMAT_RESERVED_BITS.saturating_add(MODIFIER_BITS),
      values.two_channel_presentation_modifier.is_some(),
    ),
    (MODIFIER_BITS, values.six_channel_presentation_modifier.is_some()),
    (
      SIX_CHANNEL_ASSIGNMENT_BITS,
      values.six_channel_presentation_assignment.is_some(),
    ),
    (MODIFIER_BITS, values.eight_channel_presentation_modifier.is_some()),
    (
      EIGHT_CHANNEL_ASSIGNMENT_BITS,
      values.eight_channel_presentation_assignment.is_some(),
    ),
  ]
}

/// Whether any field of `16ch_channel_meaning()` is present.
fn sixteen_channel_fields(values: &TrueHdValues) -> bool {
  values.sixteen_channel_count_minus_one.is_some()
    || values.dynamic_objects_only.is_some()
    || values.low_frequency_effects_present.is_some()
    || values.sixteen_channel_content_description.is_some()
    || values.low_frequency_effects_only.is_some()
    || values.sixteen_channel_assignment.is_some()
    || values.sixteen_channel_intermediate_spatial_format.is_some()
    || values.sixteen_channel_dynamic_object_count_minus_one.is_some()
}

/// `16ch_channel_meaning()` after `substream_info`, which ends `before` bits after `format_info` begins (sections 3.3
/// and 4.4): present only where `substream_info` marks a 16-channel presentation, and then a whole sequence of its
/// branch, a prefix of it, or nothing, where `extra_channel_meaning_present` is 0 or a cut came before its first field.
fn sixteen_channel_meaning(values: &TrueHdValues, before: u32) -> Shape {
  let marked = values
    .substream_information
    .is_some_and(|information| information & SIXTEEN_CHANNEL_PRESENTATION != 0);
  if !marked {
    return if sixteen_channel_fields(values) {
      Shape::Invalid
    } else {
      Shape::Complete
    };
  }
  let objects = values.dynamic_objects_only;
  let description = values.sixteen_channel_content_description;
  let has = |bit: u8, width: u32| {
    if description.is_some_and(|description| description & bit != 0) {
      width
    } else {
      0
    }
  };
  let feeds = has(LOUDSPEAKER_FEEDS, LOW_FREQUENCY_EFFECTS_ONLY_BITS);
  let assignment = if values.low_frequency_effects_only == Some(false) {
    SIXTEEN_CHANNEL_ASSIGNMENT_FIELD_BITS
  } else {
    0
  };
  let count = [
    CHANNEL_MEANING_BITS,
    1, // extra_channel_meaning_present
    EXTRA_LENGTH_BITS,
    SIXTEEN_CHANNEL_DIALOGUE_BITS,
    SIXTEEN_CHANNEL_MIX_BITS,
    SIXTEEN_CHANNEL_COUNT_BITS,
  ]
  .iter()
  .sum();
  let fields = [
    (count, values.sixteen_channel_count_minus_one.is_some()),
    (1, objects.is_some()),
    (
      u32::from(objects == Some(true)),
      values.low_frequency_effects_present.is_some(),
    ),
    (
      if objects == Some(false) {
        CONTENT_DESCRIPTION_BITS
      } else {
        0
      },
      description.is_some(),
    ),
    (feeds, values.low_frequency_effects_only.is_some()),
    (
      if feeds == 0 { 0 } else { assignment },
      values.sixteen_channel_assignment.is_some(),
    ),
    (
      has(INTERMEDIATE_SPATIAL_FORMAT, INTERMEDIATE_SPATIAL_FORMAT_BITS),
      values.sixteen_channel_intermediate_spatial_format.is_some(),
    ),
    (
      has(DYNAMIC_OBJECTS, DYNAMIC_OBJECT_COUNT_BITS),
      values.sixteen_channel_dynamic_object_count_minus_one.is_some(),
    ),
  ];
  match Shape::bit_sequence(SYNCHRONIZATION_BITS.saturating_add(before), &fields) {
    Shape::Empty => Shape::Complete,
    shape => shape,
  }
}
