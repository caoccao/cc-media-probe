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

//! ITU-T H.264, sections E.1.1 and E.1.2: a sequence parameter set's `vui_parameters()` with its `hrd_parameters()`,
//! each field kept as it is read. A `cpb_cnt_minus1` above 31, whose loop runs past the 32 coded picture buffers that
//! the specification allows (E.2.2) and the details hold, makes the set malformed there, as FFV1's count of quantization
//! table sets beyond its storage does (plan Phase 4, task 7).

use super::rbsp::Halt;
use super::sequence::{Sequence, SequenceReading};
use crate::details::h264::constants::{
  BYTE_BITS, DELAY_LENGTH_BITS, EXTENDED_SAMPLE_ASPECT_RATIO, LARGEST_BUFFER_COUNT_MINUS_ONE, SAMPLE_ASPECT_RATIO_BITS,
  SCALE_BITS, TICK_BITS, VIDEO_FORMAT_BITS,
};
use crate::details::h264::{Entries, H264HypotheticalReferenceDecoderValues};

/// Where a sequence parameter set keeps one `hrd_parameters()`.
type Decoder = fn(&mut Sequence) -> &mut Option<H264HypotheticalReferenceDecoderValues>;

/// Reads `vui_parameters()` (section E.1.1).
pub(super) fn usability(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  // aspect_ratio_info_present_flag
  if reading.flag(|fields| &mut fields.aspect_ratio_information_present_flag)?
    && reading.bits(BYTE_BITS, |fields| &mut fields.aspect_ratio_indication)? == EXTENDED_SAMPLE_ASPECT_RATIO
  {
    reading.bits(SAMPLE_ASPECT_RATIO_BITS, |fields| &mut fields.sample_aspect_ratio_width)?; // sar_width
    reading.bits(SAMPLE_ASPECT_RATIO_BITS, |fields| {
      &mut fields.sample_aspect_ratio_height
    })?; // sar_height
  }
  // overscan_info_present_flag
  if reading.flag(|fields| &mut fields.overscan_information_present_flag)? {
    reading.flag(|fields| &mut fields.overscan_appropriate_flag)?; // overscan_appropriate_flag
  }
  // video_signal_type_present_flag
  if reading.flag(|fields| &mut fields.video_signal_type_present_flag)? {
    reading.bits(VIDEO_FORMAT_BITS, |fields| &mut fields.video_format)?; // video_format
    reading.flag(|fields| &mut fields.video_full_range_flag)?; // video_full_range_flag
    // colour_description_present_flag
    if reading.flag(|fields| &mut fields.color_description_present_flag)? {
      reading.bits(BYTE_BITS, |fields| &mut fields.color_primaries)?; // colour_primaries
      reading.bits(BYTE_BITS, |fields| &mut fields.transfer_characteristics)?; // transfer_characteristics
      reading.bits(BYTE_BITS, |fields| &mut fields.matrix_coefficients)?; // matrix_coefficients
    }
  }
  // chroma_loc_info_present_flag
  if reading.flag(|fields| &mut fields.chroma_location_information_present_flag)? {
    reading.unsigned(|fields| &mut fields.chroma_sample_location_type_top_field)?; // chroma_sample_loc_type_top_field
    reading.unsigned(|fields| &mut fields.chroma_sample_location_type_bottom_field)?; // chroma_sample_loc_type_bottom_field
  }
  // timing_info_present_flag
  if reading.flag(|fields| &mut fields.timing_information_present_flag)? {
    reading.bits(TICK_BITS, |fields| &mut fields.number_of_units_in_tick)?; // num_units_in_tick
    reading.bits(TICK_BITS, |fields| &mut fields.time_scale)?; // time_scale
    reading.flag(|fields| &mut fields.fixed_frame_rate_flag)?; // fixed_frame_rate_flag
  }
  // nal_hrd_parameters_present_flag
  let network =
    reading.flag(|fields| &mut fields.network_abstraction_layer_hypothetical_reference_decoder_present_flag)?;
  if network {
    decoder(reading, |fields| {
      &mut fields.network_abstraction_layer_hypothetical_reference_decoder
    })?;
  }
  // vcl_hrd_parameters_present_flag
  let video = reading.flag(|fields| &mut fields.video_coding_layer_hypothetical_reference_decoder_present_flag)?;
  if video {
    decoder(reading, |fields| {
      &mut fields.video_coding_layer_hypothetical_reference_decoder
    })?;
  }
  if network || video {
    reading.flag(|fields| &mut fields.low_delay_hypothetical_reference_decoder_flag)?; // low_delay_hrd_flag
  }
  reading.flag(|fields| &mut fields.picture_structure_present_flag)?; // pic_struct_present_flag
  // bitstream_restriction_flag
  if reading.flag(|fields| &mut fields.bitstream_restriction_flag)? {
    reading.flag(|fields| &mut fields.motion_vectors_over_picture_boundaries_flag)?; // motion_vectors_over_pic_boundaries_flag
    reading.unsigned(|fields| &mut fields.maximum_bytes_per_picture_denominator)?; // max_bytes_per_pic_denom
    reading.unsigned(|fields| &mut fields.maximum_bits_per_macroblock_denominator)?; // max_bits_per_mb_denom
    reading.unsigned(|fields| &mut fields.log2_maximum_motion_vector_length_horizontal)?; // log2_max_mv_length_horizontal
    reading.unsigned(|fields| &mut fields.log2_maximum_motion_vector_length_vertical)?; // log2_max_mv_length_vertical
    reading.unsigned(|fields| &mut fields.maximum_number_of_reorder_frames)?; // max_num_reorder_frames
    reading.unsigned(|fields| &mut fields.maximum_decoded_frame_buffering)?; // max_dec_frame_buffering
  }
  Ok(())
}

