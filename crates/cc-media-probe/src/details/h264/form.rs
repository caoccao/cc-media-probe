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

//! The values that each field of an H.264 parameter set, of its `hrd_parameters()`, of the configuration record and of
//! the activation can have by itself (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2, and the
//! committed description of ISO/IEC 14496-15, section 2), which is all that the reader of the form asks of it, in a
//! record alone as in its details (JSON guide section 8.11).

#[cfg(feature = "serde")]
use super::H264ActivationDetails;
#[cfg(feature = "serde")]
use super::constants::{ACTIVATION_MESSAGE, CONFIGURATION_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE};
use super::constants::{
  BIPREDICTION_BITS, DELAY_LENGTH_BITS, EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR, FIVE_RESERVED_BITS, PAIR_BITS,
  PICTURE_LISTS, RECORD_DEPTH_BITS, REFERENCE_INDICATION_BITS, RESERVED_ZERO_BITS, SCALE_BITS,
  SEQUENCE_LISTS_FOUR_FOUR_FOUR, SET_COUNT_BITS, SIX_RESERVED_BITS, THREE_RESERVED_BITS,
};
use super::{
  H264ConfigurationRecordValues, H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields,
  H264SequenceParameterSetFields,
};
use crate::details::parameter_sets::constants::VIDEO_FORMAT_BITS;
use crate::details::widths::{codes_fit, fields_fit, fits_width};

/// Whether each field of `decoder` fits its syntax element.
pub(super) fn decoder_fits(decoder: &H264HypotheticalReferenceDecoderValues) -> bool {
  codes_fit(&[decoder.coded_picture_buffer_count_minus_one], &[])
    && fits_width(decoder.bit_rate_scale, SCALE_BITS)
    && fits_width(decoder.coded_picture_buffer_size_scale, SCALE_BITS)
    && [
      decoder.initial_coded_picture_buffer_removal_delay_length_minus_one,
      decoder.coded_picture_buffer_removal_delay_length_minus_one,
      decoder.decoded_picture_buffer_output_delay_length_minus_one,
      decoder.time_offset_length,
    ]
    .into_iter()
    .all(|length| fits_width(length, DELAY_LENGTH_BITS))
    && [
      decoder.bit_rate_values_minus_one,
      decoder.coded_picture_buffer_size_values_minus_one,
    ]
    .iter()
    .all(|values| !values.as_slice().contains(&u32::MAX))
}

/// Whether each field of a sequence parameter set fits its syntax element, the scaling lists the twelve of a 4:4:4 set.
pub(super) fn sequence_fits<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> bool {
  let unsigned = [
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    fields.chroma_format_indication,
    fields.bit_depth_luma_minus_eight,
    fields.bit_depth_chroma_minus_eight,
    fields.log2_maximum_frame_number_minus_four,
    fields.picture_order_count_type,
    fields.log2_maximum_picture_order_count_least_significant_bits_minus_four,
    fields.number_of_reference_frames_in_picture_order_count_cycle,
    fields.maximum_number_of_reference_frames,
    fields.picture_width_in_macroblocks_minus_one,
    fields.picture_height_in_map_units_minus_one,
    fields.frame_crop_left_offset,
    fields.frame_crop_right_offset,
    fields.frame_crop_top_offset,
    fields.frame_crop_bottom_offset,
    fields.chroma_sample_location_type_top_field,
    fields.chroma_sample_location_type_bottom_field,
    fields.maximum_bytes_per_picture_denominator,
    fields.maximum_bits_per_macroblock_denominator,
    fields.log2_maximum_motion_vector_length_horizontal,
    fields.log2_maximum_motion_vector_length_vertical,
    fields.maximum_number_of_reorder_frames,
    fields.maximum_decoded_frame_buffering,
  ];
  let signed = [
    fields.offset_for_non_reference_picture,
    fields.offset_for_top_to_bottom_field,
  ];
  // The six constraint set flags stand in the high bits, above `reserved_zero_2bits`.
  let flags_fit = fields
    .constraint_set_flags
    .is_none_or(|flags| flags.trailing_zeros() >= RESERVED_ZERO_BITS);
  let decoders = [
    &fields.network_abstraction_layer_hypothetical_reference_decoder,
    &fields.video_coding_layer_hypothetical_reference_decoder,
  ];
  codes_fit(&unsigned, &signed)
    && flags_fit
    && fits_width(
      fields.network_abstraction_layer_reference_indication,
      REFERENCE_INDICATION_BITS,
    )
    && fits_width(fields.reserved_zero_bits, RESERVED_ZERO_BITS)
    && fits_width(
      fields.sequence_scaling_list_present_flags,
      SEQUENCE_LISTS_FOUR_FOUR_FOUR,
    )
    && fits_width(fields.video_format, VIDEO_FORMAT_BITS)
    && decoders.into_iter().flatten().all(decoder_fits)
}

