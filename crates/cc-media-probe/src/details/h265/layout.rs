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

//! The fields of an H.265 parameter set in their order (ITU-T H.265, sections 7.3.2.1, 7.3.2.2.1, 7.3.2.3.1, 7.3.3 and
//! E.2), along the branch of the syntax that its values take, as `parameter_sets::layout` walks them. The runs that the
//! details do not keep, the profiles and levels of the sub-layers, their picture buffering, the scaling lists, the
//! reference pictures, the buffers of the HRD and the extensions that are read past, count as read once the field after
//! them is. The structures that the reader leaves unread at the end of a set, the HRD parameters of a video parameter
//! set and the 3D and screen content coding extensions of a sequence parameter set, take the bits that they need at
//! their fewest (the review of revisions 248 and 249 of plan Phase 4, task 9).

use super::constants::{
  COMPATIBILITY_BITS, CONSTRAINT_BITS, DELAY_LENGTH_BITS, EXTENSION_RESERVED_BITS, FEWEST_BUFFER_BITS,
  FEWEST_COMMON_BITS, FEWEST_DECODING_UNIT_BITS, FEWEST_FIRST_SET_BITS, FEWEST_LATER_SET_BITS, FEWEST_ORDER_COUNT_BITS,
  FEWEST_PICTURE_REST_BITS, FEWEST_SCALING_BITS, FEWEST_SCREEN_EXTENSION_BITS, FEWEST_SPATIAL_EXTENSION_BITS,
  FEWEST_SUB_LAYER_BITS, FOUR_FOUR_FOUR, LARGEST_BUFFER_COUNT_MINUS_ONE, LARGEST_ORDER_COUNT_BITS_MINUS_FOUR,
  LARGEST_SUB_LAYERS_MINUS_ONE, LAYER_BITS, LONG_TERM_FLAG_BITS, MOST_LONG_TERM_PICTURES, MOST_SHORT_TERM_SETS,
  MULTILAYER_EXTENSION_BITS, ORDERING_CODES, PROFILE_BITS, PROFILE_SPACE_BITS, RANGE_EXTENSION_BITS,
  RESERVED_ONES_BITS, SAMPLE_DEPTH_BITS, SCALE_BITS, SUB_LAYER_COUNT_BITS, SUB_LAYER_LEVEL_BITS, SUB_LAYER_PLACE_BITS,
  SUB_LAYER_PLACES, SUB_LAYER_PROFILE_BITS, TICK_DIVISOR_BITS, VIDEO_IDENTIFIER_BITS,
};
use super::{
  H265HypotheticalReferenceDecoderValues, H265PictureParameterSetFields, H265SequenceParameterSetFields,
  H265SubLayerValues, H265VideoParameterSetFields,
};
use crate::details::parameter_sets::constants::{BYTE_BITS, FEWEST_CODE_BITS, TICK_BITS};
use crate::details::parameter_sets::layout::{Item, Walk};
use crate::details::parameter_sets::signal::signal_items;
use crate::details::parameter_sets::{ProfileTierLevel, ProfileTierLevelValues, VideoSignal};

/// The bits of the sub-layers that `flags` marks, `each` for each.
fn marked(flags: Option<u8>, each: u64) -> u64 {
  u64::from(flags.unwrap_or_default().count_ones()).saturating_mul(each)
}

/// The bits of `reserved_zero_2bits`, which stand in the places of the sub-layers that a set of `sub_layers` + 1, more
/// than one, does not have (section 7.3.3).
pub(crate) fn reserved_places_bits(sub_layers: u32) -> u32 {
  SUB_LAYER_PLACES
    .saturating_sub(sub_layers)
    .saturating_mul(SUB_LAYER_PLACE_BITS)
}

