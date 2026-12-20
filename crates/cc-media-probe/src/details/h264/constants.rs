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

//! The names, widths and values of the H.264 details (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2;
//! the committed description of ISO/IEC 14496-15, section 2), which the details, their rules and the parser share.

/// The serialized name of `H264ParameterSetOrigin::ConfigurationRecord`.
pub(crate) const CONFIGURATION_RECORD_NAME: &str = "configuration_record";
/// The serialized name of `H264ParameterSetOrigin::Sample`.
pub(crate) const SAMPLE_NAME: &str = "sample";
/// The serialized name of `H264ParameterSetOrigin::ParameterSetTrack`.
pub(crate) const PARAMETER_SET_TRACK_NAME: &str = "parameter_set_track";
/// The sets of each kind that the walk of a stream's own data keeps (the maintainer's choice at plan Phase 4, task 8).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_KEPT_SETS: usize = 32;
/// The sequence parameter set identifiers, 0 to 31 (ITU-T H.264, section 7.4.2.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SEQUENCE_IDENTIFIERS: u32 = 32;
/// The most coded picture buffers that an HRD describes: `cpb_cnt_minus1` + 1, at most 32 (ITU-T H.264, section E.2.2).
pub(crate) const MOST_BUFFERS: usize = 32;

/// The message of a decimal string that is not a canonical number within its width (`json-output.md` section 5.4).
#[cfg(feature = "serde")]
pub(crate) const DECIMAL_MESSAGE: &str =
  "an H.264 identifier or count is not a canonical decimal string within its width";
/// The message of a list of an HRD's coded picture buffers that holds more than 32 values.
#[cfg(feature = "serde")]
pub(crate) const ENTRIES_MESSAGE: &str = "an H.264 HRD lists more than 32 coded picture buffers";
/// The message of a sequence parameter set whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const SEQUENCE_MESSAGE: &str = "the fields of an H.264 sequence parameter set do not follow its syntax";
/// The message of a picture parameter set whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const PICTURE_MESSAGE: &str = "the fields of an H.264 picture parameter set do not follow its syntax";
/// The message of an activation that names no set, or whose identifiers no Exp-Golomb code gives.
#[cfg(feature = "serde")]
pub(crate) const ACTIVATION_MESSAGE: &str =
  "an H.264 activation names no set, or its identifiers do not follow their syntax";
/// The message of a configuration record whose fields no reader gives together.
#[cfg(feature = "serde")]
pub(crate) const CONFIGURATION_MESSAGE: &str = "the fields of an H.264 configuration record do not follow its syntax";

