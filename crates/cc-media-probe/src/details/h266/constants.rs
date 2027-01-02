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

//! The widths of the H.266 fields that the details keep, the fewest bits of the runs that they pass over, and the
//! messages of the form (ITU-T H.266, sections 7.3.2.3 to 7.3.2.5, 7.3.3 and 7.3.5; ITU-T H.274, section 7.2).

/// The message of a video parameter set with a field that its syntax element does not hold.
#[cfg(feature = "serde")]
pub(crate) const VIDEO_MESSAGE: &str = "a field of an H.266 video parameter set does not fit its syntax element";
/// The message of a sequence parameter set with a field that its syntax element does not hold.
#[cfg(feature = "serde")]
pub(crate) const SEQUENCE_MESSAGE: &str = "a field of an H.266 sequence parameter set does not fit its syntax element";
/// The message of a picture parameter set with a field that its syntax element does not hold.
#[cfg(feature = "serde")]
pub(crate) const PICTURE_MESSAGE: &str = "a field of an H.266 picture parameter set does not fit its syntax element";
/// The message of an activation whose identifier no Exp-Golomb code gives.
#[cfg(feature = "serde")]
pub(crate) const ACTIVATION_MESSAGE: &str = "the identifier of an H.266 activation does not fit its syntax element";

/// The bits of `vps_video_parameter_set_id`, `sps_video_parameter_set_id`, `sps_seq_parameter_set_id` and
/// `pps_seq_parameter_set_id`.
pub(crate) const SET_IDENTIFIER_BITS: u32 = 4;
/// The bits of `pps_pic_parameter_set_id`.
pub(crate) const PICTURE_IDENTIFIER_BITS: u32 = 6;
/// The bits of `vps_max_layers_minus1`.
pub(crate) const LAYER_COUNT_BITS: u32 = 6;
/// The bits of `sps_chroma_format_idc` and of `sps_log2_ctu_size_minus5`.
pub(crate) const PAIR_BITS: u32 = 2;
/// The bits of `general_profile_idc` (section 7.3.3.1).
pub(crate) const PROFILE_BITS: u32 = 7;
/// The bits of `sps_extension_7bits`.
pub(crate) const EXTENSION_RESERVED_BITS: u32 = 7;
/// The bits of a `general_sub_profile_idc[ i ]`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUB_PROFILE_BITS: u32 = 32;
/// `sps_chroma_format_idc` 0, monochrome.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MONOCHROME: u8 = 0;
/// `sps_chroma_format_idc` 1, 4:2:0.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_TWO_ZERO: u8 = 1;
/// `sps_chroma_format_idc` 3, 4:4:4.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_FOUR_FOUR: u8 = 3;

/// The bits before `gci_present_flag` within its byte: 16 of the set's first fields and 18 of its profile, tier and
/// level, so that the alignment after the flag alone takes the other five.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CONSTRAINT_ALIGNMENT_BITS: u64 = 5;
/// The bits of `general_constraints_info( )` from `gci_intra_only_constraint_flag` to `gci_num_additional_bits`
/// (section 7.3.3.2), with those of the alignment after them where no bit is added: 79 and 6.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_CONSTRAINT_BITS: u64 = 85;
/// The fewest bits of the subpictures after `sps_num_subpics_minus1`: the length of their identifiers and the flag of
/// their mapping.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_SUBPICTURE_BITS: u64 = 2;
/// The two flags before them where a picture has more than one.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SEVERAL_SUBPICTURES_BITS: u64 = 2;
/// The fewest bits from `sps_entropy_coding_sync_enabled_flag` to `sps_virtual_boundaries_enabled_flag` of a
/// monochrome set of coding tree units of 32 samples, without a video parameter set and without its own buffers.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_TOOL_BITS: u64 = 53;
/// The bits that a set with chroma adds to them: `sps_qtbtt_dual_tree_intra_flag`, the smallest table of the chroma
/// quantization with its two flags, and `sps_cclm_enabled_flag`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_CHROMA_TOOL_BITS: u64 = 8;
/// The two flags of the places of the 4:2:0 chroma samples.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const COLLOCATED_BITS: u64 = 2;
/// The three codes of the picture buffer of one sublayer (section 7.3.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_BUFFER_CODES_BITS: u64 = 3;
/// The fewest bits after the two flags of `general_timing_hrd_parameters( )`, where either is 1: two flags, two scales
/// of four bits and the count of the buffers (section 7.3.5.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_COMMON_BITS: u64 = 11;
/// The fewest bits of one buffer of a sublayer: two codes and a flag (section 7.3.5.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_BUFFER_BITS: u64 = 3;
/// The bits of `sps_range_extension( )` without `sps_ts_residual_coding_rice_present_in_sh_flag` (section 7.3.2.22).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_RANGE_EXTENSION_BITS: u64 = 4;
/// The fewest bits of a picture parameter set after its picture's size, through `pps_extension_flag` (section
/// 7.3.2.5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_PICTURE_REST_BITS: u64 = 19;
/// The bits of a `vps_layer_id[ i ]` (section 7.3.2.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LAYER_IDENTIFIER_BITS: u64 = 6;
/// The fewest bits of a video parameter set after the identifiers of its layers: one `profile_tier_level( )` of 32
/// bits and `vps_extension_flag`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_VIDEO_REST_BITS: u64 = 33;
/// The largest `sps_vui_payload_size_minus1` (section 7.4.3.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_USABILITY_BYTES_MINUS_ONE: u32 = 1_023;
/// The fewest bits of `vui_parameters( )`: the four flags of the source and those that announce the four parts after
/// them (ITU-T H.274, section 7.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_USABILITY_BITS: u64 = 8;
/// The bits behind `vui_aspect_ratio_info_present_flag`: `vui_aspect_ratio_constant_flag` and `vui_aspect_ratio_idc`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const ASPECT_RATIO_BITS: u64 = 9;
/// The bits of `vui_sar_width` and `vui_sar_height`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLE_ASPECT_RATIO_PAIR_BITS: u64 = 32;
/// The bits behind `vui_colour_description_present_flag`: three code points and `vui_full_range_flag`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const COLOR_DESCRIPTION_BITS: u64 = 25;
/// The fewest bits of the two codes behind `vui_chroma_loc_info_present_flag` of a source that is not progressive alone.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FIELD_LOCATION_BITS: u64 = 2;

/// The most video parameter sets that the details keep, as many as their identifiers.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_VIDEO_SETS: usize = 16;
/// The most sequence parameter sets that the details keep, as many as their identifiers.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_SEQUENCE_SETS: usize = 16;
/// The most picture parameter sets that the details keep, as many as their identifiers.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_PICTURE_SETS: usize = 64;
