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

//! ITU-T H.265, section 7.3.2.2.1: `seq_parameter_set_rbsp()`, each field kept as it is read, with the VUI of
//! `usability.rs`, through the flags of its extensions. The picture buffering of the sub-layers, the scaling lists and
//! the reference pictures, which decide where the fields after them lie, are read past (`runs.rs`). A set without an
//! extension, or with the range or the multilayer extension alone, whose bits are read past, ends at its trailing bits;
//! the 3D, the screen content coding and the reserved extensions are not read, but the bits after the flags must hold
//! the first two at their fewest, and the unit's last bytes must be some that a NAL unit holds (section 7.4.2). A count
//! beyond the range that the specification gives it, whose loop runs past the reader's storage, makes the set malformed
//! there.

use super::constants::{ORDER_COUNT_BITS, RANGE_EXTENSION_FLAGS};
use super::profile::{ordering, profile_tier_level, within_sub_layers};
use super::runs::{ReferenceSet, scaling_lists};
use super::usability::usability;
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h265::H265SequenceParameterSetFields;
use crate::details::h265::constants::{
  EXTENSION_RESERVED_BITS, FOUR_FOUR_FOUR, LARGEST_ORDER_COUNT_BITS_MINUS_FOUR, MOST_LONG_TERM_PICTURES,
  MOST_SHORT_TERM_SETS, SAMPLE_DEPTH_BITS, SUB_LAYER_COUNT_BITS, VIDEO_IDENTIFIER_BITS,
};
use crate::details::h265::layout::sequence_items;
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::layout::fewest_bits;

/// A sequence parameter set's fields as the parser keeps them, without the origin that the details give.
pub(crate) type Sequence = H265SequenceParameterSetFields<()>;

/// The reading of a sequence parameter set.
pub(super) type SequenceReading<'reading, 'bytes> = Reading<'reading, 'bytes, Sequence>;

/// The fewest bits that the fields of `fields` not read take.
pub(super) fn fewest(fields: &Sequence) -> u64 {
  fewest_bits(|visit| sequence_items(fields, visit))
}

/// `count`, malformed beyond `most`, the largest that the specification allows.
pub(super) fn within(count: u32, most: u32) -> Result<u32, Halt> {
  if count > most { Err(Halt::Malformed) } else { Ok(count) }
}

/// Reads the fields of a sequence parameter set's payload into `fields`.
pub(super) fn sequence(rbsp: &mut Rbsp<'_>, fields: &mut Sequence) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &fewest,
  };
  let identifier = reading.rbsp.bits(VIDEO_IDENTIFIER_BITS)?; // sps_video_parameter_set_id
  reading.fields.video_parameter_set_identifier = Some(Decimal(identifier));
  reading.room()?;
  // sps_max_sub_layers_minus1
  let sub_layers = reading.bits(SUB_LAYER_COUNT_BITS, |fields| &mut fields.maximum_sub_layers_minus_one)?;
  let sub_layers = within_sub_layers(sub_layers)?;
  reading.flag(|fields| &mut fields.temporal_identifier_nesting_flag)?; // sps_temporal_id_nesting_flag
  profile_tier_level(&mut reading, sub_layers)?;
  reading.identifier(|fields| &mut fields.sequence_parameter_set_identifier)?; // sps_seq_parameter_set_id
  pictures(&mut reading)?;
  // log2_max_pic_order_cnt_lsb_minus4
  let order =
    reading.unsigned(|fields| &mut fields.log2_maximum_picture_order_count_least_significant_bits_minus_four)?;
  let order = within(order, LARGEST_ORDER_COUNT_BITS_MINUS_FOUR)?;
  // sps_sub_layer_ordering_info_present_flag
  ordering(
    &mut reading,
    |fields| &mut fields.sub_layer_ordering_information_present_flag,
    sub_layers,
  )?;
  coding_tools(&mut reading)?;
  references(&mut reading, order)?;
  reading.flag(|fields| &mut fields.temporal_motion_vector_prediction_enabled_flag)?; // sps_temporal_mvp_enabled_flag
  reading.flag(|fields| &mut fields.strong_intra_smoothing_enabled_flag)?; // strong_intra_smoothing_enabled_flag
  // vui_parameters_present_flag
  if reading.flag(|fields| &mut fields.video_usability_information_present_flag)? {
    usability(&mut reading, sub_layers)?;
  }
  extensions(&mut reading)
}

/// The chroma format, the picture's size, its conformance window and the bit depths.
fn pictures(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  // chroma_format_idc
  if reading.unsigned(|fields| &mut fields.chroma_format_indication)? == FOUR_FOUR_FOUR {
    reading.flag(|fields| &mut fields.separate_color_plane_flag)?; // separate_colour_plane_flag
  }
  reading.unsigned(|fields| &mut fields.picture_width_in_luma_samples)?; // pic_width_in_luma_samples
  reading.unsigned(|fields| &mut fields.picture_height_in_luma_samples)?; // pic_height_in_luma_samples
  // conformance_window_flag
  if reading.flag(|fields| &mut fields.conformance_window_flag)? {
    reading.unsigned(|fields| &mut fields.conformance_window_left_offset)?; // conf_win_left_offset
    reading.unsigned(|fields| &mut fields.conformance_window_right_offset)?; // conf_win_right_offset
    reading.unsigned(|fields| &mut fields.conformance_window_top_offset)?; // conf_win_top_offset
    reading.unsigned(|fields| &mut fields.conformance_window_bottom_offset)?; // conf_win_bottom_offset
  }
  reading.unsigned(|fields| &mut fields.bit_depth_luma_minus_eight)?; // bit_depth_luma_minus8
  reading.unsigned(|fields| &mut fields.bit_depth_chroma_minus_eight)?; // bit_depth_chroma_minus8
  Ok(())
}

