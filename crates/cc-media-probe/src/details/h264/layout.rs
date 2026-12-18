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

//! The fields of an H.264 parameter set in their order (ITU-T H.264, sections 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2),
//! along the branch of the syntax that its values take, each with the fewest bits that it can take and whether it was
//! read. A value not read takes the branch of the fewest bits, so that the fields after the last one read give the
//! fewest bits that the rest of the set can take, which the bits before its `rbsp_stop_one_bit` must hold (plan
//! section 7.4, "Malformed"), and the rules of the details check the fields read in their order (`json-output.md`
//! section 8.11). One walk gives both, so that the reader and the rules follow one syntax (R36), as AV1's do. The runs
//! that the details do not keep, the scaling lists, `offset_for_ref_frame` and the slice group map, count as read
//! once the field after them is.

use super::constants::{
  BIPREDICTION_BITS, BYTE_BITS, CHANGING_MAPS, CHROMA_PROFILES, CONSTRAINT_BITS, DELAY_LENGTH_BITS,
  EIGHT_BY_EIGHT_LISTS, EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR, EXPLICIT_MAP, EXTENDED_SAMPLE_ASPECT_RATIO,
  FEWEST_CODE_BITS, FEWEST_SCALING_LIST_BITS, FOUR_FOUR_FOUR, LARGEST_BUFFER_COUNT_MINUS_ONE, ORDER_COUNT_CYCLE,
  ORDER_COUNT_LEAST_SIGNIFICANT_BITS, PICTURE_LISTS, RECTANGLE_CORNERS, RECTANGLE_MAP, RESERVED_ZERO_BITS,
  RUN_LENGTH_MAP, SAMPLE_ASPECT_RATIO_BITS, SCALE_BITS, SEQUENCE_LISTS, SEQUENCE_LISTS_FOUR_FOUR_FOUR, TICK_BITS,
  VIDEO_FORMAT_BITS,
};
use super::{H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields, H264SequenceParameterSetFields};

/// What a field of a walk is to the details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
  /// A field that the details keep.
  Kept,
  /// A field that the details keep and that the set may end before, as those that `more_rbsp_data()` announces.
  Optional,
  /// A run that the details pass over, which counts as read once the kept field after it is.
  Run,
}

/// One field of a parameter set along the branch that its values take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Item {
  /// Whether the branch reads it.
  pub(crate) taken: bool,
  /// Whether it was read; a run's is unknown, and false.
  pub(crate) present: bool,
  /// What it is to the details.
  pub(crate) role: Role,
  /// The fewest bits that it takes on the branch.
  pub(crate) fewest: u64,
}

/// The fields that a walk visits.
struct Walk<'visit> {
  visit: &'visit mut dyn FnMut(Item),
}

impl Walk<'_> {
  /// A field of `role` and of `bits` bits, which the branch reads where `taken`.
  fn item(&mut self, role: Role, taken: bool, bits: u64, present: bool) {
    let fewest = if taken { bits } else { 0 };
    (self.visit)(Item {
      taken,
      present,
      role,
      fewest,
    });
  }

  /// A kept field of `bits` bits, which the branch reads where `taken`.
  fn field(&mut self, taken: bool, bits: u64, present: bool) {
    self.item(Role::Kept, taken, bits, present);
  }

  /// A kept field that decides the branch: its value where it was read.
  fn value<Value: Copy>(&mut self, taken: bool, bits: u64, value: Option<Value>) -> Option<Value> {
    self.field(taken, bits, value.is_some());
    value.filter(|_| taken)
  }

  /// A run of `bits` bits that the details pass over, which the branch reads where `taken`.
  fn run(&mut self, taken: bool, bits: u64) {
    self.item(Role::Run, taken, bits, false);
  }

  /// A kept field of one bit that `more_rbsp_data()` announces, so the set may end before it.
  fn optional(&mut self, present: bool) {
    self.item(Role::Optional, true, 0, present);
  }
}

/// The fewest bits of the scaling lists that `flags` mark present.
fn scaling_lists(flags: Option<u16>) -> u64 {
  u64::from(flags.unwrap_or_default().count_ones()).saturating_mul(FEWEST_SCALING_LIST_BITS)
}

