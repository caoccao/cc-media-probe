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

//! The names, widths and values of the H.265 details (ITU-T H.265, sections 7.3.1.2, 7.3.2, 7.3.3, 7.4.3 and E.2; the
//! committed description of ISO/IEC 14496-15, section 3), which the details, their rules and the parser share.

/// The serialized name of `H265ParameterSetOrigin::ConfigurationRecord`.
pub(crate) const CONFIGURATION_RECORD_NAME: &str = "configuration_record";
/// The serialized name of `H265ParameterSetOrigin::Sample`.
pub(crate) const SAMPLE_NAME: &str = "sample";
/// The most temporal sub-layers of a set: `sps_max_sub_layers_minus1` + 1, at most 7 (section 7.4.3.2.1).
pub(crate) const MOST_SUB_LAYERS: usize = 7;
/// The color primaries of a mastering display (section D.2.28).
pub(crate) const PRIMARIES: usize = 3;

/// The message of a video parameter set whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const VIDEO_MESSAGE: &str = "the fields of an H.265 video parameter set do not follow its syntax";
/// The message of a sequence parameter set whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const SEQUENCE_MESSAGE: &str = "the fields of an H.265 sequence parameter set do not follow its syntax";
/// The message of a picture parameter set whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const PICTURE_MESSAGE: &str = "the fields of an H.265 picture parameter set do not follow its syntax";
/// The message of an `hrd_parameters()`, or of a sub-layer of one, whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const DECODER_MESSAGE: &str = "the fields of an H.265 HRD do not follow its syntax";
/// The message of a configuration record whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const CONFIGURATION_MESSAGE: &str = "the fields of an H.265 configuration record do not follow its syntax";
/// The message of an activation whose identifier no Exp-Golomb code gives.
#[cfg(feature = "serde")]
pub(crate) const ACTIVATION_MESSAGE: &str = "an H.265 activation's identifier does not follow its syntax";
/// The message of an array whose `NAL_unit_type` is above 63.
#[cfg(feature = "serde")]
pub(crate) const ARRAY_MESSAGE: &str =
  "the NAL unit type of an H.265 configuration record's array takes more than 6 bits";