/// The coding tools, from the smallest coding block to PCM.
fn coding_tools(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  // log2_min_luma_coding_block_size_minus3
  reading.unsigned(|fields| &mut fields.log2_minimum_luma_coding_block_size_minus_three)?;
  // log2_diff_max_min_luma_coding_block_size
  reading.unsigned(|fields| &mut fields.log2_difference_maximum_minimum_luma_coding_block_size)?;
  // log2_min_luma_transform_block_size_minus2
  reading.unsigned(|fields| &mut fields.log2_minimum_luma_transform_block_size_minus_two)?;
  // log2_diff_max_min_luma_transform_block_size
  reading.unsigned(|fields| &mut fields.log2_difference_maximum_minimum_luma_transform_block_size)?;
  // max_transform_hierarchy_depth_inter
  reading.unsigned(|fields| &mut fields.maximum_transform_hierarchy_depth_inter)?;
  // max_transform_hierarchy_depth_intra
  reading.unsigned(|fields| &mut fields.maximum_transform_hierarchy_depth_intra)?;
  // scaling_list_enabled_flag, then sps_scaling_list_data_present_flag
  if reading.flag(|fields| &mut fields.scaling_list_enabled_flag)?
    && reading.flag(|fields| &mut fields.scaling_list_data_present_flag)?
  {
    scaling_lists(reading.rbsp)?;
  }
  reading.flag(|fields| &mut fields.asymmetric_motion_partitions_enabled_flag)?; // amp_enabled_flag
  reading.flag(|fields| &mut fields.sample_adaptive_offset_enabled_flag)?; // sample_adaptive_offset_enabled_flag
  // pcm_enabled_flag
  if reading.flag(|fields| &mut fields.pulse_code_modulation_enabled_flag)? {
    // pcm_sample_bit_depth_luma_minus1, then pcm_sample_bit_depth_chroma_minus1
    reading.bits(SAMPLE_DEPTH_BITS, |fields| {
      &mut fields.pulse_code_modulation_sample_bit_depth_luma_minus_one
    })?;
    reading.bits(SAMPLE_DEPTH_BITS, |fields| {
      &mut fields.pulse_code_modulation_sample_bit_depth_chroma_minus_one
    })?;
    // log2_min_pcm_luma_coding_block_size_minus3, then log2_diff_max_min_pcm_luma_coding_block_size
    reading.unsigned(|fields| &mut fields.log2_minimum_pulse_code_modulation_luma_coding_block_size_minus_three)?;
    reading
      .unsigned(|fields| &mut fields.log2_difference_maximum_minimum_pulse_code_modulation_luma_coding_block_size)?;
    // pcm_loop_filter_disabled_flag
    reading.flag(|fields| &mut fields.pulse_code_modulation_loop_filter_disabled_flag)?;
  }
  Ok(())
}

/// The reference pictures, whose picture order counts take `order` + 4 bits, read past.
fn references(reading: &mut SequenceReading<'_, '_>, order: u32) -> Result<(), Halt> {
  // num_short_term_ref_pic_sets
  let sets = reading.unsigned(|fields| &mut fields.number_of_short_term_reference_picture_sets)?;
  let sets = within(sets, MOST_SHORT_TERM_SETS)?;
  let mut previous = None;
  for _ in 0..sets {
    previous = Some(ReferenceSet::read(reading.rbsp, previous.as_ref())?); // st_ref_pic_set( i )
  }
  // long_term_ref_pics_present_flag
  if reading.flag(|fields| &mut fields.long_term_reference_pictures_present_flag)? {
    // num_long_term_ref_pics_sps
    let count = reading.unsigned(|fields| &mut fields.number_of_long_term_reference_pictures)?;
    for _ in 0..within(count, MOST_LONG_TERM_PICTURES)? {
      // lt_ref_pic_poc_lsb_sps[ i ], then used_by_curr_pic_lt_sps_flag[ i ]
      reading.rbsp.bits::<u32>(order.saturating_add(ORDER_COUNT_BITS))?;
      reading.rbsp.flag()?;
    }
  }
  Ok(())
}

/// The flags of the extensions, then the end of the set where no extension that is not read follows.
fn extensions(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  // sps_extension_present_flag
  if !reading.flag(|fields| &mut fields.extension_present_flag)? {
    return reading.rbsp.trailing();
  }
  let range = reading.flag(|fields| &mut fields.range_extension_flag)?; // sps_range_extension_flag
  let layered = reading.flag(|fields| &mut fields.multilayer_extension_flag)?; // sps_multilayer_extension_flag
  let spatial = reading.flag(|fields| &mut fields.three_dimensional_extension_flag)?; // sps_3d_extension_flag
  let screen = reading.flag(|fields| &mut fields.screen_content_coding_extension_flag)?; // sps_scc_extension_flag
  // sps_extension_4bits
  let reserved = reading.bits(EXTENSION_RESERVED_BITS, |fields| &mut fields.extension_reserved_bits)?;
  if range {
    // transform_skip_rotation_enabled_flag to cabac_bypass_alignment_enabled_flag
    for _ in 0..RANGE_EXTENSION_FLAGS {
      reading.rbsp.flag()?;
    }
  }
  if layered {
    reading.rbsp.flag()?; // inter_view_mv_vert_constraint_flag (section F.7.3.2.2.4)
  }
  if spatial || screen || reserved != 0 {
    reading.rbsp.deferred()
  } else {
    reading.rbsp.trailing()
  }
}