/// The fields of `profile_tier_level( 1, sub_layers )` (section 7.3.3), `sub_layers` the sub-layers less 1.
fn profile_items(walk: &mut Walk<'_>, fields: &ProfileTierLevelValues, sub_layers: u32) {
  walk.number(true, PROFILE_SPACE_BITS, fields.profile_space);
  walk.flag(true, fields.tier_flag);
  walk.number(true, PROFILE_BITS, fields.profile_indication);
  walk.number(true, COMPATIBILITY_BITS, fields.profile_compatibility_flags);
  walk.number(true, CONSTRAINT_BITS, fields.constraint_indicator_flags);
  walk.number(true, BYTE_BITS, fields.level_indication);
  // The presence flags alternate, and the reader keeps both masks once all are read, each of a bit for each sub-layer.
  let several = sub_layers > 0;
  let (profiles, levels) = (
    fields.sub_layer_profile_present_flags,
    fields.sub_layer_level_present_flags,
  );
  walk.pair(several, sub_layers, profiles, levels);
  walk.number(
    several,
    reserved_places_bits(sub_layers),
    fields.sub_layer_reserved_bits,
  );
  let profiles = marked(profiles, SUB_LAYER_PROFILE_BITS);
  let levels = marked(levels, SUB_LAYER_LEVEL_BITS);
  walk.run(several, profiles.saturating_add(levels));
}

/// The flag that says whether every sub-layer states its picture buffering, then the codes of each that does.
fn ordering_items(walk: &mut Walk<'_>, flag: Option<bool>, sub_layers: u32) {
  let every = walk.flag(true, flag);
  let stated = if every { sub_layers.saturating_add(1) } else { 1 };
  walk.run(
    true,
    u64::from(stated)
      .saturating_mul(ORDERING_CODES)
      .saturating_mul(FEWEST_CODE_BITS),
  );
}

/// The sub-layers less 1 of a set that states `value` of them, beyond 6 of which its reader stops.
fn sub_layers(walk: &mut Walk<'_>, value: Option<u8>) -> u32 {
  let most = u64::from(LARGEST_SUB_LAYERS_MINUS_ONE);
  walk.number_within(true, SUB_LAYER_COUNT_BITS, value, most);
  value.map_or_default(u32::from)
}

/// The fewest bits of the `decoders` structures of `hrd_parameters( )` of a video parameter set, each behind its
/// `hrd_layer_set_idx` and, after the first, its `cprms_present_flag`, of `sub_layers` + 1 sub-layers without buffers,
/// the first with the fields common to them, which each later one can take from the one before it, and of the
/// `vps_extension_flag` after them (sections 7.3.2.1 and E.2.2).
fn fewest_decoder_bits(decoders: u32, sub_layers: u32) -> u64 {
  let decoders = u64::from(decoders);
  let layers = u64::from(sub_layers).saturating_add(1);
  let each = FEWEST_CODE_BITS.saturating_add(layers.saturating_mul(FEWEST_SUB_LAYER_BITS));
  decoders
    .saturating_mul(each)
    .saturating_add(decoders.saturating_sub(1))
    .saturating_add(FEWEST_COMMON_BITS)
    .saturating_add(1)
}

/// Visits the fields of a video parameter set (section 7.3.2.1) along the branch that `fields` take.
pub(crate) fn video_items<Origin>(fields: &H265VideoParameterSetFields<Origin>, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  let identifier = fields.video_parameter_set_identifier.map(|identifier| identifier.0);
  walk.number(true, VIDEO_IDENTIFIER_BITS, identifier);
  walk.flag(true, fields.base_layer_internal_flag);
  walk.flag(true, fields.base_layer_available_flag);
  walk.number(true, LAYER_BITS, fields.maximum_layers_minus_one);
  let sub_layers = sub_layers(&mut walk, fields.maximum_sub_layers_minus_one);
  walk.flag(true, fields.temporal_identifier_nesting_flag);
  walk.number(true, RESERVED_ONES_BITS, fields.reserved_ones);
  profile_items(&mut walk, &ProfileTierLevel::values(fields), sub_layers);
  ordering_items(
    &mut walk,
    fields.sub_layer_ordering_information_present_flag,
    sub_layers,
  );
  let layers = walk.number(true, LAYER_BITS, fields.maximum_layer_identifier);
  let sets = walk.code(true, fields.number_of_layer_sets_minus_one);
  // layer_id_included_flag of each layer of each set but the first
  let layers = layers.unwrap_or_default().saturating_add(1);
  walk.run(true, u64::from(sets.unwrap_or_default()).saturating_mul(layers));
  let timing = walk.flag(true, fields.timing_information_present_flag);
  walk.number(timing, TICK_BITS, fields.number_of_units_in_tick);
  walk.number(timing, TICK_BITS, fields.time_scale);
  let proportional = walk.flag(timing, fields.picture_order_count_proportional_to_timing_flag);
  walk.code(
    proportional,
    fields.number_of_ticks_picture_order_count_difference_one_minus_one,
  );
  let decoders = walk.code(timing, fields.number_of_hypothetical_reference_decoder_parameters);
  let decoders = decoders.unwrap_or_default();
  walk.run(decoders > 0, fewest_decoder_bits(decoders, sub_layers));
  walk.flag(decoders == 0, fields.extension_flag);
}

