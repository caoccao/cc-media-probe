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

//! The widths and values of an AV1 sequence header OBU and of the AV1 codec configuration record that their details'
//! rules and their readers check, each with the section of the AV1 Bitstream & Decoding Process Specification, version
//! 1.0.0 with Errata 1, or of the AV1 Codec ISO Media File Format Binding v1.3.0 (`aom-av1-isobmff`), that defines it.

/// The bits of `obu_forbidden_bit` and `obu_type`, which come before the kept fields of the OBU header (section
/// 5.3.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const OBU_LEADING_BITS: u32 = 5;
/// The bits of `temporal_id` (section 5.3.3).
pub(crate) const TEMPORAL_IDENTIFIER_BITS: u32 = 3;
/// The bits of `spatial_id` (section 5.3.3).
pub(crate) const SPATIAL_IDENTIFIER_BITS: u32 = 2;
/// The bits that the rules give `obu_size`, whose `leb128()` takes whole bytes, so that any of them leaves the next
/// field at a byte (section 4.10.5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const OBU_SIZE_BITS: u32 = 8;
/// The bits of `seq_profile` (section 5.5.1).
pub(crate) const PROFILE_BITS: u32 = 3;
/// The last `seq_profile` that section 6.4.1 defines; 3 to 7 are reserved.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LAST_PROFILE: u8 = 2;
/// The `seq_profile` of the High profile, 4:4:4 alone, whose `color_config()` reads no `mono_chrome` (section 5.5.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const HIGH_PROFILE: u8 = 1;
/// The `seq_profile` of the Professional profile, whose `color_config()` reads `twelve_bit` (section 5.5.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PROFESSIONAL_PROFILE: u8 = 2;
/// The bits of `seq_level_idx` (section 5.5.1).
pub(crate) const LEVEL_INDEX_BITS: u32 = 5;
/// The last `seq_level_idx` after which the sequence header reads no `seq_tier` (section 5.5.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LAST_UNTIERED_LEVEL: u8 = 7;
/// The bits of `operating_points_cnt_minus_1` (section 5.5.1).
pub(crate) const OPERATING_POINT_COUNT_BITS: u32 = 5;
/// The most operating points that a sequence header states: `operating_points_cnt_minus_1` of five bits, plus one,
/// which the reader keeps.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_OPERATING_POINTS: usize = 32;
/// The bits of `operating_point_idc` (section 5.5.1).
pub(crate) const OPERATING_POINT_INDICATOR_BITS: u32 = 12;
/// The bits of `initial_display_delay_minus_1` (section 5.5.1).
pub(crate) const DISPLAY_DELAY_BITS: u32 = 4;
/// The bits of `num_units_in_display_tick`, `time_scale` and `num_units_in_decoding_tick` (sections 5.5.3 and 5.5.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TICK_BITS: u32 = 32;
/// The bits of `buffer_delay_length_minus_1`, `buffer_removal_time_length_minus_1` and
/// `frame_presentation_time_length_minus_1` (section 5.5.4).
pub(crate) const DELAY_LENGTH_BITS: u32 = 5;
/// The bits of `frame_width_bits_minus_1` and `frame_height_bits_minus_1` (section 5.5.1).
pub(crate) const FRAME_SIZE_LENGTH_BITS: u32 = 4;
/// The bits of `delta_frame_id_length_minus_2` (section 5.5.1).
pub(crate) const DELTA_FRAME_IDENTIFIER_BITS: u32 = 4;
/// The bits of `additional_frame_id_length_minus_1` (section 5.5.1).
pub(crate) const ADDITIONAL_FRAME_IDENTIFIER_BITS: u32 = 3;
/// The bits of `order_hint_bits_minus_1` (section 5.5.1).
pub(crate) const ORDER_HINT_LENGTH_BITS: u32 = 3;
/// The bits of `color_primaries`, `transfer_characteristics` and `matrix_coefficients` (section 5.5.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CODE_POINT_BITS: u32 = 8;
/// The bits of `chroma_sample_position` (section 5.5.2).
pub(crate) const SAMPLE_POSITION_BITS: u32 = 2;
/// `CP_BT_709`, `TC_SRGB` and `MC_IDENTITY`, the code points of sRGB, for which `color_config()` reads no
/// `color_range` and sets 4:4:4 at the full swing (sections 5.5.2 and 6.4.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SRGB_CODE_POINTS: [u8; 3] = [1, 13, 0];
/// The leading zeros of `uvlc()` from which it reads no value bits and gives `(1 << 32) - 1` (section 4.10.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_LEADING_ZEROS: u32 = 32;
/// The bits of the configuration record's `version` (`aom-av1-isobmff` 2.3.3).
pub(crate) const RECORD_VERSION_BITS: u32 = 7;
/// The configuration record's `version` that the binding defines (2.3.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RECORD_VERSION: u8 = 1;
/// The bits of the record's `reserved` field after `chroma_sample_position` (2.3.3).
pub(crate) const RECORD_RESERVED_BITS: u32 = 3;
/// The bits of `initial_presentation_delay_minus_one`, or of the reserved field in its place (2.3.3).
pub(crate) const PRESENTATION_DELAY_BITS: u32 = 4;
/// The field of the exact value of a frame rate beyond the exact range (R24; `json-output.md` section 8).
pub(crate) const FRAME_RATE_FIELD: &str = "frame_rate";
/// The inputs of that exact value, the details' fields of the timing information, in the order of the syntax.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FRAME_RATE_INPUTS: &[&str] = &[
  "number_of_units_in_display_tick",
  "time_scale",
  "number_of_ticks_per_picture_minus_one",
];
/// The message of an operating point or a configuration record with a field wider than its syntax element
/// (`json-output.md` section 8.9).
#[cfg(feature = "serde")]
pub(crate) const RECORD_MESSAGE: &str =
  "a field of an AV1 operating point or configuration record exceeds the bits of its syntax element";
