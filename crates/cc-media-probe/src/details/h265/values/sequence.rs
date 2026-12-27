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

//! The fields of an H.265 sequence parameter set (ITU-T H.265, sections 7.3.2.2.1, 7.3.3, 7.4.3.2 and E.2.1), which the
//! parser fills by value and the public record `H265SequenceParameterSetDetails` holds, generic over where the set was
//! read.

use super::H265HypotheticalReferenceDecoderValues;
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::origin_record;

origin_record! {
  /// The fields of one sequence parameter set with its VUI, in their order, through the flags of its extensions: a
  /// field that the set's branch of the syntax does not read is absent, and a cut leaves the fields after it absent.
  /// The picture buffering of its sub-layers, its scaling lists and its reference pictures are read past, their flags
  /// and counts kept.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265SequenceParameterSetFields<Origin> {
    /// Where the set was read.
    pub(crate) origin: Origin,
    /// `sps_video_parameter_set_id`: the video parameter set that the set names.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_parameter_set_identifier: Option<Decimal<u32>>,
    /// `sps_max_sub_layers_minus1`: the most temporal sub-layers, less 1, 0 to 6.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_sub_layers_minus_one: Option<u8>,
    /// `sps_temporal_id_nesting_flag`: whether inter prediction is restricted so that a decoder can switch up between
    /// sub-layers.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) temporal_identifier_nesting_flag: Option<bool>,
    /// `general_profile_space`: the context of `general_profile_idc`, 0 in this version of the specification.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_space: Option<u8>,
    /// `general_tier_flag`: the High tier where set, the Main tier otherwise.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) tier_flag: Option<bool>,
    /// `general_profile_idc`: the profile.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_indication: Option<u8>,
    /// `general_profile_compatibility_flag[ j ]`: the profiles that the sequence conforms to, the flag of profile 0 the
    /// highest of the 32 bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_compatibility_flags: Option<u32>,
    /// `general_progressive_source_flag`: the 48 bits after the compatibility flags: from the highest,
    /// `general_progressive_source_flag`, `general_interlaced_source_flag`, `general_non_packed_constraint_flag` and
    /// `general_frame_only_constraint_flag`, then the 44 bits whose meaning the profile gives.
    /// The form writes them as a decimal string, as it does every integer that a detail stores at 64 bits
    /// (`json-output.md` section 5.5).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) constraint_indicator_flags: Option<u64>,
    /// `general_level_idc`: 30 times the level.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level_indication: Option<u8>,
    /// `sub_layer_profile_present_flag[ i ]`: the sub-layers whose profile the set states, bit `i` for sub-layer `i`;
    /// the profiles are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_profile_present_flags: Option<u8>,
    /// `sub_layer_level_present_flag[ i ]`: the sub-layers whose level the set states, bit `i` for sub-layer `i`; the
    /// levels are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_level_present_flags: Option<u8>,
    /// `reserved_zero_2bits[ i ]`: the bits in the places of the sub-layers that the set does not have, two for each, those
    /// of the lowest the highest, up to place 7; read where the set has more than one sub-layer: 0 in this version of the
    /// specification.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_reserved_bits: Option<u16>,
    /// `sps_seq_parameter_set_id`: the identifier of the set, 0 to 15.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_parameter_set_identifier: Option<Decimal<u32>>,
    /// `chroma_format_idc`: monochrome, 4:2:0, 4:2:2 or 4:4:4 for 0 to 3 (Table 6-1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_format_indication: Option<u32>,
    /// `separate_colour_plane_flag`: read for 4:4:4: whether the three components are coded apart.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) separate_color_plane_flag: Option<bool>,
    /// `pic_width_in_luma_samples`: the width of each decoded picture.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_width_in_luma_samples: Option<u32>,
    /// `pic_height_in_luma_samples`: the height of each decoded picture.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_height_in_luma_samples: Option<u32>,
    /// `conformance_window_flag`: whether the conformance window follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_flag: Option<bool>,
    /// `conf_win_left_offset`: in chroma samples, `SubWidthC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_left_offset: Option<u32>,
    /// `conf_win_right_offset`: in chroma samples, `SubWidthC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_right_offset: Option<u32>,
    /// `conf_win_top_offset`: in chroma samples, `SubHeightC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_top_offset: Option<u32>,
    /// `conf_win_bottom_offset`: in chroma samples, `SubHeightC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_bottom_offset: Option<u32>,
    /// `bit_depth_luma_minus8`: the bit depth of the luma samples, less 8, 0 to 8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_luma_minus_eight: Option<u32>,
    /// `bit_depth_chroma_minus8`: the bit depth of the chroma samples, less 8, 0 to 8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_chroma_minus_eight: Option<u32>,
    /// `log2_max_pic_order_cnt_lsb_minus4`: the bits of `slice_pic_order_cnt_lsb`, less 4, 0 to 12.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_picture_order_count_least_significant_bits_minus_four: Option<u32>,
    /// `sps_sub_layer_ordering_info_present_flag`: whether the set states the picture buffering of every sub-layer; the
    /// values are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_ordering_information_present_flag: Option<bool>,
    /// `log2_min_luma_coding_block_size_minus3`: the smallest coding block.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_minimum_luma_coding_block_size_minus_three: Option<u32>,
    /// `log2_diff_max_min_luma_coding_block_size`: the coding tree block, above the smallest coding block.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_difference_maximum_minimum_luma_coding_block_size: Option<u32>,
    /// `log2_min_luma_transform_block_size_minus2`: the smallest transform block.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_minimum_luma_transform_block_size_minus_two: Option<u32>,
    /// `log2_diff_max_min_luma_transform_block_size`: the largest transform block, above the smallest.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_difference_maximum_minimum_luma_transform_block_size: Option<u32>,
    /// `max_transform_hierarchy_depth_inter`: the depth of the transform tree of inter-coded units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_transform_hierarchy_depth_inter: Option<u32>,
    /// `max_transform_hierarchy_depth_intra`: the depth of the transform tree of intra-coded units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_transform_hierarchy_depth_intra: Option<u32>,
    /// `scaling_list_enabled_flag`: whether scaling lists apply.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) scaling_list_enabled_flag: Option<bool>,
    /// `sps_scaling_list_data_present_flag`: whether the set states its scaling lists, which are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) scaling_list_data_present_flag: Option<bool>,
    /// `amp_enabled_flag`: whether asymmetric motion partitions may occur.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) asymmetric_motion_partitions_enabled_flag: Option<bool>,
    /// `sample_adaptive_offset_enabled_flag`: whether the sample adaptive offset filter applies.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_adaptive_offset_enabled_flag: Option<bool>,
    /// `pcm_enabled_flag`: whether PCM coding blocks may occur.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) pulse_code_modulation_enabled_flag: Option<bool>,
    /// `pcm_sample_bit_depth_luma_minus1`: the bits of a PCM luma sample, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) pulse_code_modulation_sample_bit_depth_luma_minus_one: Option<u8>,
    /// `pcm_sample_bit_depth_chroma_minus1`: the bits of a PCM chroma sample, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) pulse_code_modulation_sample_bit_depth_chroma_minus_one: Option<u8>,
    /// `log2_min_pcm_luma_coding_block_size_minus3`: the smallest PCM coding block.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_minimum_pulse_code_modulation_luma_coding_block_size_minus_three: Option<u32>,
    /// `log2_diff_max_min_pcm_luma_coding_block_size`: the largest PCM coding block, above the smallest.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_difference_maximum_minimum_pulse_code_modulation_luma_coding_block_size: Option<u32>,
    /// `pcm_loop_filter_disabled_flag`: whether the loop filter passes PCM blocks over.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) pulse_code_modulation_loop_filter_disabled_flag: Option<bool>,
    /// `num_short_term_ref_pic_sets`: the short-term reference picture sets, 0 to 64, which are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_short_term_reference_picture_sets: Option<u32>,
    /// `long_term_ref_pics_present_flag`: whether long-term reference pictures may occur.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) long_term_reference_pictures_present_flag: Option<bool>,
    /// `num_long_term_ref_pics_sps`: the candidate long-term reference pictures, 0 to 32, which are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_long_term_reference_pictures: Option<u32>,
    /// `sps_temporal_mvp_enabled_flag`: whether temporal motion vector prediction may occur.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) temporal_motion_vector_prediction_enabled_flag: Option<bool>,
    /// `strong_intra_smoothing_enabled_flag`: whether bi-linear smoothing may occur.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) strong_intra_smoothing_enabled_flag: Option<bool>,
    /// `vui_parameters_present_flag`: whether the fields of the VUI follow (section E.2.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_usability_information_present_flag: Option<bool>,
    /// `aspect_ratio_info_present_flag`: whether the sample aspect ratio follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_information_present_flag: Option<bool>,
    /// `aspect_ratio_idc`: a sample aspect ratio of Table E.1, 0 unspecified, or 255, `EXTENDED_SAR`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_indication: Option<u8>,
    /// `sar_width`: read for `EXTENDED_SAR`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_aspect_ratio_width: Option<u16>,
    /// `sar_height`: read for `EXTENDED_SAR`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_aspect_ratio_height: Option<u16>,
    /// `overscan_info_present_flag`: whether `overscan_appropriate_flag` follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) overscan_information_present_flag: Option<bool>,
    /// `overscan_appropriate_flag`: whether the pictures suit a display with overscan.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) overscan_appropriate_flag: Option<bool>,
    /// `video_signal_type_present_flag`: whether the video signal type follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_signal_type_present_flag: Option<bool>,
    /// `video_format`: component, PAL, NTSC, SECAM, MAC or unspecified (Table E.2).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_format: Option<u8>,
    /// `video_full_range_flag`: whether the samples take the full range.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_full_range_flag: Option<bool>,
    /// `colour_description_present_flag`: whether the color code points follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_description_present_flag: Option<bool>,
    /// `colour_primaries`: the primaries, whose values ITU-T H.273 shares (Table E.3).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_primaries: Option<u8>,
    /// `transfer_characteristics`: the transfer characteristics (Table E.4).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) transfer_characteristics: Option<u8>,
    /// `matrix_coeffs`: the matrix coefficients (Table E.5).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) matrix_coefficients: Option<u8>,
    /// `chroma_loc_info_present_flag`: whether the chroma sample locations follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_location_information_present_flag: Option<bool>,
    /// `chroma_sample_loc_type_top_field`: the location of the chroma samples of a top field or a frame.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_top_field: Option<u32>,
    /// `chroma_sample_loc_type_bottom_field`: the location of the chroma samples of a bottom field.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_bottom_field: Option<u32>,
    /// `neutral_chroma_indication_flag`: whether every chroma sample is neutral.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) neutral_chroma_indication_flag: Option<bool>,
    /// `field_seq_flag`: whether each picture is one field.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) field_sequence_flag: Option<bool>,
    /// `frame_field_info_present_flag`: whether picture timing messages carry `pic_struct`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_field_information_present_flag: Option<bool>,
    /// `default_display_window_flag`: whether the default display window follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) default_display_window_flag: Option<bool>,
    /// `def_disp_win_left_offset`: within the conformance window, in chroma samples.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) default_display_window_left_offset: Option<u32>,
    /// `def_disp_win_right_offset`: within the conformance window, in chroma samples.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) default_display_window_right_offset: Option<u32>,
    /// `def_disp_win_top_offset`: within the conformance window, in chroma samples.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) default_display_window_top_offset: Option<u32>,
    /// `def_disp_win_bottom_offset`: within the conformance window, in chroma samples.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) default_display_window_bottom_offset: Option<u32>,
    /// `vui_timing_info_present_flag`: whether the timing follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) timing_information_present_flag: Option<bool>,
    /// `vui_num_units_in_tick`: the units of `vui_time_scale` in a clock tick.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_units_in_tick: Option<u32>,
    /// `vui_time_scale`: the units in a second.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) time_scale: Option<u32>,
    /// `vui_poc_proportional_to_timing_flag`: whether the picture order count follows the output times.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_order_count_proportional_to_timing_flag: Option<bool>,
    /// `vui_num_ticks_poc_diff_one_minus1`: the clock ticks of a difference of 1 in picture order count, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_ticks_picture_order_count_difference_one_minus_one: Option<u32>,
    /// `vui_hrd_parameters_present_flag`: whether `hrd_parameters()` follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) hypothetical_reference_decoder_parameters_present_flag: Option<bool>,
    /// `hrd_parameters( )`: the `hrd_parameters()` that `vui_hrd_parameters_present_flag` announces, where its first
    /// field was read (section E.2.2).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) hypothetical_reference_decoder: Option<H265HypotheticalReferenceDecoderValues>,
    /// `bitstream_restriction_flag`: whether the restrictions follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bitstream_restriction_flag: Option<bool>,
    /// `tiles_fixed_structure_flag`: whether every picture has the same tiles.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) tiles_fixed_structure_flag: Option<bool>,
    /// `motion_vectors_over_pic_boundaries_flag`: whether motion vectors may refer outside the picture.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) motion_vectors_over_picture_boundaries_flag: Option<bool>,
    /// `restricted_ref_pic_lists_flag`: whether the slices of a picture share their reference picture lists.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) restricted_reference_picture_lists_flag: Option<bool>,
    /// `min_spatial_segmentation_idc`: the bound on the largest spatial segment of a picture: unless the value is 0,
    /// which states no bound, no slice, or no tile, holds more than 4 ÷ (the value + 4) of the picture's luma samples,
    /// or the picture's size keeps the like bound for wavefronts; 0 to 4095.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) minimum_spatial_segmentation_indication: Option<u32>,
    /// `max_bytes_per_pic_denom`: the most bytes of a picture, as a share of its raw size.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_bytes_per_picture_denominator: Option<u32>,
    /// `max_bits_per_min_cu_denom`: the most bits of a smallest coding unit, as a share of its raw size.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_bits_per_minimum_coding_unit_denominator: Option<u32>,
    /// `log2_max_mv_length_horizontal`: the longest horizontal motion vector.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_motion_vector_length_horizontal: Option<u32>,
    /// `log2_max_mv_length_vertical`: the longest vertical motion vector.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_maximum_motion_vector_length_vertical: Option<u32>,
    /// `sps_extension_present_flag`: whether the extension flags follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) extension_present_flag: Option<bool>,
    /// `sps_range_extension_flag`: whether the range extension follows, which is read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) range_extension_flag: Option<bool>,
    /// `sps_multilayer_extension_flag`: whether the multilayer extension follows, which is read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) multilayer_extension_flag: Option<bool>,
    /// `sps_3d_extension_flag`: whether the 3D extension follows, which is not read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) three_dimensional_extension_flag: Option<bool>,
    /// `sps_scc_extension_flag`: whether the screen content coding extension follows, which is not read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) screen_content_coding_extension_flag: Option<bool>,
    /// `sps_extension_4bits`: the extensions that this version of the specification reserves, which are not read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) extension_reserved_bits: Option<u8>,
  }
  check = super::super::validation::check_sequence;
}