/// Visits the fields of a picture parameter set that the reader keeps (section 7.3.2.3.1), then the fewest bits of the
/// others.
pub(crate) fn picture_items<Origin>(fields: &H265PictureParameterSetFields<Origin>, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  walk.code(
    true,
    fields.picture_parameter_set_identifier.map(|identifier| identifier.0),
  );
  walk.code(
    true,
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
  );
  walk.run(true, FEWEST_PICTURE_REST_BITS);
}

/// Visits the fields of a sequence parameter set (sections 7.3.2.2.1 and E.2.1) along the branch that `fields` take.
pub(crate) fn sequence_items<Origin>(fields: &H265SequenceParameterSetFields<Origin>, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  let identifier = fields.video_parameter_set_identifier.map(|identifier| identifier.0);
  walk.number(true, VIDEO_IDENTIFIER_BITS, identifier);
  let sub_layers = sub_layers(&mut walk, fields.maximum_sub_layers_minus_one);
  walk.flag(true, fields.temporal_identifier_nesting_flag);
  profile_items(&mut walk, &ProfileTierLevel::values(fields), sub_layers);
  walk.code(
    true,
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
  );
  let format = walk.code(true, fields.chroma_format_indication);
  walk.flag(format == Some(FOUR_FOUR_FOUR), fields.separate_color_plane_flag);
  walk.code(true, fields.picture_width_in_luma_samples);
  walk.code(true, fields.picture_height_in_luma_samples);
  let window = walk.flag(true, fields.conformance_window_flag);
  walk.code(window, fields.conformance_window_left_offset);
  walk.code(window, fields.conformance_window_right_offset);
  walk.code(window, fields.conformance_window_top_offset);
  walk.code(window, fields.conformance_window_bottom_offset);
  walk.code(true, fields.bit_depth_luma_minus_eight);
  walk.code(true, fields.bit_depth_chroma_minus_eight);
  let order = walk.count(
    true,
    fields.log2_maximum_picture_order_count_least_significant_bits_minus_four,
    LARGEST_ORDER_COUNT_BITS_MINUS_FOUR,
  );
  ordering_items(
    &mut walk,
    fields.sub_layer_ordering_information_present_flag,
    sub_layers,
  );
  tool_items(&mut walk, fields);
  reference_items(&mut walk, fields, order);
  let vui = walk.flag(true, fields.video_usability_information_present_flag);
  usability_items(&mut walk, fields, vui, sub_layers);
  let extended = walk.flag(true, fields.extension_present_flag);
  let range = walk.flag(extended, fields.range_extension_flag);
  let layered = walk.flag(extended, fields.multilayer_extension_flag);
  let spatial = walk.flag(extended, fields.three_dimensional_extension_flag);
  let screen = walk.flag(extended, fields.screen_content_coding_extension_flag);
  walk.number(extended, EXTENSION_RESERVED_BITS, fields.extension_reserved_bits);
  walk.run(range, RANGE_EXTENSION_BITS);
  walk.run(layered, MULTILAYER_EXTENSION_BITS);
  walk.run(spatial, FEWEST_SPATIAL_EXTENSION_BITS);
  walk.run(screen, FEWEST_SCREEN_EXTENSION_BITS);
}