/// The bits of a field of `width` bits.
fn bits(width: u32) -> u64 {
  u64::from(width)
}

/// Visits the fields of a sequence parameter set NAL unit (sections 7.3.1, 7.3.2.1.1 and E.1.1) along the branch that
/// `fields` take: `nal_ref_idc` first, which takes no bit of the RBSP.
pub(crate) fn sequence_items<Origin>(fields: &H264SequenceParameterSetFields<Origin>, visit: &mut dyn FnMut(Item)) {
  let mut walk = Walk { visit };
  walk.field(true, 0, fields.network_abstraction_layer_reference_indication.is_some());
  let profile = walk.value(true, bits(BYTE_BITS), fields.profile_indication);
  walk.field(
    true,
    bits(CONSTRAINT_BITS.saturating_sub(RESERVED_ZERO_BITS)),
    fields.constraint_set_flags.is_some(),
  );
  walk.field(true, bits(RESERVED_ZERO_BITS), fields.reserved_zero_bits.is_some());
  walk.field(true, bits(BYTE_BITS), fields.level_indication.is_some());
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.sequence_parameter_set_identifier.is_some(),
  );
  let chroma = profile.is_some_and(|profile| CHROMA_PROFILES.contains(&profile));
  let format = walk.value(chroma, FEWEST_CODE_BITS, fields.chroma_format_indication);
  let four_four_four = format == Some(FOUR_FOUR_FOUR);
  walk.field(four_four_four, 1, fields.separate_color_plane_flag.is_some());
  walk.field(chroma, FEWEST_CODE_BITS, fields.bit_depth_luma_minus_eight.is_some());
  walk.field(chroma, FEWEST_CODE_BITS, fields.bit_depth_chroma_minus_eight.is_some());
  walk.field(
    chroma,
    1,
    fields
      .quantization_parameter_prime_y_zero_transform_bypass_flag
      .is_some(),
  );
  let matrix = walk.value(chroma, 1, fields.sequence_scaling_matrix_present_flag) == Some(true);
  let lists = if four_four_four {
    SEQUENCE_LISTS_FOUR_FOUR_FOUR
  } else {
    SEQUENCE_LISTS
  };
  // The lists come with their flags, which the details keep once all are read, so the run comes first.
  walk.run(matrix, scaling_lists(fields.sequence_scaling_list_present_flags));
  walk.field(
    matrix,
    bits(lists),
    fields.sequence_scaling_list_present_flags.is_some(),
  );
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.log2_maximum_frame_number_minus_four.is_some(),
  );
  let order = walk.value(true, FEWEST_CODE_BITS, fields.picture_order_count_type);
  walk.field(
    order == Some(ORDER_COUNT_LEAST_SIGNIFICANT_BITS),
    FEWEST_CODE_BITS,
    fields
      .log2_maximum_picture_order_count_least_significant_bits_minus_four
      .is_some(),
  );
  let cycle = order == Some(ORDER_COUNT_CYCLE);
  walk.field(cycle, 1, fields.delta_picture_order_always_zero_flag.is_some());
  walk.field(
    cycle,
    FEWEST_CODE_BITS,
    fields.offset_for_non_reference_picture.is_some(),
  );
  walk.field(cycle, FEWEST_CODE_BITS, fields.offset_for_top_to_bottom_field.is_some());
  let frames = walk.value(
    cycle,
    FEWEST_CODE_BITS,
    fields.number_of_reference_frames_in_picture_order_count_cycle,
  );
  walk.run(
    cycle,
    u64::from(frames.unwrap_or_default()).saturating_mul(FEWEST_CODE_BITS),
  );
  frame(&mut walk, fields);
  let vui = walk.value(true, 1, fields.video_usability_information_present_flag) == Some(true);
  usability(&mut walk, fields, vui);
}

