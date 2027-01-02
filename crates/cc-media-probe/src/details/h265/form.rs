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

//! The values that each field of an H.265 parameter set, of its `hrd_parameters()`, of the configuration record, of its
//! arrays and of the activation can have by itself (ITU-T H.265, sections 7.3.2, 7.3.3 and E.2, and the committed
//! description of ISO/IEC 14496-15, section 3), which is all that the reader of the form asks of it, in a record alone
//! as in its details (JSON guide section 8.12). A mask of the sub-layers, or of the bits reserved for them, takes every
//! value of its type here, since another field states how many sub-layers there are.

#[cfg(feature = "serde")]
use super::constants::{
  ACTIVATION_MESSAGE, ARRAY_MESSAGE, CONFIGURATION_MESSAGE, DECODER_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE,
  UNIT_TYPE_BITS, VIDEO_MESSAGE,
};
use super::constants::{
  CONSTRAINT_BITS, DELAY_LENGTH_BITS, EXTENSION_RESERVED_BITS, FIVE_RESERVED_BITS, FOUR_RESERVED_BITS, LAYER_BITS,
  PAIR_BITS, PROFILE_BITS, PROFILE_SPACE_BITS, SAMPLE_DEPTH_BITS, SCALE_BITS, SEGMENTATION_BITS, SIX_RESERVED_BITS,
  TRIPLE_BITS, VIDEO_IDENTIFIER_BITS,
};
#[cfg(feature = "serde")]
use super::{H265ActivationDetails, H265ConfigurationArrayValues};
use super::{
  H265ConfigurationRecordValues, H265HypotheticalReferenceDecoderValues, H265PictureParameterSetFields,
  H265SequenceParameterSetFields, H265SubLayerValues, H265VideoParameterSetFields,
};
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::constants::{SUBLAYER_COUNT_BITS, VIDEO_FORMAT_BITS};
use crate::details::widths::{codes_fit, fits_width};

/// The value of an identifier, which the form writes as a decimal string.
fn stored(identifier: Option<Decimal<u32>>) -> Option<u32> {
  identifier.map(|identifier| identifier.0)
}

/// Whether the fields of a `profile_tier_level( )` fit their syntax elements: `general_profile_space`,
/// `general_profile_idc` and the 48 bits after the compatibility flags.
fn profile_fits(space: Option<u8>, profile: Option<u8>, constraints: Option<u64>) -> bool {
  fits_width(space, PROFILE_SPACE_BITS) && fits_width(profile, PROFILE_BITS) && fits_width(constraints, CONSTRAINT_BITS)
}

/// Whether each field of a video parameter set fits its syntax element.
pub(super) fn video_fits<Origin>(fields: &H265VideoParameterSetFields<Origin>) -> bool {
  fits_width(stored(fields.video_parameter_set_identifier), VIDEO_IDENTIFIER_BITS)
    && fits_width(fields.maximum_layers_minus_one, LAYER_BITS)
    && fits_width(fields.maximum_sub_layers_minus_one, SUBLAYER_COUNT_BITS)
    && fits_width(fields.maximum_layer_identifier, LAYER_BITS)
    && profile_fits(
      fields.profile_space,
      fields.profile_indication,
      fields.constraint_indicator_flags,
    )
    && codes_fit(
      &[
        fields.number_of_layer_sets_minus_one,
        fields.number_of_ticks_picture_order_count_difference_one_minus_one,
        fields.number_of_hypothetical_reference_decoder_parameters,
      ],
      &[],
    )
}