/// Whether each field of a picture parameter set fits its syntax element, the scaling lists the most that a set has,
/// which names a 4:4:4 sequence parameter set.
pub(super) fn picture_fits<Origin>(fields: &H264PictureParameterSetFields<Origin>) -> bool {
  let unsigned = [
    fields.picture_parameter_set_identifier.map(|identifier| identifier.0),
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    fields.number_of_slice_groups_minus_one,
    fields.slice_group_map_type,
    fields.slice_group_change_rate_minus_one,
    fields.picture_size_in_map_units_minus_one,
    fields.number_of_reference_indices_in_list_0_default_active_minus_one,
    fields.number_of_reference_indices_in_list_1_default_active_minus_one,
  ];
  let signed = [
    fields.picture_initial_quantization_parameter_minus_26,
    fields.picture_initial_switching_quantization_parameter_minus_26,
    fields.chroma_quantization_parameter_index_offset,
    fields.second_chroma_quantization_parameter_index_offset,
  ];
  codes_fit(&unsigned, &signed)
    && fits_width(
      fields.network_abstraction_layer_reference_indication,
      REFERENCE_INDICATION_BITS,
    )
    && fits_width(fields.weighted_biprediction_indication, BIPREDICTION_BITS)
    && fits_width(
      fields.picture_scaling_list_present_flags,
      PICTURE_LISTS.saturating_add(EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR),
    )
}

/// Whether each field of a configuration record fits its syntax element.
pub(super) fn configuration_fits(values: &H264ConfigurationRecordValues) -> bool {
  fields_fit!(values, {
    reserved_before_length_size: SIX_RESERVED_BITS,
    length_size_minus_one: PAIR_BITS,
    reserved_before_sequence_parameter_set_count: THREE_RESERVED_BITS,
    number_of_sequence_parameter_sets: SET_COUNT_BITS,
    reserved_before_chroma_format: SIX_RESERVED_BITS,
    chroma_format: PAIR_BITS,
    reserved_before_bit_depth_luma: FIVE_RESERVED_BITS,
    bit_depth_luma_minus_eight: RECORD_DEPTH_BITS,
    reserved_before_bit_depth_chroma: FIVE_RESERVED_BITS,
    bit_depth_chroma_minus_eight: RECORD_DEPTH_BITS,
  })
}

/// The rule of one `hrd_parameters()`, alone as inside its set (`api.md` section 3.3).
#[cfg(feature = "serde")]
pub(super) fn check_decoder(fields: &H264HypotheticalReferenceDecoderValues) -> Result<(), &'static str> {
  decoder_fits(fields).then_some(()).ok_or(SEQUENCE_MESSAGE)
}

/// The rule of a sequence parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_sequence<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> Result<(), &'static str> {
  sequence_fits(fields).then_some(()).ok_or(SEQUENCE_MESSAGE)
}

/// The rule of a picture parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_picture<Origin>(fields: &H264PictureParameterSetFields<Origin>) -> Result<(), &'static str> {
  picture_fits(fields).then_some(()).ok_or(PICTURE_MESSAGE)
}

/// The rule of a configuration record's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_configuration(values: &H264ConfigurationRecordValues) -> Result<(), &'static str> {
  configuration_fits(values).then_some(()).ok_or(CONFIGURATION_MESSAGE)
}

/// The rule of the activation: identifiers that an Exp-Golomb code within 31 leading zero bits gives.
#[cfg(feature = "serde")]
pub(super) fn check_activation(activation: &H264ActivationDetails) -> Result<(), &'static str> {
  let identifiers = [
    activation.picture_parameter_set_identifier(),
    activation.buffering_period_sequence_parameter_set_identifier(),
  ];
  codes_fit(&identifiers, &[]).then_some(()).ok_or(ACTIVATION_MESSAGE)
}
