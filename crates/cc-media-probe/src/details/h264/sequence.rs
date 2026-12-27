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

//! One H.264 sequence parameter set (ITU-T H.264, sections 7.3.2.1.1 and E.1.1), with where it was read.

use super::{H264HypotheticalReferenceDecoderDetails, H264ParameterSetOrigin, H264SequenceParameterSetFields};
use crate::details::parameter_sets::{identifier_accessors, stored_accessors};

/// One sequence parameter set NAL unit read, with where it was read (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, E.1.1
/// and E.1.2): its fields as stored, those of its VUI among them, each absent where the set's branch of the syntax does
/// not read it or where a cut fell before it. `profile_idc`, the constraint flags and `level_idc` come before
/// `seq_parameter_set_id`, so a set cut short can give the profile without its identifier (`api.md` section 11.5).
///
/// ```
/// use cc_media_probe::details::H264Details;
///
/// fn widths(details: &H264Details) -> Vec<u32> {
///     details
///         .sequence_parameter_sets()
///         .iter()
///         .filter_map(|set| set.picture_width_in_macroblocks_minus_one())
///         .map(|width| (width + 1) * 16)
///         .collect()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct H264SequenceParameterSetDetails {
  fields: H264SequenceParameterSetFields<H264ParameterSetOrigin>,
  network: Option<H264HypotheticalReferenceDecoderDetails>,
  video: Option<H264HypotheticalReferenceDecoderDetails>,
}

impl H264SequenceParameterSetDetails {
  /// Where the set was read: the configuration record, the stream's own data or a linked parameter-set track.
  #[must_use]
  pub fn origin(&self) -> &H264ParameterSetOrigin {
    &self.fields.origin
  }

  identifier_accessors! {
    fields;
    /// `seq_parameter_set_id`, the set's identifier, 0 to 31.
    sequence_parameter_set_identifier,
  }

  /// The `hrd_parameters()` of the NAL conformance point, which `nal_hrd_parameters_present_flag` announces.
  #[must_use]
  pub fn network_abstraction_layer_hypothetical_reference_decoder(
    &self,
  ) -> Option<&H264HypotheticalReferenceDecoderDetails> {
    self.network.as_ref()
  }

  /// The `hrd_parameters()` of the VCL conformance point, which `vcl_hrd_parameters_present_flag` announces.
  #[must_use]
  pub fn video_coding_layer_hypothetical_reference_decoder(&self) -> Option<&H264HypotheticalReferenceDecoderDetails> {
    self.video.as_ref()
  }