/// The bits of `NAL_unit_type` (section 7.3.1.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const UNIT_TYPE_BITS: u32 = 6;
/// The bits of `vps_video_parameter_set_id` and `sps_video_parameter_set_id` (sections 7.3.2.1 and 7.3.2.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const VIDEO_IDENTIFIER_BITS: u32 = 4;
/// The bits of `vps_max_layers_minus1` and `vps_max_layer_id` (section 7.3.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LAYER_BITS: u32 = 6;
/// The bits of `vps_max_sub_layers_minus1` and `sps_max_sub_layers_minus1`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SUB_LAYER_COUNT_BITS: u32 = 3;
/// The largest `vps_max_sub_layers_minus1` and `sps_max_sub_layers_minus1` (sections 7.4.3.1 and 7.4.3.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_SUB_LAYERS_MINUS_ONE: u8 = 6;
/// The bits of `vps_reserved_0xffff_16bits`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RESERVED_ONES_BITS: u32 = 16;
/// The bits of `general_profile_space` (section 7.3.3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PROFILE_SPACE_BITS: u32 = 2;
/// The bits of `general_profile_idc`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PROFILE_BITS: u32 = 5;
/// The bits of the `general_profile_compatibility_flag` loop.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const COMPATIBILITY_BITS: u32 = 32;
/// The bits between the compatibility flags and `general_level_idc`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CONSTRAINT_BITS: u32 = 48;
/// The bits of the profile of a sub-layer, as many as the general one's before `general_level_idc`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SUB_LAYER_PROFILE_BITS: u64 = 88;
/// The bits of `sub_layer_level_idc`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SUB_LAYER_LEVEL_BITS: u64 = 8;
/// The places of the loop over the sub-layers' presence flags and of `reserved_zero_2bits` after it, two bits each.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SUB_LAYER_PLACES: u32 = 8;
/// The bits of each of those places.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SUB_LAYER_PLACE_BITS: u32 = 2;
/// The codes that each sub-layer's picture buffering takes (sections 7.3.2.1 and 7.3.2.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const ORDERING_CODES: u64 = 3;
/// `chroma_format_idc` 3, 4:4:4, which reads `separate_colour_plane_flag` (section 7.3.2.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_FOUR_FOUR: u32 = 3;
/// The fewest bits of `scaling_list_data( )`: 20 lists, each of `scaling_list_pred_mode_flag` 0 and a code of one bit
/// (section 7.3.4).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_SCALING_BITS: u64 = 40;
/// The bits of `pcm_sample_bit_depth_luma_minus1` and `pcm_sample_bit_depth_chroma_minus1`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLE_DEPTH_BITS: u32 = 4;
/// The fewest bits of the first `st_ref_pic_set( )`, two counts of 0 (section 7.3.7).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_FIRST_SET_BITS: u64 = 2;
/// The fewest bits of each later `st_ref_pic_set( )`: `inter_ref_pic_set_prediction_flag` 0 and two counts of 0.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_LATER_SET_BITS: u64 = 3;
/// The bits of `lt_ref_pic_poc_lsb_sps` where `log2_max_pic_order_cnt_lsb_minus4` is 0.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_ORDER_COUNT_BITS: u64 = 4;
/// The bits of the flag after each `lt_ref_pic_poc_lsb_sps`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LONG_TERM_FLAG_BITS: u64 = 1;
/// The bits of `sps_range_extension( )` (section 7.3.2.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RANGE_EXTENSION_BITS: u64 = 9;
/// The bits of `sps_multilayer_extension( )` (section F.7.3.2.2.4).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MULTILAYER_EXTENSION_BITS: u64 = 1;
/// The fewest bits of `sps_3d_extension( )`, one for each of its 16 fields, the flags and the two sizes of the coding
/// sub-blocks (section I.7.3.2.2.5).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_SPATIAL_EXTENSION_BITS: u64 = 16;
/// The fewest bits of `sps_scc_extension( )`: `sps_curr_pic_ref_enabled_flag`, a `palette_mode_enabled_flag` of 0, the
/// two bits of `motion_vector_resolution_control_idc` and `intra_boundary_filtering_disabled_flag` (section
/// 7.3.2.2.3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_SCREEN_EXTENSION_BITS: u64 = 5;
/// The bits of `sps_extension_4bits`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENSION_RESERVED_BITS: u32 = 4;
/// The fewest bits of the fields of `pic_parameter_set_rbsp( )` after its two identifiers, one bit for each of 26
/// fields but the three of `num_extra_slice_header_bits` (section 7.3.2.3.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_PICTURE_REST_BITS: u64 = 28;
/// The bits of `tick_divisor_minus2` (section E.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TICK_DIVISOR_BITS: u32 = 8;
/// The bits of each delay length of `hrd_parameters( )`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DELAY_LENGTH_BITS: u32 = 5;
/// The bits of `bit_rate_scale`, `cpb_size_scale` and `cpb_size_du_scale`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SCALE_BITS: u32 = 4;
/// The bits of `nal_hrd_parameters_present_flag` and `vcl_hrd_parameters_present_flag`, the fields common to the
/// sub-layers of an `hrd_parameters( )` where both are 0 (section E.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_COMMON_BITS: u64 = 2;
/// The fewest bits of a sub-layer of an `hrd_parameters( )` without buffers: a `fixed_pic_rate_general_flag` of 1, then
/// `elemental_duration_in_tc_minus1` and `cpb_cnt_minus1`, or one of 0, then a `fixed_pic_rate_within_cvs_flag` of 0
/// and a `low_delay_hrd_flag` of 1.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_SUB_LAYER_BITS: u64 = 3;
/// The fewest bits of a coded picture buffer's fields, `bit_rate_value_minus1`, `cpb_size_value_minus1` and `cbr_flag`
/// (section E.2.3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_BUFFER_BITS: u64 = 3;
/// The fewest bits of the two fields more that a buffer takes where decoding units have their own.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_DECODING_UNIT_BITS: u64 = 2;
/// The `configurationVersion` that the committed description gives.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RECORD_VERSION: u8 = 1;
/// The bits of `parallelismType`, `chromaFormat`, `constantFrameRate` and `lengthSizeMinusOne`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PAIR_BITS: u32 = 2;
/// The bits of `bitDepthLumaMinus8`, `bitDepthChromaMinus8` and `numTemporalLayers`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TRIPLE_BITS: u32 = 3;
/// The bits of `min_spatial_segmentation_idc` in the record.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SEGMENTATION_BITS: u32 = 12;
/// A run of four reserved bits.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_RESERVED_BITS: u32 = 4;
/// A run of five reserved bits.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FIVE_RESERVED_BITS: u32 = 5;
/// A run of six reserved bits.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SIX_RESERVED_BITS: u32 = 6;
/// The largest `log2_max_pic_order_cnt_lsb_minus4`, whose width the long-term reference pictures take (section
/// 7.4.3.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_ORDER_COUNT_BITS_MINUS_FOUR: u32 = 12;
/// The largest `num_short_term_ref_pic_sets` (section 7.4.3.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_SHORT_TERM_SETS: u32 = 64;
/// The largest `num_long_term_ref_pics_sps` (section 7.4.3.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_LONG_TERM_PICTURES: u32 = 32;
/// The largest `cpb_cnt_minus1` (section E.3.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_BUFFER_COUNT_MINUS_ONE: u32 = 31;
/// The video parameter sets that the details keep, as many as `vps_video_parameter_set_id` tells apart (the
/// maintainer's choice at plan Phase 4, task 9).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_VIDEO_SETS: usize = 16;
/// The sequence parameter sets that the details keep, as many as `sps_seq_parameter_set_id` tells apart (section
/// 7.4.3.2.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_SEQUENCE_SETS: usize = 16;
/// The picture parameter sets that the details keep, as many as `pps_pic_parameter_set_id` tells apart (section
/// 7.4.3.3.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_PICTURE_SETS: usize = 64;
/// `nal_unit_type` 32, a video parameter set (Table 7-1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const VIDEO_PARAMETER_SET: u8 = 32;
/// `nal_unit_type` 33, a sequence parameter set.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SEQUENCE_PARAMETER_SET: u8 = 33;
/// `nal_unit_type` 34, a picture parameter set.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PICTURE_PARAMETER_SET: u8 = 34;
/// `nal_unit_type` 39, supplemental enhancement information ahead of a picture.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION: u8 = 39;