/// The frame's fields of a sequence parameter set, from `max_num_ref_frames` to `frame_crop_bottom_offset`.
fn frame<Origin>(walk: &mut Walk<'_>, fields: &H264SequenceParameterSetFields<Origin>) {
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.maximum_number_of_reference_frames.is_some(),
  );
  walk.field(true, 1, fields.gaps_in_frame_number_value_allowed_flag.is_some());
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.picture_width_in_macroblocks_minus_one.is_some(),
  );
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.picture_height_in_map_units_minus_one.is_some(),
  );
  let frames_only = walk.value(true, 1, fields.frame_macroblocks_only_flag);
  walk.field(
    frames_only == Some(false),
    1,
    fields.macroblock_adaptive_frame_field_flag.is_some(),
  );
  walk.field(true, 1, fields.direct_8_by_8_inference_flag.is_some());
  let cropping = walk.value(true, 1, fields.frame_cropping_flag) == Some(true);
  for offset in [
    fields.frame_crop_left_offset,
    fields.frame_crop_right_offset,
    fields.frame_crop_top_offset,
    fields.frame_crop_bottom_offset,
  ] {
    walk.field(cropping, FEWEST_CODE_BITS, offset.is_some());
  }
}

/// The fields of `vui_parameters()` (section E.1.1), which the branch reads where `vui`.
fn usability<Origin>(walk: &mut Walk<'_>, fields: &H264SequenceParameterSetFields<Origin>, vui: bool) {
  let aspect = walk.value(vui, 1, fields.aspect_ratio_information_present_flag) == Some(true);
  let indication = walk.value(aspect, bits(BYTE_BITS), fields.aspect_ratio_indication);
  let extended = indication == Some(EXTENDED_SAMPLE_ASPECT_RATIO);
  walk.field(
    extended,
    bits(SAMPLE_ASPECT_RATIO_BITS),
    fields.sample_aspect_ratio_width.is_some(),
  );
  walk.field(
    extended,
    bits(SAMPLE_ASPECT_RATIO_BITS),
    fields.sample_aspect_ratio_height.is_some(),
  );
  let overscan = walk.value(vui, 1, fields.overscan_information_present_flag) == Some(true);
  walk.field(overscan, 1, fields.overscan_appropriate_flag.is_some());
  let signal = walk.value(vui, 1, fields.video_signal_type_present_flag) == Some(true);
  walk.field(signal, bits(VIDEO_FORMAT_BITS), fields.video_format.is_some());
  walk.field(signal, 1, fields.video_full_range_flag.is_some());
  let described = walk.value(signal, 1, fields.color_description_present_flag) == Some(true);
  for code_point in [
    fields.color_primaries,
    fields.transfer_characteristics,
    fields.matrix_coefficients,
  ] {
    walk.field(described, bits(BYTE_BITS), code_point.is_some());
  }
  let location = walk.value(vui, 1, fields.chroma_location_information_present_flag) == Some(true);
  walk.field(
    location,
    FEWEST_CODE_BITS,
    fields.chroma_sample_location_type_top_field.is_some(),
  );
  walk.field(
    location,
    FEWEST_CODE_BITS,
    fields.chroma_sample_location_type_bottom_field.is_some(),
  );
  let timing = walk.value(vui, 1, fields.timing_information_present_flag) == Some(true);
  walk.field(timing, bits(TICK_BITS), fields.number_of_units_in_tick.is_some());
  walk.field(timing, bits(TICK_BITS), fields.time_scale.is_some());
  walk.field(timing, 1, fields.fixed_frame_rate_flag.is_some());
  let network = walk.value(
    vui,
    1,
    fields.network_abstraction_layer_hypothetical_reference_decoder_present_flag,
  ) == Some(true);
  decoder(
    walk,
    network,
    fields.network_abstraction_layer_hypothetical_reference_decoder.as_ref(),
  );
  let video = walk.value(
    vui,
    1,
    fields.video_coding_layer_hypothetical_reference_decoder_present_flag,
  ) == Some(true);
  decoder(
    walk,
    video,
    fields.video_coding_layer_hypothetical_reference_decoder.as_ref(),
  );
  walk.field(
    network || video,
    1,
    fields.low_delay_hypothetical_reference_decoder_flag.is_some(),
  );
  walk.field(vui, 1, fields.picture_structure_present_flag.is_some());
  let restricted = walk.value(vui, 1, fields.bitstream_restriction_flag) == Some(true);
  walk.field(
    restricted,
    1,
    fields.motion_vectors_over_picture_boundaries_flag.is_some(),
  );
  for limit in [
    fields.maximum_bytes_per_picture_denominator,
    fields.maximum_bits_per_macroblock_denominator,
    fields.log2_maximum_motion_vector_length_horizontal,
    fields.log2_maximum_motion_vector_length_vertical,
    fields.maximum_number_of_reorder_frames,
    fields.maximum_decoded_frame_buffering,
  ] {
    walk.field(restricted, FEWEST_CODE_BITS, limit.is_some());
  }
}