/// The coding tools of a sequence parameter set, from `log2_min_luma_coding_block_size_minus3` to
/// `pcm_loop_filter_disabled_flag`.
fn tool_items<Origin>(walk: &mut Walk<'_>, fields: &H265SequenceParameterSetFields<Origin>) {
  walk.code(true, fields.log2_minimum_luma_coding_block_size_minus_three);
  walk.code(true, fields.log2_difference_maximum_minimum_luma_coding_block_size);
  walk.code(true, fields.log2_minimum_luma_transform_block_size_minus_two);
  walk.code(true, fields.log2_difference_maximum_minimum_luma_transform_block_size);
  walk.code(true, fields.maximum_transform_hierarchy_depth_inter);
  walk.code(true, fields.maximum_transform_hierarchy_depth_intra);
  let scaling = walk.flag(true, fields.scaling_list_enabled_flag);
  let lists = walk.flag(scaling, fields.scaling_list_data_present_flag);
  walk.run(lists, FEWEST_SCALING_BITS);
  walk.flag(true, fields.asymmetric_motion_partitions_enabled_flag);
  walk.flag(true, fields.sample_adaptive_offset_enabled_flag);
  let modulation = walk.flag(true, fields.pulse_code_modulation_enabled_flag);
  walk.number(
    modulation,
    SAMPLE_DEPTH_BITS,
    fields.pulse_code_modulation_sample_bit_depth_luma_minus_one,
  );
  walk.number(
    modulation,
    SAMPLE_DEPTH_BITS,
    fields.pulse_code_modulation_sample_bit_depth_chroma_minus_one,
  );
  walk.code(
    modulation,
    fields.log2_minimum_pulse_code_modulation_luma_coding_block_size_minus_three,
  );
  walk.code(
    modulation,
    fields.log2_difference_maximum_minimum_pulse_code_modulation_luma_coding_block_size,
  );
  walk.flag(modulation, fields.pulse_code_modulation_loop_filter_disabled_flag);
}

/// The reference pictures of a sequence parameter set, from `num_short_term_ref_pic_sets` to
/// `strong_intra_smoothing_enabled_flag`, beside its `log2_max_pic_order_cnt_lsb_minus4`, `order`.
fn reference_items<Origin>(walk: &mut Walk<'_>, fields: &H265SequenceParameterSetFields<Origin>, order: Option<u32>) {
  let sets = walk.count(
    true,
    fields.number_of_short_term_reference_picture_sets,
    MOST_SHORT_TERM_SETS,
  );
  let later = u64::from(sets.unwrap_or_default()).saturating_sub(1);
  walk.run(
    sets.is_some_and(|sets| sets > 0),
    FEWEST_FIRST_SET_BITS.saturating_add(later.saturating_mul(FEWEST_LATER_SET_BITS)),
  );
  let long_term = walk.flag(true, fields.long_term_reference_pictures_present_flag);
  let pictures = walk.count(
    long_term,
    fields.number_of_long_term_reference_pictures,
    MOST_LONG_TERM_PICTURES,
  );
  let each = u64::from(order.unwrap_or_default())
    .saturating_add(FEWEST_ORDER_COUNT_BITS)
    .saturating_add(LONG_TERM_FLAG_BITS);
  walk.run(long_term, u64::from(pictures.unwrap_or_default()).saturating_mul(each));
  walk.flag(true, fields.temporal_motion_vector_prediction_enabled_flag);
  walk.flag(true, fields.strong_intra_smoothing_enabled_flag);
}

/// The fields of `vui_parameters( )` (section E.2.1), which the branch reads where `vui`.
fn usability_items<Origin>(
  walk: &mut Walk<'_>,
  fields: &H265SequenceParameterSetFields<Origin>,
  vui: bool,
  sub_layers: u32,
) {
  signal_items(walk, &VideoSignal::values(fields), vui);
  walk.flag(vui, fields.neutral_chroma_indication_flag);
  walk.flag(vui, fields.field_sequence_flag);
  walk.flag(vui, fields.frame_field_information_present_flag);
  let window = walk.flag(vui, fields.default_display_window_flag);
  walk.code(window, fields.default_display_window_left_offset);
  walk.code(window, fields.default_display_window_right_offset);
  walk.code(window, fields.default_display_window_top_offset);
  walk.code(window, fields.default_display_window_bottom_offset);
  let timing = walk.flag(vui, fields.timing_information_present_flag);
  walk.number(timing, TICK_BITS, fields.number_of_units_in_tick);
  walk.number(timing, TICK_BITS, fields.time_scale);
  let proportional = walk.flag(timing, fields.picture_order_count_proportional_to_timing_flag);
  walk.code(
    proportional,
    fields.number_of_ticks_picture_order_count_difference_one_minus_one,
  );
  let decoder = walk.flag(timing, fields.hypothetical_reference_decoder_parameters_present_flag);
  let unread = H265HypotheticalReferenceDecoderValues::default();
  let read = fields.hypothetical_reference_decoder.as_ref();
  decoder_items(walk, read.unwrap_or(&unread), decoder, sub_layers);
  let restricted = walk.flag(vui, fields.bitstream_restriction_flag);
  walk.flag(restricted, fields.tiles_fixed_structure_flag);
  walk.flag(restricted, fields.motion_vectors_over_picture_boundaries_flag);
  walk.flag(restricted, fields.restricted_reference_picture_lists_flag);
  walk.code(restricted, fields.minimum_spatial_segmentation_indication);
  walk.code(restricted, fields.maximum_bytes_per_picture_denominator);
  walk.code(restricted, fields.maximum_bits_per_minimum_coding_unit_denominator);
  walk.code(restricted, fields.log2_maximum_motion_vector_length_horizontal);
  walk.code(restricted, fields.log2_maximum_motion_vector_length_vertical);
}

