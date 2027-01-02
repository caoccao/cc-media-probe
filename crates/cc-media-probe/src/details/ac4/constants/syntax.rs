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

//! The widths and codes of the AC-4 decoder specific information that the header parser and the details' reading
//! share: ETSI TS 103 190-2 V1.3.1, annex E sections E.6 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4
//! to E.4b.

/// The bits of `ac4_dsi_version` (TS 103 190-2 section E.6).
pub(crate) const DSI_VERSION_BITS: u32 = 3;
/// The latest `ac4_dsi_version` that this version reads, that of `ac4_dsi_v1()`: a later one makes a decoder skip the
/// rest of the box (TS 103 190-2 table E.6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LATEST_DSI_VERSION: u8 = 1;
/// The bits of `bitstream_version` (TS 103 190-2 section E.6).
pub(crate) const BITSTREAM_VERSION_BITS: u32 = 7;
/// The latest `bitstream_version` with a program identifier absent from `ac4_dsi_v1()`, which reads one above it
/// (TS 103 190-2 section E.6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PROGRAM_IDENTIFIER_AFTER: u8 = 1;
/// The bits of `frame_rate_index` (TS 103 190-2 section E.6).
pub(crate) const FRAME_RATE_INDEX_BITS: u32 = 4;
/// The bits of `n_presentations` (TS 103 190-2 section E.6).
pub(crate) const PRESENTATION_COUNT_BITS: u32 = 9;
/// The bits of `short_program_id` (TS 103 190-2 section E.6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SHORT_PROGRAM_IDENTIFIER_BITS: u32 = 16;
/// The bits of `bit_rate_mode` (TS 103 190-2 section E.7, table E.8).
pub(crate) const BIT_RATE_MODE_BITS: u32 = 2;
/// The bits of `bit_rate` and of `bit_rate_precision` (TS 103 190-2 section E.7).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BIT_RATE_BITS: u32 = 32;
/// The bits of `presentation_version` in TS 103 190-1's `ac4_presentation_v0_dsi()` of `ac4_dsi_version` 0 (TS 103
/// 190-1 section E.4a.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PART_ONE_PRESENTATION_VERSION_BITS: u32 = 5;
/// The bits of `presentation_config` and `presentation_config_v1` (TS 103 190-1 section E.4a.1; TS 103 190-2 section
/// E.10.1).
pub(crate) const CONFIGURATION_BITS: u32 = 5;
/// The `presentation_config` of a presentation of EMDF substreams alone, which reads none of the fields of its audio
/// (TS 103 190-1 section E.4a.1; TS 103 190-2 section E.10.1, table 53).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EMDF_CONFIGURATION: u8 = 6;
/// The `presentation_config` of a presentation of one substream, or of one substream group (TS 103 190-1 table E.5a;
/// TS 103 190-2 table E.11).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SINGLE_CONFIGURATION: u8 = 0x1f;
/// The `presentation_config` of a number of substream groups that `n_substream_groups_minus2` states (TS 103 190-2
/// section E.10.1), and of one main substream in a presentation of version 0 (TS 103 190-1 table 85).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const VARIABLE_CONFIGURATION: u8 = 5;
/// The last `presentation_config` of two substreams, or substream groups (TS 103 190-1 table 85; TS 103 190-2 table
/// 53).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LAST_PAIRED_CONFIGURATION: u8 = 2;
/// The last `presentation_config` of three substreams, or substream groups (TS 103 190-1 table 85; TS 103 190-2 table
/// 53).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LAST_TRIPLED_CONFIGURATION: u8 = 4;
/// The substreams, or substream groups, of a paired configuration, and of a tripled one.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PAIRED: u8 = 2;
/// The substreams, or substream groups, of a tripled configuration.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TRIPLED: u8 = 3;
/// The bits of `md_compat` (TS 103 190-1 section E.4a.1; TS 103 190-2 section E.10.1).
pub(crate) const DECODER_COMPATIBILITY_BITS: u32 = 3;
/// The bits of `presentation_id` (TS 103 190-1 section E.4a.1; TS 103 190-2 section E.10.1).
pub(crate) const PRESENTATION_IDENTIFIER_BITS: u32 = 5;
/// The bits of `dsi_frame_rate_multiply_info` and of `dsi_frame_rate_fraction_info` (TS 103 190-2 section E.10.1).
pub(crate) const FRAME_RATE_INFORMATION_BITS: u32 = 2;
/// The bits of `dsi_presentation_ch_mode`, and of `channel_mode` in `ac4_substream_dsi()` (TS 103 190-2 section
/// E.10.1; TS 103 190-1 section E.4b.1).
pub(crate) const CHANNEL_MODE_BITS: u32 = 5;
/// The first and last `dsi_presentation_ch_mode` after which `pres_b_4_back_channels_present` and
/// `pres_top_channel_pairs` follow (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const IMMERSIVE_CHANNEL_MODES: std::ops::RangeInclusive<u8> = 11..=14;
/// The bits of `pres_top_channel_pairs` (TS 103 190-2 section E.10.1).
pub(crate) const TOP_CHANNEL_PAIRS_BITS: u32 = 2;
/// The bits of a mask of channel groups, the first sent being group 17 (TS 103 190-2 sections E.10.2 and E.11.2,
/// table A.27).
pub(crate) const CHANNEL_GROUPS_BITS: u32 = 18;
/// The bits of `dsi_presentation_channel_mode_core` (TS 103 190-2 section E.10.1, table E.14).
pub(crate) const CORE_CHANNEL_MODE_BITS: u32 = 2;
/// The bits of `n_substream_groups_minus2` (TS 103 190-2 section E.10.1).
pub(crate) const SUBSTREAM_GROUPS_BITS: u32 = 3;
/// The bits of `n_targets` (TS 103 190-2 section E.12.1).
pub(crate) const TARGET_COUNT_BITS: u32 = 5;
/// The bits of `target_md_compat` (TS 103 190-2 section E.12.1).
pub(crate) const TARGET_COMPATIBILITY_BITS: u32 = 3;
/// The bits of `extended_presentation_id` (TS 103 190-2 section E.10.1).
pub(crate) const EXTENDED_IDENTIFIER_BITS: u32 = 9;
/// The bits of `dsi_sf_multiplier` (TS 103 190-2 section E.11.1; TS 103 190-1 section E.4b.1).
pub(crate) const MULTIPLIER_BITS: u32 = 2;
/// The bits of `content_classifier` (TS 103 190-2 section E.11.1; TS 103 190-1 section E.4b.1).
pub(crate) const CONTENT_CLASSIFIER_BITS: u32 = 3;
/// The largest `n_language_tag_bytes` (TS 103 190-2 section E.11.1).
pub(crate) const LARGEST_LANGUAGE_TAG: usize = 63;
/// The largest `name_len` (TS 103 190-2 section E.12.1).
pub(crate) const LARGEST_NAME: usize = 65_535;
/// The message of a presentation, substream group, substream or target record with a field wider than its syntax
/// element, or a text kept both as text and as bytes (`json-output.md` section 8.7).
#[cfg(feature = "serde")]
pub(crate) const RECORD_MESSAGE: &str =
  "a field of an AC-4 record exceeds its syntax element, or a text is kept both as text and as bytes";