  stored_accessors! {
    fields;
    /// The NAL unit header's `nal_ref_idc`, which a parameter set does not set to 0 (section 7.4.1).
    network_abstraction_layer_reference_indication: u8,
    /// `profile_idc`.
    profile_indication: u8,
    /// `constraint_set0_flag` to `constraint_set5_flag`, bit 7 first, in the six high bits.
    constraint_set_flags: u8,
    /// `reserved_zero_2bits`, which the specification sets to 0.
    reserved_zero_bits: u8,
    /// `level_idc`.
    level_indication: u8,
    /// `chroma_format_idc`, read for the profiles that the syntax lists; 1, 4:2:0, where the set does not read it.
    chroma_format_indication: u32,
    /// `separate_colour_plane_flag`, read for `chroma_format_idc` 3.
    separate_color_plane_flag: bool,
    /// `bit_depth_luma_minus8`.
    bit_depth_luma_minus_eight: u32,
    /// `bit_depth_chroma_minus8`.
    bit_depth_chroma_minus_eight: u32,
    /// `qpprime_y_zero_transform_bypass_flag`.
    quantization_parameter_prime_y_zero_transform_bypass_flag: bool,
    /// `seq_scaling_matrix_present_flag`.
    sequence_scaling_matrix_present_flag: bool,
    /// `seq_scaling_list_present_flag` of each list, bit `i` for list `i`; the lists themselves are passed over.
    sequence_scaling_list_present_flags: u16,
    /// `log2_max_frame_num_minus4`.
    log2_maximum_frame_number_minus_four: u32,
    /// `pic_order_cnt_type`.
    picture_order_count_type: u32,
    /// `log2_max_pic_order_cnt_lsb_minus4`, read for `pic_order_cnt_type` 0.
    log2_maximum_picture_order_count_least_significant_bits_minus_four: u32,
    /// `delta_pic_order_always_zero_flag`, read for `pic_order_cnt_type` 1.
    delta_picture_order_always_zero_flag: bool,
    /// `offset_for_non_ref_pic`.
    offset_for_non_reference_picture: i32,
    /// `offset_for_top_to_bottom_field`.
    offset_for_top_to_bottom_field: i32,
    /// `num_ref_frames_in_pic_order_cnt_cycle`; the `offset_for_ref_frame` values after it are passed over.
    number_of_reference_frames_in_picture_order_count_cycle: u32,
    /// `max_num_ref_frames`.
    maximum_number_of_reference_frames: u32,
    /// `gaps_in_frame_num_value_allowed_flag`.
    gaps_in_frame_number_value_allowed_flag: bool,
    /// `pic_width_in_mbs_minus1`: the width of the decoded pictures in macroblocks, less 1.
    picture_width_in_macroblocks_minus_one: u32,
    /// `pic_height_in_map_units_minus1`: the height in slice group map units, less 1.
    picture_height_in_map_units_minus_one: u32,
    /// `frame_mbs_only_flag`: whether every coded picture is a coded frame.
    frame_macroblocks_only_flag: bool,
    /// `mb_adaptive_frame_field_flag`, read where `frame_mbs_only_flag` is 0.
    macroblock_adaptive_frame_field_flag: bool,
    /// `direct_8x8_inference_flag`.
    direct_8_by_8_inference_flag: bool,
    /// `frame_cropping_flag`.
    frame_cropping_flag: bool,
    /// `frame_crop_left_offset`, in units of `CropUnitX`.
    frame_crop_left_offset: u32,
    /// `frame_crop_right_offset`, in units of `CropUnitX`.
    frame_crop_right_offset: u32,
    /// `frame_crop_top_offset`, in units of `CropUnitY`.
    frame_crop_top_offset: u32,
    /// `frame_crop_bottom_offset`, in units of `CropUnitY`.
    frame_crop_bottom_offset: u32,
    /// `vui_parameters_present_flag`: whether the VUI's fields follow.
    video_usability_information_present_flag: bool,
    /// `aspect_ratio_info_present_flag` of the VUI (section E.1.1).
    aspect_ratio_information_present_flag: bool,
    /// `aspect_ratio_idc`: a sample aspect ratio of Table E-1, 0 unspecified, or 255, `Extended_SAR`.
    aspect_ratio_indication: u8,
    /// `sar_width`, read for `Extended_SAR`.
    sample_aspect_ratio_width: u16,
    /// `sar_height`, read for `Extended_SAR`.
    sample_aspect_ratio_height: u16,
    /// `overscan_info_present_flag`.
    overscan_information_present_flag: bool,
    /// `overscan_appropriate_flag`.
    overscan_appropriate_flag: bool,
    /// `video_signal_type_present_flag`.
    video_signal_type_present_flag: bool,
    /// `video_format`: component, PAL, NTSC, SECAM, MAC or unspecified (Table E-2).
    video_format: u8,
    /// `video_full_range_flag`.
    video_full_range_flag: bool,
    /// `colour_description_present_flag`.
    color_description_present_flag: bool,
    /// `colour_primaries`, whose values ITU-T H.273 shares (Table E-3).
    color_primaries: u8,
    /// `transfer_characteristics` (Table E-4).
    transfer_characteristics: u8,
    /// `matrix_coefficients` (Table E-5).
    matrix_coefficients: u8,
    /// `chroma_loc_info_present_flag`.
    chroma_location_information_present_flag: bool,
    /// `chroma_sample_loc_type_top_field`.
    chroma_sample_location_type_top_field: u32,
    /// `chroma_sample_loc_type_bottom_field`.
    chroma_sample_location_type_bottom_field: u32,
    /// `timing_info_present_flag`.
    timing_information_present_flag: bool,
    /// `num_units_in_tick`: the units of `time_scale` in a clock tick.
    number_of_units_in_tick: u32,
    /// `time_scale`: the units in a second.
    time_scale: u32,
    /// `fixed_frame_rate_flag`.
    fixed_frame_rate_flag: bool,
    /// `nal_hrd_parameters_present_flag`.
    network_abstraction_layer_hypothetical_reference_decoder_present_flag: bool,
    /// `vcl_hrd_parameters_present_flag`.
    video_coding_layer_hypothetical_reference_decoder_present_flag: bool,
    /// `low_delay_hrd_flag`, read where either HRD is present.
    low_delay_hypothetical_reference_decoder_flag: bool,
    /// `pic_struct_present_flag`: whether picture timing messages carry `pic_struct`.
    picture_structure_present_flag: bool,
    /// `bitstream_restriction_flag`.
    bitstream_restriction_flag: bool,
    /// `motion_vectors_over_pic_boundaries_flag`.
    motion_vectors_over_picture_boundaries_flag: bool,
    /// `max_bytes_per_pic_denom`.
    maximum_bytes_per_picture_denominator: u32,
    /// `max_bits_per_mb_denom`.
    maximum_bits_per_macroblock_denominator: u32,
    /// `log2_max_mv_length_horizontal`.
    log2_maximum_motion_vector_length_horizontal: u32,
    /// `log2_max_mv_length_vertical`.
    log2_maximum_motion_vector_length_vertical: u32,
    /// `max_num_reorder_frames`.
    maximum_number_of_reorder_frames: u32,
    /// `max_dec_frame_buffering`.
    maximum_decoded_frame_buffering: u32,
  }

  /// The record of `fields`, which the parser read or the form gave.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(fields: H264SequenceParameterSetFields<H264ParameterSetOrigin>) -> Self {
    let decoder = |values: Option<super::H264HypotheticalReferenceDecoderValues>| {
      values.as_ref().map(H264HypotheticalReferenceDecoderDetails::new)
    };
    Self {
      network: decoder(fields.network_abstraction_layer_hypothetical_reference_decoder),
      video: decoder(fields.video_coding_layer_hypothetical_reference_decoder),
      fields,
    }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &H264SequenceParameterSetFields<H264ParameterSetOrigin> {
    &self.fields
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.11).
#[cfg(feature = "serde")]
impl serde::Serialize for H264SequenceParameterSetDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.fields.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for H264SequenceParameterSetDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    H264SequenceParameterSetFields::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for H264SequenceParameterSetDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}
