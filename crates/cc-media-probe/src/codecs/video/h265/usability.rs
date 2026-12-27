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

//! ITU-T H.265, sections E.2.1 to E.2.3: a sequence parameter set's `vui_parameters( )`, each field kept as it is read,
//! with the common fields of its `hrd_parameters( )` and those of each sub-layer, whose buffers' bit rates and sizes
//! are read past (the maintainer's choice at plan Phase 4, task 9). A `cpb_cnt_minus1` above 31 makes the set malformed
//! there.

use super::sequence::{Sequence, SequenceReading, within};
use crate::codecs::video::parameter_sets::rbsp::Halt;
use crate::codecs::video::parameter_sets::signal::signal;
use crate::details::h265::constants::{
  DELAY_LENGTH_BITS, LARGEST_BUFFER_COUNT_MINUS_ONE, SCALE_BITS, TICK_DIVISOR_BITS,
};
use crate::details::h265::{H265HypotheticalReferenceDecoderValues, H265SubLayerValues};
use crate::details::parameter_sets::constants::TICK_BITS;

/// Reads `vui_parameters( )` of a set of `sub_layers` + 1 temporal sub-layers.
pub(super) fn usability(reading: &mut SequenceReading<'_, '_>, sub_layers: u8) -> Result<(), Halt> {
  signal(reading)?;
  reading.flag(|fields| &mut fields.neutral_chroma_indication_flag)?; // neutral_chroma_indication_flag
  reading.flag(|fields| &mut fields.field_sequence_flag)?; // field_seq_flag
  reading.flag(|fields| &mut fields.frame_field_information_present_flag)?; // frame_field_info_present_flag
  // default_display_window_flag
  if reading.flag(|fields| &mut fields.default_display_window_flag)? {
    reading.unsigned(|fields| &mut fields.default_display_window_left_offset)?; // def_disp_win_left_offset
    reading.unsigned(|fields| &mut fields.default_display_window_right_offset)?; // def_disp_win_right_offset
    reading.unsigned(|fields| &mut fields.default_display_window_top_offset)?; // def_disp_win_top_offset
    reading.unsigned(|fields| &mut fields.default_display_window_bottom_offset)?; // def_disp_win_bottom_offset
  }
  // vui_timing_info_present_flag
  if reading.flag(|fields| &mut fields.timing_information_present_flag)? {
    reading.bits(TICK_BITS, |fields| &mut fields.number_of_units_in_tick)?; // vui_num_units_in_tick
    reading.bits(TICK_BITS, |fields| &mut fields.time_scale)?; // vui_time_scale
    // vui_poc_proportional_to_timing_flag
    if reading.flag(|fields| &mut fields.picture_order_count_proportional_to_timing_flag)? {
      // vui_num_ticks_poc_diff_one_minus1
      reading.unsigned(|fields| &mut fields.number_of_ticks_picture_order_count_difference_one_minus_one)?;
    }
    // vui_hrd_parameters_present_flag
    if reading.flag(|fields| &mut fields.hypothetical_reference_decoder_parameters_present_flag)? {
      reference_decoder(reading, sub_layers)?;
    }
  }
  // bitstream_restriction_flag
  if reading.flag(|fields| &mut fields.bitstream_restriction_flag)? {
    reading.flag(|fields| &mut fields.tiles_fixed_structure_flag)?; // tiles_fixed_structure_flag
    // motion_vectors_over_pic_boundaries_flag
    reading.flag(|fields| &mut fields.motion_vectors_over_picture_boundaries_flag)?;
    reading.flag(|fields| &mut fields.restricted_reference_picture_lists_flag)?; // restricted_ref_pic_lists_flag
    reading.unsigned(|fields| &mut fields.minimum_spatial_segmentation_indication)?; // min_spatial_segmentation_idc
    reading.unsigned(|fields| &mut fields.maximum_bytes_per_picture_denominator)?; // max_bytes_per_pic_denom
    // max_bits_per_min_cu_denom
    reading.unsigned(|fields| &mut fields.maximum_bits_per_minimum_coding_unit_denominator)?;
    // log2_max_mv_length_horizontal
    reading.unsigned(|fields| &mut fields.log2_maximum_motion_vector_length_horizontal)?;
    reading.unsigned(|fields| &mut fields.log2_maximum_motion_vector_length_vertical)?; // log2_max_mv_length_vertical
  }
  Ok(())
}

/// Where a sequence parameter set keeps its `hrd_parameters( )`.
fn decoder(fields: &mut Sequence) -> &mut H265HypotheticalReferenceDecoderValues {
  fields.hypothetical_reference_decoder.get_or_insert_default()
}