/// Whether each field of a sequence parameter set fits its syntax element.
pub(super) fn sequence_fits<Origin>(fields: &H265SequenceParameterSetFields<Origin>) -> bool {
  let codes = [
    stored(fields.sequence_parameter_set_identifier),
    fields.chroma_format_indication,
    fields.picture_width_in_luma_samples,
    fields.picture_height_in_luma_samples,
    fields.conformance_window_left_offset,
    fields.conformance_window_right_offset,
    fields.conformance_window_top_offset,
    fields.conformance_window_bottom_offset,
    fields.bit_depth_luma_minus_eight,
    fields.bit_depth_chroma_minus_eight,
    fields.log2_maximum_picture_order_count_least_significant_bits_minus_four,
    fields.log2_minimum_luma_coding_block_size_minus_three,
    fields.log2_difference_maximum_minimum_luma_coding_block_size,
    fields.log2_minimum_luma_transform_block_size_minus_two,
    fields.log2_difference_maximum_minimum_luma_transform_block_size,
    fields.maximum_transform_hierarchy_depth_inter,
    fields.maximum_transform_hierarchy_depth_intra,
    fields.log2_minimum_pulse_code_modulation_luma_coding_block_size_minus_three,
    fields.log2_difference_maximum_minimum_pulse_code_modulation_luma_coding_block_size,
    fields.number_of_short_term_reference_picture_sets,
    fields.number_of_long_term_reference_pictures,
    fields.chroma_sample_location_type_top_field,
    fields.chroma_sample_location_type_bottom_field,
    fields.default_display_window_left_offset,
    fields.default_display_window_right_offset,
    fields.default_display_window_top_offset,
    fields.default_display_window_bottom_offset,
    fields.number_of_ticks_picture_order_count_difference_one_minus_one,
    fields.minimum_spatial_segmentation_indication,
    fields.maximum_bytes_per_picture_denominator,
    fields.maximum_bits_per_minimum_coding_unit_denominator,
    fields.log2_maximum_motion_vector_length_horizontal,
    fields.log2_maximum_motion_vector_length_vertical,
  ];
  codes_fit(&codes, &[])
    && fits_width(stored(fields.video_parameter_set_identifier), VIDEO_IDENTIFIER_BITS)
    && fits_width(fields.maximum_sub_layers_minus_one, SUBLAYER_COUNT_BITS)
    && profile_fits(
      fields.profile_space,
      fields.profile_indication,
      fields.constraint_indicator_flags,
    )
    && fits_width(
      fields.pulse_code_modulation_sample_bit_depth_luma_minus_one,
      SAMPLE_DEPTH_BITS,
    )
    && fits_width(
      fields.pulse_code_modulation_sample_bit_depth_chroma_minus_one,
      SAMPLE_DEPTH_BITS,
    )
    && fits_width(fields.video_format, VIDEO_FORMAT_BITS)
    && fits_width(fields.extension_reserved_bits, EXTENSION_RESERVED_BITS)
    && fields.hypothetical_reference_decoder.as_ref().is_none_or(decoder_fits)
}

/// Whether both identifiers of a picture parameter set fit their codes.
pub(super) fn picture_fits<Origin>(fields: &H265PictureParameterSetFields<Origin>) -> bool {
  let identifiers = [
    stored(fields.picture_parameter_set_identifier),
    stored(fields.sequence_parameter_set_identifier),
  ];
  codes_fit(&identifiers, &[])
}

/// Whether each field of an `hrd_parameters()` fits its syntax element.
pub(super) fn decoder_fits(fields: &H265HypotheticalReferenceDecoderValues) -> bool {
  let lengths = [
    fields.decoding_unit_coded_picture_buffer_removal_delay_increment_length_minus_one,
    fields.decoded_picture_buffer_output_delay_decoding_unit_length_minus_one,
    fields.initial_coded_picture_buffer_removal_delay_length_minus_one,
    fields.access_unit_coded_picture_buffer_removal_delay_length_minus_one,
    fields.decoded_picture_buffer_output_delay_length_minus_one,
  ];
  let scales = [
    fields.bit_rate_scale,
    fields.coded_picture_buffer_size_scale,
    fields.coded_picture_buffer_size_decoding_unit_scale,
  ];
  lengths.into_iter().all(|length| fits_width(length, DELAY_LENGTH_BITS))
    && scales.into_iter().all(|scale| fits_width(scale, SCALE_BITS))
    && fields.sub_layers.as_slice().iter().all(sub_layer_fits)
}

