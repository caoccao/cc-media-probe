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

//! The constants of the AC-4 header, each with the section of ETSI TS 103 190-2 V1.3.1 or ETSI TS 103 190-1 V1.4.1
//! that defines it.

use crate::codecs::CodecFinding;
use crate::model::Speaker::{
  self, BackCenter, BackLeft, BackRight, BottomFrontCenter, BottomFrontLeft, BottomFrontRight, FrontCenter, FrontLeft,
  FrontRight, LowFrequency, LowFrequency2, ScreenLeft, ScreenRight, SideLeft, SideRight, TopBackCenter, TopBackLeft,
  TopBackRight, TopCenter, TopFrontCenter, TopFrontLeft, TopFrontRight, TopSideLeft, TopSideRight, WideLeft, WideRight,
};

/// The header's fields in the fixed continuation (plan section 7.4): the details' values of the header, the summary
/// of the presentations and where the call read the record.
pub(super) const CHARGE: usize = 152;
/// The bits of `presentation_version` in `ac4_dsi_v1()` (TS 103 190-2 section E.6).
pub(super) const PRESENTATION_VERSION_BITS: u32 = 8;
/// The latest `presentation_version` whose fields `ac4_dsi_v1()` holds: a later one is skipped whole (TS 103 190-2
/// section E.6).
pub(super) const LATEST_PRESENTATION_VERSION: u8 = 1;
/// The bits of `pres_bytes` (TS 103 190-2 section E.6).
pub(super) const PRESENTATION_BYTES_BITS: u32 = 8;
/// The `pres_bytes` after which `add_pres_bytes` follows (TS 103 190-2 section E.6).
pub(super) const EXTENDED_PRESENTATION_BYTES: u32 = 255;
/// The bits of `add_pres_bytes` (TS 103 190-2 section E.6).
pub(super) const ADDITIONAL_PRESENTATION_BYTES_BITS: u32 = 16;
/// The bits of `presentation_emdf_version` and of `substream_emdf_version` (TS 103 190-2 section E.10.1).
pub(super) const EMDF_VERSION_BITS: u32 = 5;
/// The bits of `presentation_key_id` and of `substream_key_id` (TS 103 190-2 section E.10.1).
pub(super) const KEY_IDENTIFIER_BITS: u32 = 10;
/// The bits of `reserved_zero` before a mask of channel groups (TS 103 190-2 sections E.10.1 and E.11.1; TS 103 190-1
/// section E.4a.1).
pub(super) const RESERVED_ZERO_BITS: u32 = 6;
/// The bits of `name_len` (TS 103 190-2 section E.12.1).
pub(super) const NAME_LENGTH_BITS: u32 = 16;
/// The bits of `target_device_category` (TS 103 190-2 section E.12.1).
pub(super) const DEVICE_CATEGORY_BITS: u32 = 8;
/// The bits of the `reserved` field after `immersive_audio_indicator` (TS 103 190-2 section E.10.1).
pub(super) const INDICATOR_RESERVED_BITS: u32 = 4;
/// The bits of `n_substreams` (TS 103 190-2 section E.11.1).
pub(super) const SUBSTREAM_COUNT_BITS: u32 = 8;
/// The bits of `n_umx_objects_minus1` (TS 103 190-2 section E.11.1).
pub(super) const UPMIX_OBJECTS_BITS: u32 = 6;
/// The base sampling frequency of each `fs_index`, in hertz (TS 103 190-1 table 82).
pub(super) const BASE_RATES: [u32; 2] = [44_100, 48_000];
/// The factor of each `dsi_sf_multiplier` that a base sampling frequency allows: 96 and 192 kHz from 48 kHz alone
/// (TS 103 190-1 table E.5d).
pub(super) const MULTIPLIERS: [(u32, u8, u32); 4] = [(44_100, 0, 1), (48_000, 0, 1), (48_000, 1, 2), (48_000, 2, 4)];
/// The `frame_rate_index` values that each `fs_index` defines: 13 alone at 44.1 kHz, and 0 to 13 at 48 kHz (TS 103
/// 190-1 tables 83 and 84).
pub(super) const FRAME_RATE_INDEXES: [std::ops::RangeInclusive<u8>; 2] = [13..=13, 0..=13];
/// The latest `bitstream_version` that a decoder of TS 103 190-2 decodes (section 6.3.2.1.1).
pub(super) const LATEST_BITSTREAM_VERSION: u8 = 2;
/// The `presentation_config` values that neither TS 103 190-1's table 85 nor TS 103 190-2's table 53 defines; 31
/// stands for a single substream or substream group (tables E.5a and E.11).
pub(super) const RESERVED_CONFIGURATIONS: std::ops::RangeInclusive<u8> = 7..=30;
/// The `md_compat` values that table 86 of TS 103 190-1 reserves for a presentation of version 0, and that table 55
/// of TS 103 190-2 reserves for one of version 1.
pub(super) const RESERVED_COMPATIBILITY: [std::ops::RangeInclusive<u8>; 2] = [5..=6, 4..=6];
/// The latest `dsi_presentation_ch_mode` that table A.28 of TS 103 190-2 defines, 22.2.
pub(super) const LATEST_PRESENTATION_CHANNEL_MODE: u8 = 15;
/// The `n_language_tag_bytes` values that TS 103 190-1 section 4.3.3.8.6 reserves.
pub(super) const RESERVED_LANGUAGE_LENGTHS: [std::ops::RangeInclusive<usize>; 2] = [0..=1, 43..=63];
/// The `bit_rate_mode` of a constant bit rate (TS 103 190-2 table E.8).
pub(super) const CONSTANT_BIT_RATE: u8 = 1;
/// The channel groups of each `ch_mode` of a substream of TS 103 190-1's `ac4_dsi()`, from 0, by the speakers that
/// table 88 names, group n at bit n of TS 103 190-2's table A.27: mono, stereo, 3.0, 5.0, 5.1, 7.0 and 7.1 of 3/4/0,
/// of 5/2/0 and of 3/2/2.
pub(super) const PART_ONE_CHANNEL_GROUPS: [u32; 11] = [
  0b10,
  0b1,
  0b11,
  0b111,
  0b100_0111,
  0b1111,
  0b100_1111,
  0b10_0000_0000_0000_0111,
  0b10_0000_0000_0100_0111,
  0b1_0111,
  0b101_0111,
];
/// The groups of TS 103 190-2's table A.27 that hold top speakers: 4, 5, 7 and 8, the pairs of the top front, top
/// back and top side, and 9 to 11, the top front, top back and top centers.
pub(super) const TOP_GROUPS: u32 = 0b1111_1011_0000;
/// Group 8 of table A.27, reserved, which a decoder reads as group 7 (note 3).
pub(super) const DEPRECATED_TOP_SIDE_GROUP: u32 = 0b1_0000_0000;
/// Group 7 of table A.27, the top side pair.
pub(super) const TOP_SIDE_GROUP: u32 = 0b1000_0000;
/// The speakers of each group of table A.27 of TS 103 190-2, from group 0: `Ls` and `Rs` at the sides and `Lb` and
/// `Rb` at the back, as AC-3's surround pair (the maintainer's choice at plan Phase 4, task 5), `Cb` at the back
/// center, and group 8 read as group 7.
pub(super) const GROUP_SPEAKERS: [&[Speaker]; 18] = [
  &[FrontLeft, FrontRight],
  &[FrontCenter],
  &[SideLeft, SideRight],
  &[BackLeft, BackRight],
  &[TopFrontLeft, TopFrontRight],
  &[TopBackLeft, TopBackRight],
  &[LowFrequency],
  &[TopSideLeft, TopSideRight],
  &[TopSideLeft, TopSideRight],
  &[TopFrontCenter],
  &[TopBackCenter],
  &[TopCenter],
  &[LowFrequency2],
  &[BottomFrontLeft, BottomFrontRight],
  &[BottomFrontCenter],
  &[BackCenter],
  &[ScreenLeft, ScreenRight],
  &[WideLeft, WideRight],
];
/// The four-character code that begins the codecs parameter (TS 103 190-2 section E.13).
pub(super) const FOUR_CHARACTER_CODE: &str = "ac-4";