/// The fields of `hrd_parameters( 1, sub_layers )` (section E.2.2), which the branch reads where `taken`.
pub(crate) fn decoder_items(
  walk: &mut Walk<'_>,
  fields: &H265HypotheticalReferenceDecoderValues,
  taken: bool,
  sub_layers: u32,
) {
  let network = walk.flag(taken, fields.network_abstraction_layer_parameters_present_flag);
  let video = walk.flag(taken, fields.video_coding_layer_parameters_present_flag);
  let stated = network || video;
  let units = walk.flag(stated, fields.sub_picture_parameters_present_flag);
  walk.number(units, TICK_DIVISOR_BITS, fields.tick_divisor_minus_two);
  walk.number(
    units,
    DELAY_LENGTH_BITS,
    fields.decoding_unit_coded_picture_buffer_removal_delay_increment_length_minus_one,
  );
  walk.flag(units, fields.sub_picture_parameters_in_picture_timing_message_flag);
  walk.number(
    units,
    DELAY_LENGTH_BITS,
    fields.decoded_picture_buffer_output_delay_decoding_unit_length_minus_one,
  );
  walk.number(stated, SCALE_BITS, fields.bit_rate_scale);
  walk.number(stated, SCALE_BITS, fields.coded_picture_buffer_size_scale);
  walk.number(units, SCALE_BITS, fields.coded_picture_buffer_size_decoding_unit_scale);
  for length in [
    fields.initial_coded_picture_buffer_removal_delay_length_minus_one,
    fields.access_unit_coded_picture_buffer_removal_delay_length_minus_one,
    fields.decoded_picture_buffer_output_delay_length_minus_one,
  ] {
    walk.number(stated, DELAY_LENGTH_BITS, length);
  }
  let each = if units {
    FEWEST_BUFFER_BITS.saturating_add(FEWEST_DECODING_UNIT_BITS)
  } else {
    FEWEST_BUFFER_BITS
  };
  let lists = u64::from(u8::from(network).saturating_add(u8::from(video)));
  let read = fields.sub_layers.as_slice();
  let unread = H265SubLayerValues::default();
  for index in 0..=usize::try_from(sub_layers).unwrap_or(usize::MAX) {
    let layer = read.get(index).unwrap_or(&unread);
    sub_layer_items(walk, layer, taken, lists.saturating_mul(each));
  }
}

/// The fields of one sub-layer of an `hrd_parameters( )` (section E.2.2), which the branch reads where `taken`, then
/// its buffers, `buffer` bits each at their fewest. A flag not read takes the branch of the fewest bits: a rate fixed
/// throughout, whose duration and count of buffers follow, or, where it is not fixed throughout, a low delay, after
/// which neither does.
pub(crate) fn sub_layer_items(walk: &mut Walk<'_>, fields: &H265SubLayerValues, taken: bool, buffer: u64) {
  walk.flag(taken, fields.fixed_picture_rate_general_flag);
  let general = fields.fixed_picture_rate_general_flag != Some(false);
  let within = walk.flag(taken && !general, fields.fixed_picture_rate_within_sequence_flag);
  let fixed = general || within;
  walk.code(taken && fixed, fields.elemental_duration_in_ticks_minus_one);
  walk.flag(taken && !fixed, fields.low_delay_flag);
  let low_delay = !fixed && fields.low_delay_flag != Some(false);
  let count = walk.count(
    taken && !low_delay,
    fields.coded_picture_buffer_count_minus_one,
    LARGEST_BUFFER_COUNT_MINUS_ONE,
  );
  let buffers = u64::from(count.unwrap_or_default()).saturating_add(1);
  walk.run(taken, buffers.saturating_mul(buffer));
}