/// Whether both codes of a sub-layer of an `hrd_parameters()` fit.
fn sub_layer_fits(fields: &H265SubLayerValues) -> bool {
  let codes = [
    fields.elemental_duration_in_ticks_minus_one,
    fields.coded_picture_buffer_count_minus_one,
  ];
  codes_fit(&codes, &[])
}

/// Whether each field of a configuration record fits its syntax element.
pub(super) fn configuration_fits(values: &H265ConfigurationRecordValues) -> bool {
  let widths = [
    (values.profile_space, PROFILE_SPACE_BITS),
    (values.profile_indication, PROFILE_BITS),
    (values.reserved_before_minimum_spatial_segmentation, FOUR_RESERVED_BITS),
    (values.reserved_before_parallelism_type, SIX_RESERVED_BITS),
    (values.parallelism_type, PAIR_BITS),
    (values.reserved_before_chroma_format, SIX_RESERVED_BITS),
    (values.chroma_format, PAIR_BITS),
    (values.reserved_before_bit_depth_luma, FIVE_RESERVED_BITS),
    (values.bit_depth_luma_minus_eight, TRIPLE_BITS),
    (values.reserved_before_bit_depth_chroma, FIVE_RESERVED_BITS),
    (values.bit_depth_chroma_minus_eight, TRIPLE_BITS),
    (values.constant_frame_rate, PAIR_BITS),
    (values.number_of_temporal_layers, TRIPLE_BITS),
    (values.length_size_minus_one, PAIR_BITS),
  ];
  widths.iter().all(|&(value, width)| fits_width(value, width))
    && fits_width(values.minimum_spatial_segmentation_indication, SEGMENTATION_BITS)
    && fits_width(values.constraint_indicator_flags, CONSTRAINT_BITS)
}

/// The rule of a video parameter set's own fields, alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
pub(super) fn check_video<Origin>(fields: &H265VideoParameterSetFields<Origin>) -> Result<(), &'static str> {
  video_fits(fields).then_some(()).ok_or(VIDEO_MESSAGE)
}

/// The rule of a sequence parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_sequence<Origin>(fields: &H265SequenceParameterSetFields<Origin>) -> Result<(), &'static str> {
  sequence_fits(fields).then_some(()).ok_or(SEQUENCE_MESSAGE)
}

/// The rule of a picture parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_picture<Origin>(fields: &H265PictureParameterSetFields<Origin>) -> Result<(), &'static str> {
  picture_fits(fields).then_some(()).ok_or(PICTURE_MESSAGE)
}

/// The rule of one `hrd_parameters()`.
#[cfg(feature = "serde")]
pub(super) fn check_decoder(fields: &H265HypotheticalReferenceDecoderValues) -> Result<(), &'static str> {
  decoder_fits(fields).then_some(()).ok_or(DECODER_MESSAGE)
}

/// The rule of one sub-layer of an `hrd_parameters()`.
#[cfg(feature = "serde")]
pub(super) fn check_sub_layer(fields: &H265SubLayerValues) -> Result<(), &'static str> {
  sub_layer_fits(fields).then_some(()).ok_or(DECODER_MESSAGE)
}

/// The rule of a configuration record's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_configuration(fields: &H265ConfigurationRecordValues) -> Result<(), &'static str> {
  configuration_fits(fields).then_some(()).ok_or(CONFIGURATION_MESSAGE)
}

/// The rule of an array's header.
#[cfg(feature = "serde")]
pub(super) fn check_array(fields: &H265ConfigurationArrayValues) -> Result<(), &'static str> {
  let fits = fits_width(Some(fields.network_abstraction_layer_unit_type), UNIT_TYPE_BITS);
  fits.then_some(()).ok_or(ARRAY_MESSAGE)
}

/// The rule of the activation: an identifier that an Exp-Golomb code within 31 leading zero bits gives.
#[cfg(feature = "serde")]
pub(super) fn check_activation(activation: &H265ActivationDetails) -> Result<(), &'static str> {
  let identifier = Some(activation.picture_parameter_set_identifier());
  codes_fit(&[identifier], &[]).then_some(()).ok_or(ACTIVATION_MESSAGE)
}