/// A `bitstream_version` above 2, which no decoder of the pinned edition decodes (TS 103 190-2 section 6.3.2.1.1; the
/// maintainer's choice at plan Phase 4, task 5, part 5d).
pub(super) const BITSTREAM_VERSION: CodecFinding = CodecFinding::Warning(
  "ac4.bitstream_version",
  "no AC-4 decoder of the pinned edition decodes this bitstream version",
);
/// A `frame_rate_index` that table 83 or 84 of TS 103 190-1 reserves for the base sampling frequency.
pub(super) const FRAME_RATE_INDEX: CodecFinding = CodecFinding::Warning(
  "ac4.frame_rate_index",
  "the AC-4 frame rate index is reserved for its base sampling frequency",
);
/// A `dsi_sf_multiplier` that table E.5d of TS 103 190-1 does not define for the base sampling frequency.
pub(super) const MULTIPLIER: CodecFinding = CodecFinding::Warning(
  "ac4.sampling_frequency_multiplier",
  "the AC-4 sampling frequency multiplier is not defined for its base sampling frequency",
);
/// A `presentation_config` that neither TS 103 190-1's table 85 nor TS 103 190-2's table 53 defines.
pub(super) const CONFIGURATION: CodecFinding = CodecFinding::Warning(
  "ac4.presentation_configuration",
  "the AC-4 presentation configuration is reserved",
);
/// An `md_compat` that table 86 of TS 103 190-1 or table 55 of TS 103 190-2 reserves.
pub(super) const COMPATIBILITY: CodecFinding = CodecFinding::Warning(
  "ac4.decoder_compatibility",
  "the AC-4 decoder compatibility level is reserved",
);
/// A channel mode that table 88 of TS 103 190-1 or table A.28 of TS 103 190-2 does not define.
pub(super) const CHANNEL_MODE: CodecFinding =
  CodecFinding::Warning("ac4.channel_mode", "the AC-4 channel mode is reserved");