/// The bits of `nal_ref_idc` (section 7.3.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const REFERENCE_INDICATION_BITS: u32 = 2;
/// The bits of `profile_idc`, `level_idc`, `aspect_ratio_idc` and each color code point (sections 7.3.2.1.1 and E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BYTE_BITS: u32 = 8;
/// The bits of the six constraint set flags and `reserved_zero_2bits` together (section 7.3.2.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CONSTRAINT_BITS: u32 = 8;
/// The bits of `reserved_zero_2bits`, the low bits of the constraint byte, which the constraint set flags leave clear.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RESERVED_ZERO_BITS: u32 = 2;
/// The bits of `sar_width`, `sar_height` (section E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLE_ASPECT_RATIO_BITS: u32 = 16;
/// The bits of `video_format` (section E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const VIDEO_FORMAT_BITS: u32 = 3;
/// The bits of `num_units_in_tick` and `time_scale` (section E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TICK_BITS: u32 = 32;
/// The bits of `bit_rate_scale` and `cpb_size_scale` (section E.1.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SCALE_BITS: u32 = 4;
/// The bits of each delay length of `hrd_parameters()` and of `time_offset_length` (section E.1.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DELAY_LENGTH_BITS: u32 = 5;
/// The bits of `weighted_bipred_idc` (section 7.3.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BIPREDICTION_BITS: u32 = 2;
/// The largest `cpb_cnt_minus1`, 31 (section E.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_BUFFER_COUNT_MINUS_ONE: u32 = 31;
/// The fewest bits of an Exp-Golomb code, `1` for codeNum 0 (section 9.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_CODE_BITS: u64 = 1;
/// The fewest bits of a present scaling list: `delta_scale` of −8, which ends it at once, a code of 9 bits, rather
/// than 16 or 64 values of 0 (section 7.3.2.1.1.1, Table 9-3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_SCALING_LIST_BITS: u64 = 9;
/// The profiles whose `seq_parameter_set_data()` reads `chroma_format_idc` and the fields after it (section 7.3.2.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CHROMA_PROFILES: [u8; 13] = [100, 110, 122, 244, 44, 83, 86, 118, 128, 138, 139, 134, 135];
/// `chroma_format_idc` 3, 4:4:4, which reads `separate_colour_plane_flag` and twelve sequence scaling lists.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_FOUR_FOUR: u32 = 3;
/// The sequence scaling lists of a set other than 4:4:4 (section 7.3.2.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SEQUENCE_LISTS: u32 = 8;
/// The sequence scaling lists of a 4:4:4 set.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SEQUENCE_LISTS_FOUR_FOUR_FOUR: u32 = 12;
/// The picture scaling lists of 4 by 4 blocks, before those of 8 by 8 blocks that `transform_8x8_mode_flag` adds
/// (section 7.3.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PICTURE_LISTS: u32 = 6;
/// The 8 by 8 picture scaling lists of a set other than 4:4:4.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EIGHT_BY_EIGHT_LISTS: u32 = 2;
/// The 8 by 8 picture scaling lists of a 4:4:4 set.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR: u32 = 6;
/// `pic_order_cnt_type` 0, which reads `log2_max_pic_order_cnt_lsb_minus4`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const ORDER_COUNT_LEAST_SIGNIFICANT_BITS: u32 = 0;
/// `pic_order_cnt_type` 1, which reads the offsets of the picture order count cycle.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const ORDER_COUNT_CYCLE: u32 = 1;
/// `aspect_ratio_idc` 255, `Extended_SAR`, which reads `sar_width` and `sar_height` (Table E-1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENDED_SAMPLE_ASPECT_RATIO: u8 = 255;
/// `slice_group_map_type` 0, which reads `run_length_minus1` of each slice group (section 7.3.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RUN_LENGTH_MAP: u32 = 0;
/// `slice_group_map_type` 2, which reads `top_left` and `bottom_right` of each slice group but the last.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RECTANGLE_MAP: u32 = 2;
/// The corners that `slice_group_map_type` 2 reads of each slice group but the last, `top_left` and `bottom_right`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RECTANGLE_CORNERS: u64 = 2;
/// The `slice_group_map_type` values 3 to 5, which read `slice_group_change_direction_flag` and the change rate.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CHANGING_MAPS: std::ops::RangeInclusive<u32> = 3..=5;
/// `slice_group_map_type` 6, which reads `pic_size_in_map_units_minus1` and each map unit's `slice_group_id`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXPLICIT_MAP: u32 = 6;

/// `configurationVersion` 1, the record's one version (`iso-iec-14496-15.md` section 2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RECORD_VERSION: u8 = 1;
/// The profiles whose record the public notes give the High-profile extension (`iso-iec-14496-15.md` section 2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENSION_PROFILES: [u8; 4] = [100, 110, 122, 144];
/// The bits of the reserved run before `lengthSizeMinusOne` and before `chroma_format`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SIX_RESERVED_BITS: u32 = 6;
/// The bits of the reserved run before `numOfSequenceParameterSets`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const THREE_RESERVED_BITS: u32 = 3;
/// The bits of the reserved runs before each bit depth of the extension.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FIVE_RESERVED_BITS: u32 = 5;
/// The bits of `lengthSizeMinusOne` and of the extension's `chroma_format`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PAIR_BITS: u32 = 2;
/// The bits of `numOfSequenceParameterSets`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SET_COUNT_BITS: u32 = 5;
/// The bits of each bit depth of the extension.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RECORD_DEPTH_BITS: u32 = 3;
