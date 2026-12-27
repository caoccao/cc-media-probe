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

//! The fields of an H.266 sequence parameter set that the details keep (ITU-T H.266, sections 7.3.2.4, 7.3.3 and
//! 7.3.5; ITU-T H.274, section 7.2), which the parser fills by value and the public record
//! `H266SequenceParameterSetDetails` holds.

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// The fields of one sequence parameter set that describe its format, in their order, through the flags of its
  /// extensions (the maintainer's choice at plan Phase 4, task 9, part 9c): a field that the set's branch of the
  /// syntax does not read is absent, and a cut leaves the fields after it absent. The coding tools, the reference
  /// picture lists and the sizes of the buffers are read past.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H266SequenceParameterSetFields {
    /// `sps_seq_parameter_set_id`: the identifier of the set, 0 to 15.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_parameter_set_identifier: Option<Decimal<u32>>,
    /// `sps_video_parameter_set_id`: the video parameter set that the set names, or 0 where it names none, so that the
    /// stream has one layer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_parameter_set_identifier: Option<Decimal<u32>>,
    /// `sps_max_sublayers_minus1`: the most temporal sublayers, less 1, 0 to 6.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_sublayers_minus_one: Option<u8>,
    /// `sps_chroma_format_idc`: monochrome, 4:2:0, 4:2:2 or 4:4:4 for 0 to 3 (Table 2).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_format_indication: Option<u8>,
    /// `sps_log2_ctu_size_minus5`: the size of a coding tree unit, 32, 64 or 128 luma samples for 0 to 2; 3 is
    /// reserved.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) log2_coding_tree_unit_size_minus_five: Option<u8>,
    /// `sps_ptl_dpb_hrd_params_present_flag`: whether the set states its profile, tier and level, the size of its
    /// picture buffer and, where the next flag says so, its timing. Where it is 0, the video parameter set states them
    /// for the layers of the stream together, and the details leave them absent.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_and_buffer_parameters_present_flag: Option<bool>,
    /// `general_profile_idc`: the profile.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_indication: Option<u8>,
    /// `general_tier_flag`: the High tier where set, the Main tier otherwise; at level 15.5 decoders ignore a 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) tier_flag: Option<bool>,
    /// `general_level_idc`: 16 times the major number of the level and 3 times its minor number.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level_indication: Option<u8>,
    /// `ptl_frame_only_constraint_flag`: whether every picture is a frame.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_only_constraint_flag: Option<bool>,
    /// `ptl_multilayer_enabled_flag`: whether the sequence may hold more than one layer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) multilayer_enabled_flag: Option<bool>,
    /// `gci_present_flag`: whether the set states general constraints, which are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) general_constraints_present_flag: Option<bool>,
    /// `ptl_sublayer_level_present_flag[ i ]`: the sublayers whose level the set states, bit `i` for sublayer `i`; the
    /// levels are read past. Read where the set has more than one sublayer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sublayer_level_present_flags: Option<u8>,
    /// `ptl_num_sub_profiles`: the sub-profiles that the set states, which are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_sub_profiles: Option<u8>,
    /// `sps_ref_pic_resampling_enabled_flag`: whether a picture may refer to one of another size.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reference_picture_resampling_enabled_flag: Option<bool>,
    /// `sps_res_change_in_clvs_allowed_flag`: whether the size of the pictures may change within a sequence.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) resolution_change_allowed_flag: Option<bool>,
    /// `sps_pic_width_max_in_luma_samples`: the largest width of a decoded picture.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_picture_width_in_luma_samples: Option<u32>,
    /// `sps_pic_height_max_in_luma_samples`: the largest height of a decoded picture.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_picture_height_in_luma_samples: Option<u32>,
    /// `sps_conformance_window_flag`: whether the conformance window follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_flag: Option<bool>,
    /// `sps_conf_win_left_offset`: in chroma samples, `SubWidthC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_left_offset: Option<u32>,
    /// `sps_conf_win_right_offset`: in chroma samples, `SubWidthC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_right_offset: Option<u32>,
    /// `sps_conf_win_top_offset`: in chroma samples, `SubHeightC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_top_offset: Option<u32>,
    /// `sps_conf_win_bottom_offset`: in chroma samples, `SubHeightC` luma samples each.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) conformance_window_bottom_offset: Option<u32>,
    /// `sps_subpic_info_present_flag`: whether the set describes its subpictures.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) subpicture_information_present_flag: Option<bool>,
    /// `sps_num_subpics_minus1`: the subpictures of each picture, less 1; their places are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_subpictures_minus_one: Option<u32>,
    /// `sps_bitdepth_minus8`: the bit depth of the luma and the chroma samples, less 8, 0 to 8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_minus_eight: Option<u32>,
    /// `sps_timing_hrd_params_present_flag`: whether the timing follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) timing_parameters_present_flag: Option<bool>,
    /// `num_units_in_tick`: the units of `time_scale` in a clock tick.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_units_in_tick: Option<u32>,
    /// `time_scale`: the units in a second.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) time_scale: Option<u32>,
    /// `general_nal_hrd_params_present_flag`: whether each sublayer states buffers for the NAL units, which are read
    /// past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) network_abstraction_layer_parameters_present_flag: Option<bool>,
    /// `general_vcl_hrd_params_present_flag`: whether each sublayer states buffers for the VCL NAL units, which are
    /// read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_coding_layer_parameters_present_flag: Option<bool>,
    /// `fixed_pic_rate_general_flag[ i ]` of the highest sublayer, whose pictures are all of the stream: whether they
    /// come at one rate, across the bounds of its sequences too.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) fixed_picture_rate_general_flag: Option<bool>,
    /// `fixed_pic_rate_within_cvs_flag[ i ]` of the highest sublayer: whether they come at one rate within a sequence.
    /// Read where the flag before it is 0, and 1 otherwise.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) fixed_picture_rate_within_sequence_flag: Option<bool>,
    /// `elemental_duration_in_tc_minus1[ i ]` of the highest sublayer: the clock ticks from a picture to the next,
    /// less 1, 0 to 2047.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) elemental_duration_in_ticks_minus_one: Option<u32>,
    /// `sps_field_seq_flag`: whether each picture is one field.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) field_sequence_flag: Option<bool>,
    /// `sps_vui_parameters_present_flag`: whether the fields of the VUI follow (ITU-T H.274, section 7.2).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_usability_information_present_flag: Option<bool>,
    /// `sps_vui_payload_size_minus1`: the bytes of the VUI, less 1, 0 to 1023.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_usability_information_payload_size_minus_one: Option<u32>,
    /// `vui_progressive_source_flag`: whether the source of the pictures is progressive, beside the next flag.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) progressive_source_flag: Option<bool>,
    /// `vui_interlaced_source_flag`: whether the source of the pictures is interlaced, beside the flag before it.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) interlaced_source_flag: Option<bool>,
    /// `vui_non_packed_constraint_flag`: whether no message of frame packing applies.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) non_packed_constraint_flag: Option<bool>,
    /// `vui_non_projected_constraint_flag`: whether no message of a projection of a sphere applies.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) non_projected_constraint_flag: Option<bool>,
    /// `vui_aspect_ratio_info_present_flag`: whether the sample aspect ratio follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_information_present_flag: Option<bool>,
    /// `vui_aspect_ratio_constant_flag`: whether the ratio applies to every picture of a sequence.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_constant_flag: Option<bool>,
    /// `vui_aspect_ratio_idc`: a sample aspect ratio of ITU-T H.273, 0 unspecified, or 255, whose ratio follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) aspect_ratio_indication: Option<u8>,
    /// `vui_sar_width`: read for an indication of 255.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_aspect_ratio_width: Option<u16>,
    /// `vui_sar_height`: read for an indication of 255.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_aspect_ratio_height: Option<u16>,
    /// `vui_overscan_info_present_flag`: whether `vui_overscan_appropriate_flag` follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) overscan_information_present_flag: Option<bool>,
    /// `vui_overscan_appropriate_flag`: whether the pictures suit a display with overscan.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) overscan_appropriate_flag: Option<bool>,
    /// `vui_colour_description_present_flag`: whether the color code points follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_description_present_flag: Option<bool>,
    /// `vui_colour_primaries`: the primaries (ITU-T H.273).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) color_primaries: Option<u8>,
    /// `vui_transfer_characteristics`: the transfer characteristics (ITU-T H.273).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) transfer_characteristics: Option<u8>,
    /// `vui_matrix_coeffs`: the matrix coefficients (ITU-T H.273).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) matrix_coefficients: Option<u8>,
    /// `vui_full_range_flag`: whether the samples take the full range.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_full_range_flag: Option<bool>,
    /// `vui_chroma_loc_info_present_flag`: whether the chroma sample locations follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_location_information_present_flag: Option<bool>,
    /// `vui_chroma_sample_loc_type_frame`: the location of the chroma samples of a frame, read for a progressive
    /// source.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_frame: Option<u32>,
    /// `vui_chroma_sample_loc_type_top_field`: that of a top field, read for any other source.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_top_field: Option<u32>,
    /// `vui_chroma_sample_loc_type_bottom_field`: that of a bottom field, read for any other source.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_location_type_bottom_field: Option<u32>,
    /// `sps_extension_flag`: whether the extension flags follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) extension_flag: Option<bool>,
    /// `sps_range_extension_flag`: whether the range extension follows, which is read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) range_extension_flag: Option<bool>,
    /// `sps_extension_7bits`: the extensions that this version of the specification reserves, which are not read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) extension_reserved_bits: Option<u8>,
  }
  check = super::super::validation::check_sequence;
}