/// An `n_language_tag_bytes` that TS 103 190-1 section 4.3.3.8.6 reserves.
pub(super) const LANGUAGE_TAG: CodecFinding =
  CodecFinding::Warning("ac4.language_tag", "the length of an AC-4 language tag is reserved");
/// A `reserved_zero` field that is not 0 (TS 103 190-2 sections E.10.1 and E.11.1; TS 103 190-1 section E.4a.1).
pub(super) const RESERVED: CodecFinding = CodecFinding::Warning(
  "ac4.reserved",
  "reserved bits of the AC-4 decoder specific information are not 0",
);

/// The bit of `Observed` that notes a `dsi_sf_multiplier` that the base sampling frequency does not allow.
pub(super) const OBSERVED_MULTIPLIER: u8 = 0b1;
/// The bit of `Observed` that notes a reserved `presentation_config`.
pub(super) const OBSERVED_CONFIGURATION: u8 = 0b10;
/// The bit of `Observed` that notes a reserved `md_compat`.
pub(super) const OBSERVED_COMPATIBILITY: u8 = 0b100;
/// The bit of `Observed` that notes a reserved channel mode.
pub(super) const OBSERVED_CHANNEL_MODE: u8 = 0b1000;
/// The bit of `Observed` that notes a reserved `n_language_tag_bytes`.
pub(super) const OBSERVED_LANGUAGE_TAG: u8 = 0b1_0000;
/// The bit of `Observed` that notes a `reserved_zero` field that is not 0.
pub(super) const OBSERVED_RESERVED: u8 = 0b10_0000;
/// The warning of each bit of `Observed`, in the order in which the map gives them.
pub(super) const OBSERVED_WARNINGS: [(u8, CodecFinding); 6] = [
  (OBSERVED_MULTIPLIER, MULTIPLIER),
  (OBSERVED_CONFIGURATION, CONFIGURATION),
  (OBSERVED_COMPATIBILITY, COMPATIBILITY),
  (OBSERVED_CHANNEL_MODE, CHANNEL_MODE),
  (OBSERVED_LANGUAGE_TAG, LANGUAGE_TAG),
  (OBSERVED_RESERVED, RESERVED),
];

/// The bits of a presentation of `ac4_dsi_v1()` before its fields, `presentation_version` and `pres_bytes`, the fewest
/// that each presentation that `n_presentations` counts takes (TS 103 190-2 section E.6).
pub(super) const PRESENTATION_HEAD_BITS: u32 = 16;
/// The bytes of a presentation of `ac4_dsi_v1()` before its fields.
pub(super) const PRESENTATION_HEAD_BYTES: usize = 2;
/// The fewest bits of a presentation of TS 103 190-1's `ac4_dsi()`: `b_single_substream`, `presentation_config`,
/// `presentation_version` and `n_add_emdf_substreams` of EMDF substreams alone, 18, up to its byte alignment (TS 103
/// 190-1 section E.4a.1).
pub(super) const PART_ONE_PRESENTATION_BITS: u32 = 24;
/// The bits that `b_program_id` makes due: `short_program_id` and `b_uuid` (TS 103 190-2 section E.6).
pub(super) const PROGRAM_IDENTIFIER_DUE_BITS: u32 = 17;
/// The forms of the header of `ac4_dsi_v1()` that its program identifier's fields give: none below bitstream version 2,
/// and above it a clear `b_program_id`, `short_program_id` with a clear `b_uuid`, and `program_uuid` (TS 103 190-2
/// section E.6).
pub(super) const HEADER_FORMS: usize = 4;
