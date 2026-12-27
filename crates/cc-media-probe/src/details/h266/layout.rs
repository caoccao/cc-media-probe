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

//! The fields of an H.266 parameter set that the details keep, in their order (ITU-T H.266, sections 7.3.2.3 to
//! 7.3.2.5, 7.3.3 and 7.3.5; ITU-T H.274, section 7.2), along the branch of the syntax that its values take, as
//! `parameter_sets::layout` walks them. The runs that the details do not keep, the general constraints, the levels of
//! the sublayers, the sub-profiles, the places of the subpictures, the coding tools, the sizes of the buffers and the
//! range extension, count as read once the field after them is, and take the bits that they need at their fewest. The
//! VUI is in `usability`, since it lies within a payload of its own size.

use super::constants::{
  COLLOCATED_BITS, CONSTRAINT_ALIGNMENT_BITS, EXTENSION_RESERVED_BITS, FEWEST_BUFFER_BITS, FEWEST_BUFFER_CODES_BITS,
  FEWEST_CHROMA_TOOL_BITS, FEWEST_COMMON_BITS, FEWEST_CONSTRAINT_BITS, FEWEST_PICTURE_REST_BITS,
  FEWEST_RANGE_EXTENSION_BITS, FEWEST_SUBPICTURE_BITS, FEWEST_TOOL_BITS, FEWEST_VIDEO_REST_BITS, FOUR_FOUR_FOUR,
  FOUR_TWO_ZERO, LAYER_COUNT_BITS, LAYER_IDENTIFIER_BITS, MONOCHROME, PAIR_BITS, PICTURE_IDENTIFIER_BITS, PROFILE_BITS,
  SET_IDENTIFIER_BITS, SEVERAL_SUBPICTURES_BITS, SUB_PROFILE_BITS,
};
use super::usability::usability_items;
use super::{H266PictureParameterSetFields, H266SequenceParameterSetFields, H266VideoParameterSetFields};
use crate::details::parameter_sets::constants::{BYTE_BITS, TICK_BITS};
use crate::details::parameter_sets::layout::{Item, Walk, bits};

/// Visits the fields of a video parameter set that the reader keeps (section 7.3.2.3), then the fewest bits of the
/// others.
pub(crate) fn video_items(fields: &H266VideoParameterSetFields, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  let identifier = fields.video_parameter_set_identifier.map(|identifier| identifier.0);
  walk.number(true, SET_IDENTIFIER_BITS, identifier);
  let layers = walk.number(true, LAYER_COUNT_BITS, fields.maximum_layers_minus_one);
  walk.sublayers(fields.maximum_sublayers_minus_one);
  let layers = layers.unwrap_or_default().saturating_add(1);
  walk.run(
    true,
    layers
      .saturating_mul(LAYER_IDENTIFIER_BITS)
      .saturating_add(FEWEST_VIDEO_REST_BITS),
  );
}

/// Visits the fields of a picture parameter set that the reader keeps (section 7.3.2.5), then the fewest bits of the
/// others.
pub(crate) fn picture_items(fields: &H266PictureParameterSetFields, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  let picture = fields.picture_parameter_set_identifier.map(|identifier| identifier.0);
  walk.number(true, PICTURE_IDENTIFIER_BITS, picture);
  let sequence = fields.sequence_parameter_set_identifier.map(|identifier| identifier.0);
  walk.number(true, SET_IDENTIFIER_BITS, sequence);
  walk.run(true, 1);
  walk.code(true, fields.picture_width_in_luma_samples);
  walk.code(true, fields.picture_height_in_luma_samples);
  walk.run(true, FEWEST_PICTURE_REST_BITS);
}

/// Visits the fields of a sequence parameter set that the details keep (section 7.3.2.4) along the branch that
/// `fields` take.
pub(crate) fn sequence_items(fields: &H266SequenceParameterSetFields, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  for identifier in [
    fields.sequence_parameter_set_identifier,
    fields.video_parameter_set_identifier,
  ] {
    walk.number(true, SET_IDENTIFIER_BITS, identifier.map(|identifier| identifier.0));
  }
  let sublayers = walk.sublayers(fields.maximum_sublayers_minus_one);
  walk.number(true, PAIR_BITS, fields.chroma_format_indication);
  walk.number(true, PAIR_BITS, fields.log2_coding_tree_unit_size_minus_five);
  let own = walk.flag(true, fields.profile_and_buffer_parameters_present_flag);
  profile_items(&mut walk, fields, own, sublayers);
  // sps_gdr_enabled_flag
  walk.run(true, 1);
  let resampling = walk.flag(true, fields.reference_picture_resampling_enabled_flag);
  walk.flag(resampling, fields.resolution_change_allowed_flag);
  walk.code(true, fields.maximum_picture_width_in_luma_samples);
  walk.code(true, fields.maximum_picture_height_in_luma_samples);
  let window = walk.flag(true, fields.conformance_window_flag);
  walk.code(window, fields.conformance_window_left_offset);
  walk.code(window, fields.conformance_window_right_offset);
  walk.code(window, fields.conformance_window_top_offset);
  walk.code(window, fields.conformance_window_bottom_offset);
  let described = walk.flag(true, fields.subpicture_information_present_flag);
  let several = walk
    .code(described, fields.number_of_subpictures_minus_one)
    .is_some_and(|count| count > 0);
  walk.run(several, SEVERAL_SUBPICTURES_BITS);
  walk.run(described, FEWEST_SUBPICTURE_BITS);
  walk.code(true, fields.bit_depth_minus_eight);
  walk.run(true, fewest_tool_bits(fields, own, sublayers));
  timing_items(&mut walk, fields, own, sublayers);
  walk.flag(true, fields.field_sequence_flag);
  usability_items(&mut walk, fields);
  let extended = walk.flag(true, fields.extension_flag);
  let range = walk.flag(extended, fields.range_extension_flag);
  walk.number(extended, EXTENSION_RESERVED_BITS, fields.extension_reserved_bits);
  walk.run(range, FEWEST_RANGE_EXTENSION_BITS);
}