/// Visits the fields of one `hrd_parameters()` alone, as its record's own rules read them.
#[cfg(feature = "serde")]
pub(crate) fn decoder_items(values: &H264HypotheticalReferenceDecoderValues, visit: &mut dyn FnMut(Item)) {
  decoder(&mut Walk { visit }, true, Some(values));
}

/// The fields of one `hrd_parameters()` (section E.1.2), which the branch reads where `taken`: a count above 31 reads
/// no buffer, since its loop runs past the storage that the details hold, and the reader stops there.
fn decoder(walk: &mut Walk<'_>, taken: bool, values: Option<&H264HypotheticalReferenceDecoderValues>) {
  let values = values.copied().unwrap_or_default();
  let count = walk.value(taken, FEWEST_CODE_BITS, values.coded_picture_buffer_count_minus_one);
  let within = taken && count.is_none_or(|count| count <= LARGEST_BUFFER_COUNT_MINUS_ONE);
  if taken && !within {
    // The reader stops malformed at a count beyond 31, so no field follows it.
    walk.field(true, 0, false);
  }
  walk.field(within, bits(SCALE_BITS), values.bit_rate_scale.is_some());
  walk.field(
    within,
    bits(SCALE_BITS),
    values.coded_picture_buffer_size_scale.is_some(),
  );
  let buffers = count.map_or(1, |count| count.saturating_add(1));
  let rates = values.bit_rate_values_minus_one.as_slice().len();
  let sizes = values.coded_picture_buffer_size_values_minus_one.as_slice().len();
  let constants = values.constant_bit_rate_flags.as_slice().len();
  for index in 0..usize::try_from(buffers).unwrap_or(usize::MAX) {
    walk.field(within, FEWEST_CODE_BITS, index < rates);
    walk.field(within, FEWEST_CODE_BITS, index < sizes);
    walk.field(within, 1, index < constants);
    if !within {
      break;
    }
  }
  for length in [
    values.initial_coded_picture_buffer_removal_delay_length_minus_one,
    values.coded_picture_buffer_removal_delay_length_minus_one,
    values.decoded_picture_buffer_output_delay_length_minus_one,
    values.time_offset_length,
  ] {
    walk.field(within, bits(DELAY_LENGTH_BITS), length.is_some());
  }
}