/// The largest `pres_bytes` with `add_pres_bytes` (TS 103 190-2 section E.6).
pub(crate) const LARGEST_PRESENTATION_BYTES: u32 = 65_790;
/// The fewest bytes of the fields of a presentation of version 0 or 1 in `ac4_dsi_v1()`, those of EMDF substreams
/// alone up to their byte alignment: `presentation_config` and `n_add_emdf_substreams`, 12 bits, in
/// `ac4_presentation_v0_dsi()`, and with `b_presentation_bitrate_info` and `b_alternative`, 14 bits, in
/// `ac4_presentation_v1_dsi()` (TS 103 190-1 section E.4a.1; TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LEAST_PRESENTATION_BYTES: u32 = 2;
/// The bits of the indicators that end `ac4_presentation_v1_dsi()` where its bytes hold them: `de_indicator`,
/// `immersive_audio_indicator`, `reserved`, `b_extended_presentation_id`, and the `reserved` bit or the first of
/// `extended_presentation_id` (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const INDICATOR_BITS: u32 = 8;
/// The bits of `program_uuid` (TS 103 190-2 section E.6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PROGRAM_UNIQUE_IDENTIFIER_BITS: u32 = 128;
/// The bits of `n_skip_bytes` (TS 103 190-1 section E.4a.1; TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SKIP_BYTES_BITS: u32 = 7;
/// The bits of `n_add_emdf_substreams` (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const ADDITIONAL_EMDF_SUBSTREAMS_BITS: u32 = 7;
/// The bits of `n_language_tag_bytes` (TS 103 190-2 section E.11.1; TS 103 190-1 section E.4b.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LANGUAGE_TAG_LENGTH_BITS: u32 = 6;
/// The bits of the header of `ac4_dsi_v1()` after `n_presentations` that every version reads: `ac4_bitrate_dsi()`
/// (TS 103 190-2 sections E.6 and E.7).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BIT_RATE_INFORMATION_BITS: u32 = 66;
/// The bits that every presentation of version 1 reads whatever its configuration: `presentation_config_v1`,
/// `b_presentation_bitrate_info` and `b_alternative` (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const VERSION_ONE_COMMON_BITS: u32 = 7;
/// The bits that every presentation of version 1 with audio reads: from `md_compat` through
/// `b_presentation_filter`, without `presentation_id` and the channel fields, and `b_pre_virtualized` with
/// `b_add_emdf_substreams` (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const VERSION_ONE_AUDIO_BITS: u32 = 28;
/// The bits that every presentation of version 0 with audio reads: `md_compat`, `b_presentation_id`,
/// `dsi_frame_rate_multiply_info`, `presentation_emdf_version`, `presentation_key_id`, `b_pre_virtualized` and
/// `b_add_emdf_substreams` (TS 103 190-1 section E.4a.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const VERSION_ZERO_AUDIO_BITS: u32 = 23;
/// The bits that a presentation of version 0 in `ac4_dsi_v1()` reads before its substreams: `reserved_zero` and the
/// channel groups (TS 103 190-1 section E.4a.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const VERSION_ZERO_GROUPS_BITS: u32 = 24;
/// The bits that a set `b_presentation_channel_coded` makes due: `dsi_presentation_ch_mode`, `reserved_zero` and the
/// channel groups (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CHANNEL_CODED_BITS: u32 = 29;
/// The bits that a channel mode of 11 to 14 makes due: `pres_b_4_back_channels_present` and `pres_top_channel_pairs`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TOP_CHANNEL_BITS: u32 = 3;
/// The bits that a set `b_presentation_filter` makes due: `b_enable_presentation` and `n_filter_bytes`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FILTER_BITS: u32 = 9;
/// The fewest bits of a substream group: its three flags, `n_substreams` and `b_content_type` (TS 103 190-2 section
/// E.11.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const GROUP_BITS: u32 = 12;
/// The fewest bits of a substream of a channel-coded group: `dsi_sf_multiplier`, `b_substream_bitrate_indicator`,
/// `reserved_zero` and the channel groups (TS 103 190-2 section E.11.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CODED_SUBSTREAM_BITS: u32 = 27;
/// The fewest bits of a substream of a group of objects: `dsi_sf_multiplier`, `b_substream_bitrate_indicator`,
/// `b_ajoc`, the three object flags and `reserved` (TS 103 190-2 section E.11.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const OBJECT_SUBSTREAM_BITS: u32 = 8;
/// The fewest bits of `ac4_substream_dsi()`: `channel_mode`, `dsi_sf_multiplier`, `b_substream_bitrate_indicator` and
/// `b_content_type` (TS 103 190-1 section E.4b.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PART_ONE_SUBSTREAM_BITS: u32 = 9;
/// The bits that a set `b_ajoc` makes due: `b_static_dmx` and `n_umx_objects_minus1` (TS 103 190-2 section E.11.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const JOINT_OBJECT_BITS: u32 = 7;
/// The bits that a set `b_content_type` makes due: `content_classifier` and `b_language_indicator`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CONTENT_BITS: u32 = 4;
/// The bits that a set `b_alternative` makes due after its byte alignment: `name_len` and `n_targets` (TS 103 190-2
/// section E.12.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const ALTERNATIVE_BITS: u32 = 21;
/// The bits of a target of `alternative_info()`: `target_md_compat` and `target_device_category`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TARGET_BITS: u32 = 11;
/// The first and last `channel_mode` after which `add_ch_base` follows in `ac4_substream_dsi()` (TS 103 190-1 section
/// E.4b.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const COUPLED_CHANNEL_MODES: std::ops::RangeInclusive<u8> = 7..=10;
/// The bits of `n_filter_bytes` (TS 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FILTER_BYTES_BITS: u32 = 8;
/// The bits of `substream_bitrate_indicator` (TS 103 190-2 section E.11.1; TS 103 190-1 section E.4b.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BIT_RATE_INDICATOR_BITS: u32 = 5;
/// The bits of `n_dmx_objects_minus1` (TS 103 190-2 section E.11.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const DOWNMIX_OBJECTS_BITS: u32 = 4;
/// The bits of a substream that `n_add_emdf_substreams` counts: `substream_emdf_version` and `substream_key_id` (TS
/// 103 190-2 section E.10.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EMDF_SUBSTREAM_BITS: u32 = 15;

/// The groups of TS 103 190-2's table A.27 that hold top speakers: 4, 5, 7 and 8, the pairs of the top front, top
/// back and top side, and 9 to 11, the top front, top back and top centers.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TOP_GROUPS: u32 = 0b1111_1011_0000;
