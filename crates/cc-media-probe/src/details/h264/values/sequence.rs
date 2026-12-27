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

//! The fields of an H.264 sequence parameter set NAL unit (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, E.1.1 and E.1.2),
//! which the parser fills by value and the public record `H264SequenceParameterSetDetails` holds. The record is generic
//! over the set's origin, so that a parser keeps sets of one origin in storage that it copies, without the origin's
//! catch-all, and the public record keeps the origin as written, with one list of fields for both (R36).

use super::H264HypotheticalReferenceDecoderValues;
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::origin_record;

origin_record! {
  /// The fields of one sequence parameter set NAL unit, in their order: its NAL unit header's `nal_ref_idc`, then
  /// `seq_parameter_set_data()` with its `vui_parameters()`. A field that the set's branch of the syntax does not read
  /// is absent, and a cut leaves the fields after it absent. The scaling lists and `offset_for_ref_frame` are passed
  /// over, their presence flags and their count kept.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H264SequenceParameterSetFields<Origin> {
    /// Where the set was read.
    pub(crate) origin: Origin,
    /// The NAL unit header's `nal_ref_idc`, two bits, which a parameter set does not set to 0 (section 7.4.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) network_abstraction_layer_reference_indication: Option<u8>,
    /// `profile_idc`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_indication: Option<u8>,
    /// `constraint_set0_flag` to `constraint_set5_flag`, bit 7 first, in the six high bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) constraint_set_flags: Option<u8>,
    /// `reserved_zero_2bits`, which the specification sets to 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_zero_bits: Option<u8>,
    /// `level_idc`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level_indication: Option<u8>,
    /// `seq_parameter_set_id`, an identifier, 0 to 31.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_parameter_set_identifier: Option<Decimal<u32>>,
    /// `chroma_format_idc`, read for the profiles that the syntax lists.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_format_indication: Option<u32>,
    /// `separate_colour_plane_flag`, read for `chroma_format_idc` 3.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) separate_color_plane_flag: Option<bool>,
    /// `bit_depth_luma_minus8`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_luma_minus_eight: Option<u32>,
    /// `bit_depth_chroma_minus8`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_chroma_minus_eight: Option<u32>,
    /// `qpprime_y_zero_transform_bypass_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) quantization_parameter_prime_y_zero_transform_bypass_flag: Option<bool>,
    /// `seq_scaling_matrix_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_scaling_matrix_present_flag: Option<bool>,
    /// `seq_scaling_list_present_flag` of each list, bit `i` for list `i`, read once all are read: 8 lists, or 12 for
    /// `chroma_format_idc` 3.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_scaling_list_present_flags: Option<u16>,
    /// `log2_max_frame_num_minus4`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_frame_number_minus_four: Option<u32>,
    /// `pic_order_cnt_type`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_order_count_type: Option<u32>,
    /// `log2_max_pic_order_cnt_lsb_minus4`, read for `pic_order_cnt_type` 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_picture_order_count_least_significant_bits_minus_four: Option<u32>,
    /// `delta_pic_order_always_zero_flag`, read for `pic_order_cnt_type` 1, as the three fields after it are.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) delta_picture_order_always_zero_flag: Option<bool>,
    /// `offset_for_non_ref_pic`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) offset_for_non_reference_picture: Option<i32>,
    /// `offset_for_top_to_bottom_field`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) offset_for_top_to_bottom_field: Option<i32>,
    /// `num_ref_frames_in_pic_order_cnt_cycle`: the `offset_for_ref_frame` values after it, which are passed over.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_reference_frames_in_picture_order_count_cycle: Option<u32>,
    /// `max_num_ref_frames`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_number_of_reference_frames: Option<u32>,
    /// `gaps_in_frame_num_value_allowed_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) gaps_in_frame_number_value_allowed_flag: Option<bool>,
    /// `pic_width_in_mbs_minus1`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_width_in_macroblocks_minus_one: Option<u32>,
    /// `pic_height_in_map_units_minus1`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_height_in_map_units_minus_one: Option<u32>,
    /// `frame_mbs_only_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_macroblocks_only_flag: Option<bool>,
    /// `mb_adaptive_frame_field_flag`, read where `frame_mbs_only_flag` is 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) macroblock_adaptive_frame_field_flag: Option<bool>,
    /// `direct_8x8_inference_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) direct_8_by_8_inference_flag: Option<bool>,
    /// `frame_cropping_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_cropping_flag: Option<bool>,
    /// `frame_crop_left_offset`, read where `frame_cropping_flag` is 1, as the three offsets after it are.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_crop_left_offset: Option<u32>,
    /// `frame_crop_right_offset`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_crop_right_offset: Option<u32>,
    /// `frame_crop_top_offset`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_crop_top_offset: Option<u32>,
    /// `frame_crop_bottom_offset`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_crop_bottom_offset: Option<u32>,
    /// `vui_parameters_present_flag`: whether `vui_parameters()` follows, whose fields come next.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_usability_information_present_flag: Option<bool>,
    /// `aspect_ratio_info_present_flag` (section E.1.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_information_present_flag: Option<bool>,
    /// `aspect_ratio_idc`: a sample aspect ratio of Table E-1, or 255, `Extended_SAR`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_indication: Option<u8>,
    /// `sar_width`, read for `Extended_SAR`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_aspect_ratio_width: Option<u16>,
    /// `sar_height`, read for `Extended_SAR`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_aspect_ratio_height: Option<u16>,
    /// `overscan_info_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) overscan_information_present_flag: Option<bool>,
    /// `overscan_appropriate_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) overscan_appropriate_flag: Option<bool>,
    /// `video_signal_type_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_signal_type_present_flag: Option<bool>,
    /// `video_format`, three bits (Table E-2).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_format: Option<u8>,
    /// `video_full_range_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_full_range_flag: Option<bool>,
    /// `colour_description_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_description_present_flag: Option<bool>,
    /// `colour_primaries` (Table E-3).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_primaries: Option<u8>,
    /// `transfer_characteristics` (Table E-4).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) transfer_characteristics: Option<u8>,
    /// `matrix_coefficients` (Table E-5).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) matrix_coefficients: Option<u8>,
    /// `chroma_loc_info_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_location_information_present_flag: Option<bool>,
    /// `chroma_sample_loc_type_top_field`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_top_field: Option<u32>,
    /// `chroma_sample_loc_type_bottom_field`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_bottom_field: Option<u32>,
    /// `timing_info_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) timing_information_present_flag: Option<bool>,
    /// `num_units_in_tick`: the units of `time_scale` in a clock tick.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_units_in_tick: Option<u32>,
    /// `time_scale`: the units in a second.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) time_scale: Option<u32>,
    /// `fixed_frame_rate_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) fixed_frame_rate_flag: Option<bool>,
    /// `nal_hrd_parameters_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) network_abstraction_layer_hypothetical_reference_decoder_present_flag: Option<bool>,
    /// The `hrd_parameters()` that `nal_hrd_parameters_present_flag` announces, where its first field was read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) network_abstraction_layer_hypothetical_reference_decoder: Option<H264HypotheticalReferenceDecoderValues>,
    /// `vcl_hrd_parameters_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_coding_layer_hypothetical_reference_decoder_present_flag: Option<bool>,
    /// The `hrd_parameters()` that `vcl_hrd_parameters_present_flag` announces, where its first field was read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_coding_layer_hypothetical_reference_decoder: Option<H264HypotheticalReferenceDecoderValues>,
    /// `low_delay_hrd_flag`, read where either HRD is present.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) low_delay_hypothetical_reference_decoder_flag: Option<bool>,
    /// `pic_struct_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_structure_present_flag: Option<bool>,
    /// `bitstream_restriction_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bitstream_restriction_flag: Option<bool>,
    /// `motion_vectors_over_pic_boundaries_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) motion_vectors_over_picture_boundaries_flag: Option<bool>,
    /// `max_bytes_per_pic_denom`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_bytes_per_picture_denominator: Option<u32>,
    /// `max_bits_per_mb_denom`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_bits_per_macroblock_denominator: Option<u32>,
    /// `log2_max_mv_length_horizontal`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_motion_vector_length_horizontal: Option<u32>,
    /// `log2_max_mv_length_vertical`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_motion_vector_length_vertical: Option<u32>,
    /// `max_num_reorder_frames`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_number_of_reorder_frames: Option<u32>,
    /// `max_dec_frame_buffering`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_decoded_frame_buffering: Option<u32>,
  }
  check = super::super::validation::check_sequence;
}