/// Visits the fields of a picture parameter set NAL unit (sections 7.3.1 and 7.3.2.2) along the branch that `fields`
/// take, the number of its 8 by 8 scaling lists taken from `four_four_four`, whether the sequence parameter set that
/// it names is 4:4:4, and the fewest where that is not known.
pub(crate) fn picture_items<Origin>(
  fields: &H264PictureParameterSetFields<Origin>,
  four_four_four: Option<bool>,
  visit: &mut dyn FnMut(Item),
) {
  let mut walk = Walk { visit };
  walk.field(true, 0, fields.network_abstraction_layer_reference_indication.is_some());
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.picture_parameter_set_identifier.is_some(),
  );
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields.sequence_parameter_set_identifier.is_some(),
  );
  walk.field(true, 1, fields.entropy_coding_mode_flag.is_some());
  walk.field(
    true,
    1,
    fields.bottom_field_picture_order_in_frame_present_flag.is_some(),
  );
  let groups = walk.value(true, FEWEST_CODE_BITS, fields.number_of_slice_groups_minus_one);
  let several = groups.is_some_and(|groups| groups > 0);
  let groups = u64::from(groups.unwrap_or_default());
  let map = walk.value(several, FEWEST_CODE_BITS, fields.slice_group_map_type);
  walk.run(
    map == Some(RUN_LENGTH_MAP),
    groups.saturating_add(1).saturating_mul(FEWEST_CODE_BITS),
  );
  walk.run(
    map == Some(RECTANGLE_MAP),
    groups.saturating_mul(FEWEST_CODE_BITS.saturating_mul(RECTANGLE_CORNERS)),
  );
  let changing = map.is_some_and(|map| CHANGING_MAPS.contains(&map));
  walk.field(changing, 1, fields.slice_group_change_direction_flag.is_some());
  walk.field(
    changing,
    FEWEST_CODE_BITS,
    fields.slice_group_change_rate_minus_one.is_some(),
  );
  let explicit = map == Some(EXPLICIT_MAP);
  let units = walk.value(explicit, FEWEST_CODE_BITS, fields.picture_size_in_map_units_minus_one);
  // Ceil(Log2(num_slice_groups_minus1 + 1)) bits for each map unit's `slice_group_id`.
  let identifier_bits = u64::from(u64::BITS.saturating_sub(groups.leading_zeros()));
  walk.run(
    explicit,
    u64::from(units.unwrap_or_default())
      .saturating_add(1)
      .saturating_mul(identifier_bits),
  );
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields
      .number_of_reference_indices_in_list_0_default_active_minus_one
      .is_some(),
  );
  walk.field(
    true,
    FEWEST_CODE_BITS,
    fields
      .number_of_reference_indices_in_list_1_default_active_minus_one
      .is_some(),
  );
  walk.field(true, 1, fields.weighted_prediction_flag.is_some());
  walk.field(
    true,
    bits(BIPREDICTION_BITS),
    fields.weighted_biprediction_indication.is_some(),
  );
  for offset in [
    fields.picture_initial_quantization_parameter_minus_26,
    fields.picture_initial_switching_quantization_parameter_minus_26,
    fields.chroma_quantization_parameter_index_offset,
  ] {
    walk.field(true, FEWEST_CODE_BITS, offset.is_some());
  }
  walk.field(true, 1, fields.deblocking_filter_control_present_flag.is_some());
  walk.field(true, 1, fields.constrained_intra_prediction_flag.is_some());
  walk.field(true, 1, fields.redundant_picture_count_present_flag.is_some());
  walk.optional(fields.transform_8_by_8_mode_flag.is_some());
  let tail = fields.transform_8_by_8_mode_flag.is_some();
  let transform = fields.transform_8_by_8_mode_flag == Some(true);
  let matrix = walk.value(tail, 1, fields.picture_scaling_matrix_present_flag) == Some(true);
  let eight = if four_four_four == Some(true) {
    EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR
  } else {
    EIGHT_BY_EIGHT_LISTS
  };
  let lists = PICTURE_LISTS.saturating_add(if transform { eight } else { 0 });
  walk.run(matrix, scaling_lists(fields.picture_scaling_list_present_flags));
  walk.field(matrix, bits(lists), fields.picture_scaling_list_present_flags.is_some());
  walk.field(
    tail,
    FEWEST_CODE_BITS,
    fields.second_chroma_quantization_parameter_index_offset.is_some(),
  );
}

/// The fewest bits that the fields of a walk not read take, a run passed over counting as read once the kept field
/// after it is.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[derive(Default)]
pub(crate) struct Fewest {
  /// The bits of the fields not read so far.
  total: u64,
  /// The bits of the runs since the last kept field.
  pending: u64,
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Fewest {
  /// Counts `item`; a field that the branch does not read takes no bit and decides nothing of the runs before it.
  pub(crate) fn visit(&mut self, item: Item) {
    if !item.taken {
      return;
    }
    if item.role == Role::Run {
      self.pending = self.pending.saturating_add(item.fewest);
    } else if item.present {
      self.pending = 0;
    } else {
      self.total = self.total.saturating_add(self.pending).saturating_add(item.fewest);
      self.pending = 0;
    }
  }

  /// The fewest bits of the fields not read.
  pub(crate) fn total(&self) -> u64 {
    self.total.saturating_add(self.pending)
  }
}