/// Reads one `hrd_parameters()` (section E.1.2) into the record that `place` names.
fn decoder(reading: &mut SequenceReading<'_, '_>, place: Decoder) -> Result<(), Halt> {
  let count = reading.rbsp.unsigned()?; // cpb_cnt_minus1
  let kept = place(reading.fields).get_or_insert_default();
  kept.coded_picture_buffer_count_minus_one = Some(count);
  reading.room()?;
  if count > LARGEST_BUFFER_COUNT_MINUS_ONE {
    return Err(Halt::Malformed);
  }
  stored(reading, place, SCALE_BITS, |decoder| &mut decoder.bit_rate_scale)?; // bit_rate_scale
  stored(reading, place, SCALE_BITS, |decoder| {
    &mut decoder.coded_picture_buffer_size_scale
  })?; // cpb_size_scale
  for _ in 0..=count {
    let rate = reading.rbsp.unsigned()?; // bit_rate_value_minus1[ SchedSelIdx ]
    pushed(reading, place, |decoder| &mut decoder.bit_rate_values_minus_one, rate)?;
    let size = reading.rbsp.unsigned()?; // cpb_size_value_minus1[ SchedSelIdx ]
    pushed(
      reading,
      place,
      |decoder| &mut decoder.coded_picture_buffer_size_values_minus_one,
      size,
    )?;
    let constant = reading.rbsp.flag()?; // cbr_flag[ SchedSelIdx ]
    pushed(reading, place, |decoder| &mut decoder.constant_bit_rate_flags, constant)?;
  }
  // initial_cpb_removal_delay_length_minus1
  stored(reading, place, DELAY_LENGTH_BITS, |decoder| {
    &mut decoder.initial_coded_picture_buffer_removal_delay_length_minus_one
  })?;
  // cpb_removal_delay_length_minus1
  stored(reading, place, DELAY_LENGTH_BITS, |decoder| {
    &mut decoder.coded_picture_buffer_removal_delay_length_minus_one
  })?;
  // dpb_output_delay_length_minus1
  stored(reading, place, DELAY_LENGTH_BITS, |decoder| {
    &mut decoder.decoded_picture_buffer_output_delay_length_minus_one
  })?;
  stored(reading, place, DELAY_LENGTH_BITS, |decoder| {
    &mut decoder.time_offset_length
  })?; // time_offset_length
  Ok(())
}

/// A field of `width` bits of the HRD that `place` names, kept where `slot` puts it.
fn stored(
  reading: &mut SequenceReading<'_, '_>,
  place: Decoder,
  width: u32,
  slot: fn(&mut H264HypotheticalReferenceDecoderValues) -> &mut Option<u8>,
) -> Result<(), Halt> {
  let value = reading.rbsp.bits(width)?;
  *slot(place(reading.fields).get_or_insert_default()) = Some(value);
  reading.room()
}

/// A value of the buffers' loop of the HRD that `place` names, added to the list that `slot` puts it in.
fn pushed<Item: Copy + Default>(
  reading: &mut SequenceReading<'_, '_>,
  place: Decoder,
  slot: fn(&mut H264HypotheticalReferenceDecoderValues) -> &mut Entries<Item>,
  value: Item,
) -> Result<(), Halt> {
  slot(place(reading.fields).get_or_insert_default()).push(value);
  reading.room()
}