/// The fields of `profile_tier_level( 1, sublayers )` (section 7.3.3.1), which the branch reads where `own`,
/// `sublayers` the sublayers less 1.
fn profile_items(walk: &mut Walk<'_>, fields: &H266SequenceParameterSetFields, own: bool, sublayers: u32) {
  walk.number(own, PROFILE_BITS, fields.profile_indication);
  walk.flag(own, fields.tier_flag);
  walk.number(own, BYTE_BITS, fields.level_indication);
  walk.flag(own, fields.frame_only_constraint_flag);
  walk.flag(own, fields.multilayer_enabled_flag);
  let constrained = walk.flag(own, fields.general_constraints_present_flag);
  walk.run(
    own,
    if constrained {
      FEWEST_CONSTRAINT_BITS
    } else {
      CONSTRAINT_ALIGNMENT_BITS
    },
  );
  let several = own && sublayers > 0;
  walk.number(several, sublayers, fields.sublayer_level_present_flags);
  // ptl_reserved_zero_bit, then the levels that the flags mark
  walk.run(several, bits(BYTE_BITS.saturating_sub(sublayers)));
  let levels = fields.sublayer_level_present_flags.unwrap_or_default().count_ones();
  walk.run(several, bits(BYTE_BITS.saturating_mul(levels)));
  let profiles = walk.number(own, BYTE_BITS, fields.number_of_sub_profiles);
  let profiles = profiles.unwrap_or_default();
  walk.run(own, profiles.saturating_mul(bits(SUB_PROFILE_BITS)));
}

/// The fewest bits of the fields from `sps_entropy_coding_sync_enabled_flag` to `sps_virtual_boundaries_enabled_flag`
/// beside those of `fields` that decide their branch, those of the picture buffer among them where `own`.
fn fewest_tool_bits(fields: &H266SequenceParameterSetFields, own: bool, sublayers: u32) -> u64 {
  let format = fields.chroma_format_indication.unwrap_or_default();
  let small = fields.log2_coding_tree_unit_size_minus_five.unwrap_or_default() == 0;
  let layered = fields
    .video_parameter_set_identifier
    .is_some_and(|identifier| identifier.0 > 0);
  let added = [
    (format != MONOCHROME, FEWEST_CHROMA_TOOL_BITS),
    (format == FOUR_TWO_ZERO, COLLOCATED_BITS),
    // sps_max_luma_transform_size_64_flag, or sps_act_enabled_flag where it is not read
    (!small || format == FOUR_FOUR_FOUR, 1),
    // sps_inter_layer_prediction_enabled_flag
    (layered, 1),
    (own, FEWEST_BUFFER_CODES_BITS),
    // sps_sublayer_dpb_params_flag
    (own && sublayers > 0, 1),
  ];
  added
    .iter()
    .filter(|(taken, _)| *taken)
    .fold(FEWEST_TOOL_BITS, |total, (_, bits)| total.saturating_add(*bits))
}

/// The timing (section 7.3.5), which the branch reads where `own` and its own flag say so: the fields that every
/// sublayer shares, then those of the highest.
fn timing_items(walk: &mut Walk<'_>, fields: &H266SequenceParameterSetFields, own: bool, sublayers: u32) {
  let timing = walk.flag(own, fields.timing_parameters_present_flag);
  walk.number(timing, TICK_BITS, fields.number_of_units_in_tick);
  walk.number(timing, TICK_BITS, fields.time_scale);
  let network = walk.flag(timing, fields.network_abstraction_layer_parameters_present_flag);
  let video = walk.flag(timing, fields.video_coding_layer_parameters_present_flag);
  walk.run(network || video, FEWEST_COMMON_BITS);
  // sps_sublayer_cpb_params_present_flag
  walk.run(timing && sublayers > 0, 1);
  walk.flag(timing, fields.fixed_picture_rate_general_flag);
  // A flag not read takes the branch of the fewest bits, a rate fixed throughout.
  let general = fields.fixed_picture_rate_general_flag != Some(false);
  let within = walk.flag(timing && !general, fields.fixed_picture_rate_within_sequence_flag);
  walk.code(
    timing && (general || within),
    fields.elemental_duration_in_ticks_minus_one,
  );
  let lists = u64::from(u8::from(network).saturating_add(u8::from(video)));
  walk.run(timing, lists.saturating_mul(FEWEST_BUFFER_BITS));
}