/// Reads `hrd_parameters( 1, sub_layers )` (section E.2.2).
fn reference_decoder(reading: &mut SequenceReading<'_, '_>, sub_layers: u8) -> Result<(), Halt> {
  // nal_hrd_parameters_present_flag, then vcl_hrd_parameters_present_flag
  let network = reading.flag(|fields| &mut decoder(fields).network_abstraction_layer_parameters_present_flag)?;
  let video = reading.flag(|fields| &mut decoder(fields).video_coding_layer_parameters_present_flag)?;
  let mut units = false;
  if network || video {
    // sub_pic_hrd_params_present_flag
    units = reading.flag(|fields| &mut decoder(fields).sub_picture_parameters_present_flag)?;
    if units {
      reading.bits(TICK_DIVISOR_BITS, |fields| &mut decoder(fields).tick_divisor_minus_two)?; // tick_divisor_minus2
      // du_cpb_removal_delay_increment_length_minus1
      reading.bits(DELAY_LENGTH_BITS, |fields| {
        &mut decoder(fields).decoding_unit_coded_picture_buffer_removal_delay_increment_length_minus_one
      })?;
      // sub_pic_cpb_params_in_pic_timing_sei_flag
      reading.flag(|fields| &mut decoder(fields).sub_picture_parameters_in_picture_timing_message_flag)?;
      // dpb_output_delay_du_length_minus1
      reading.bits(DELAY_LENGTH_BITS, |fields| {
        &mut decoder(fields).decoded_picture_buffer_output_delay_decoding_unit_length_minus_one
      })?;
    }
    reading.bits(SCALE_BITS, |fields| &mut decoder(fields).bit_rate_scale)?; // bit_rate_scale
    reading.bits(SCALE_BITS, |fields| {
      &mut decoder(fields).coded_picture_buffer_size_scale
    })?; // cpb_size_scale
    if units {
      // cpb_size_du_scale
      reading.bits(SCALE_BITS, |fields| {
        &mut decoder(fields).coded_picture_buffer_size_decoding_unit_scale
      })?;
    }
    // initial_cpb_removal_delay_length_minus1, au_cpb_removal_delay_length_minus1, dpb_output_delay_length_minus1
    reading.bits(DELAY_LENGTH_BITS, |fields| {
      &mut decoder(fields).initial_coded_picture_buffer_removal_delay_length_minus_one
    })?;
    reading.bits(DELAY_LENGTH_BITS, |fields| {
      &mut decoder(fields).access_unit_coded_picture_buffer_removal_delay_length_minus_one
    })?;
    reading.bits(DELAY_LENGTH_BITS, |fields| {
      &mut decoder(fields).decoded_picture_buffer_output_delay_length_minus_one
    })?;
  }
  let lists = u32::from(network).saturating_add(u32::from(video));
  for _ in 0..=sub_layers {
    let buffers = sub_layer(reading)?;
    for _ in 0..buffers.saturating_mul(lists) {
      buffer(reading, units)?;
    }
  }
  Ok(())
}

/// Reads the fields of the next sub-layer, each kept as it is read: the coded picture buffers of each of its lists.
fn sub_layer(reading: &mut SequenceReading<'_, '_>) -> Result<u32, Halt> {
  let mut layer = H265SubLayerValues::default();
  let general = reading.rbsp.flag()?; // fixed_pic_rate_general_flag[ i ]
  layer.fixed_picture_rate_general_flag = Some(general);
  decoder(reading.fields).sub_layers.push(layer);
  reading.room()?;
  let mut fixed = general;
  if !general {
    fixed = reading.rbsp.flag()?; // fixed_pic_rate_within_cvs_flag[ i ]
    layer.fixed_picture_rate_within_sequence_flag = Some(fixed);
    keep(reading, layer)?;
  }
  let mut low_delay = false;
  if fixed {
    // elemental_duration_in_tc_minus1[ i ]
    layer.elemental_duration_in_ticks_minus_one = Some(reading.rbsp.unsigned()?);
  } else {
    low_delay = reading.rbsp.flag()?; // low_delay_hrd_flag[ i ]
    layer.low_delay_flag = Some(low_delay);
  }
  keep(reading, layer)?;
  if low_delay {
    // cpb_cnt_minus1[ i ] is 0 where it is not read (section E.3.2).
    return Ok(1);
  }
  let count = reading.rbsp.unsigned()?; // cpb_cnt_minus1[ i ]
  layer.coded_picture_buffer_count_minus_one = Some(count);
  keep(reading, layer)?;
  within(count, LARGEST_BUFFER_COUNT_MINUS_ONE).map(|count| count.saturating_add(1))
}

/// Keeps the fields of the last sub-layer, `layer`, read so far.
fn keep(reading: &mut SequenceReading<'_, '_>, layer: H265SubLayerValues) -> Result<(), Halt> {
  decoder(reading.fields).sub_layers.replace_last(layer);
  reading.room()
}

/// Reads past one coded picture buffer of `sub_layer_hrd_parameters( )` (section E.2.3), with the fields of decoding
/// units where `units`.
fn buffer(reading: &mut SequenceReading<'_, '_>, units: bool) -> Result<(), Halt> {
  reading.rbsp.unsigned()?; // bit_rate_value_minus1[ i ]
  reading.rbsp.unsigned()?; // cpb_size_value_minus1[ i ]
  if units {
    reading.rbsp.unsigned()?; // cpb_size_du_value_minus1[ i ]
    reading.rbsp.unsigned()?; // bit_rate_du_value_minus1[ i ]
  }
  reading.rbsp.flag()?; // cbr_flag[ i ]
  Ok(())
}
