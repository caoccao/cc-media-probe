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

//! The byte sequences of a NAL unit that H.264, H.265 and H.266 share (ITU-T H.264, section 7.4.1 and Annex B; ITU-T
//! H.265, section 7.4.2 and Annex B), and the entries of the configuration records of ISO/IEC 14496-15 (its committed
//! description, sections 2 and 3); and the two SEI messages of H.265 and H.266 that the reader keeps (ITU-T H.265, annex
//! D; ITU-T H.274, section 8).

use std::ops::RangeInclusive;

/// The zero bytes of a start code prefix, `0x000001`, before its 1 (section B.1.1).
pub(crate) const PREFIX_ZEROS: u8 = 2;
/// The last byte of a start code prefix.
pub(crate) const PREFIX_ONE: u8 = 1;
/// The zero bytes of `0x000000`, which ends a NAL unit, after which only `trailing_zero_8bits` come before the next
/// start code prefix (sections 7.4.1, B.1.1 and B.2).
pub(crate) const UNIT_END_ZEROS: u8 = 3;
/// The byte that may not follow two zero bytes within a NAL unit, `0x000002` (section 7.4.1).
pub(crate) const FORBIDDEN_AFTER_ZEROS: u8 = 2;
/// `emulation_prevention_three_byte`, after two zero bytes within a NAL unit (section 7.4.1).
pub(crate) const EMULATION_PREVENTION: u8 = 3;
/// The largest byte that may follow `0x000003` within a NAL unit, `0x00000303` (section 7.4.1).
pub(crate) const LARGEST_ESCAPED_BYTE: u8 = 3;
/// The zero bits that the byte after an emulation prevention byte starts with, a byte of 0x00 to 0x03 (section 7.4.1).
pub(crate) const ESCAPED_ZERO_BITS: u8 = 6;
/// The bytes of each parameter set's length in the record.
pub(crate) const RECORD_LENGTH_BYTES: usize = 2;
/// The most bytes of a field that a walk keeps as they come: a sample's length before a NAL unit, of
/// `lengthSizeMinusOne` + 1 bytes.
pub(crate) const MOST_FIELD_BYTES: usize = 4;
/// The identifiers of a parameter set that `Identifiers` tells apart, 0 to 255, those of an H.264 picture parameter set
/// (ITU-T H.264, section 7.4.2.2), those of every other kind among them.
pub(crate) const LISTED_IDENTIFIERS: u32 = 256;
/// The words of 64 bits that hold one bit for each of them.
pub(crate) const IDENTIFIER_WORDS: usize = 4;
/// The identifiers beyond those that `Identifiers` keeps as they are, which break the range of every kind of set.
pub(crate) const UNLISTED_IDENTIFIERS: usize = 8;
/// The start of a damaged activation's message where the first slice of H.264 or H.265 names a picture parameter set
/// that no set has.
pub(crate) const ACTIVATION_SLICE: &str = "the first slice names picture parameter set";
/// The start of a damaged activation's message where the first slice's picture parameter set names a sequence
/// parameter set that no set has.
pub(crate) const ACTIVATION_PICTURE: &str = "the first slice's picture parameter set names sequence parameter set";
/// The part of a damaged activation's message after an identifier that no set has.
pub(crate) const ACTIVATION_UNANSWERED: &str = "which no parameter set read before it has";
/// The message of candidates that disagree, before the fields that they disagree on.
pub(crate) const CANDIDATES_DISAGREE_MESSAGE: &str =
  "the parameter sets that the first picture could activate disagree, so that they give none of these fields";
/// The message of a header whose sets give no field for want of candidates.
pub(crate) const CANDIDATES_MISSING_MESSAGE: &str = "not every sequence parameter set that the first picture could activate was read and kept, so that the parameter sets give no field";
/// The label of the identifiers of the sequence parameter sets read, in a damaged activation's message.
pub(crate) const SEQUENCE_SETS_READ: &str = "sequence parameter sets read";
/// The label of the identifiers of the picture parameter sets read, in a damaged activation's message.
pub(crate) const PICTURE_SETS_READ: &str = "picture parameter sets read";
/// What a finding's message lists where no set was read.
pub(crate) const IDENTIFIERS_NONE: &str = "none";
/// What a finding's message lists for the identifiers beyond 255 of the sets read after the first eight, and for one
/// not known.
pub(crate) const IDENTIFIERS_BEYOND: &str = "others beyond 255";
/// The separator of the names that a finding's message lists.
pub(crate) const LIST_SEPARATOR: &str = ", ";
/// The names of the normalized fields that the candidates can disagree on, in the order of the finding's bits.
pub(crate) const DISAGREEING_FIELDS: [&str; 11] = [
  "profile",
  "level",
  "coded_size",
  "visible_size",
  "pixel_aspect_ratio",
  "bit_depth",
  "chroma_format",
  "color",
  "frame_rate",
  "tier",
  "scan_type",
];
/// The sample aspect ratios that `aspect_ratio_idc` 1 to 16 name (ITU-T H.264, Table E-1; ITU-T H.265, Table E.1).
pub(crate) const SAMPLE_ASPECT_RATIOS: [(u64, u64); 16] = [
  (1, 1),
  (12, 11),
  (10, 11),
  (16, 11),
  (40, 33),
  (24, 11),
  (20, 11),
  (32, 11),
  (80, 33),
  (18, 11),
  (15, 11),
  (64, 33),
  (160, 99),
  (4, 3),
  (3, 2),
  (2, 1),
];
/// `chroma_format_idc` 0, monochrome (ITU-T H.264 and H.265, Table 6-1).
pub(crate) const MONOCHROME: u32 = 0;
/// `chroma_format_idc` 1, 4:2:0.
pub(crate) const FOUR_TWO_ZERO: u32 = 1;
/// `chroma_format_idc` 2, 4:2:2.
pub(crate) const FOUR_TWO_TWO: u32 = 2;
/// `chroma_format_idc` 3, 4:4:4.
pub(crate) const FOUR_FOUR_FOUR: u32 = 3;
/// The matrix coefficients that need 4:4:4 chroma and one bit depth, the identity of RGB and the two reversible ones
/// of `YCgCo` (ITU-T H.264, section E.2.1; ITU-T H.265, section E.3.1).
pub(crate) const FULL_CHROMA_MATRICES: [u8; 3] = [0, 16, 17];
/// The matrix coefficients `YCgCo`, which need one bit depth, or 4:4:4 chroma of one bit more than luma (same
/// sections).
pub(crate) const COLOR_GREEN_ORANGE_MATRIX: u8 = 8;
/// The matrix coefficients that the chromaticities of the primaries give, which need primaries that state them (same
/// sections).
pub(crate) const CHROMATICITY_MATRICES: [u8; 2] = [12, 13];
/// The color primaries that state their chromaticities (same sections; ITU-T H.264, Table E-3; ITU-T H.265, Table E.3).
pub(crate) const CHROMATICITY_PRIMARIES: [u8; 11] = [1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 22];
/// The luma samples of a chroma sample along an axis that is subsampled (Table 6-1).
pub(crate) const SUBSAMPLING: u64 = 2;
/// The bit depth that `bit_depth_luma_minus8` and `bit_depth_chroma_minus8` of 0 state.
pub(crate) const SMALLEST_BIT_DEPTH: u32 = 8;
/// The name of the tier of `general_tier_flag` 0 (ITU-T H.265, section A.4.1).
pub(crate) const MAIN_TIER: &str = "Main";
/// The name of the tier of `general_tier_flag` 1.
pub(crate) const HIGH_TIER: &str = "High";
/// The sides of a cropping window, each with its offset: left, right, top and bottom.
pub(crate) const WINDOW_SIDES: usize = 4;
/// The bit depths that a set states: luma's and chroma's.
pub(crate) const STATED_DEPTHS: usize = 2;
/// The first byte of `rbsp_trailing_bits( )` after whole bytes: the stop bit and the zero bits of its byte (section
/// 7.3.2.11).
pub(crate) const TRAILING_BYTE: u8 = 0x80;
/// The byte of a `payloadType` or `payloadSize` that another follows (section 7.3.5).
pub(crate) const EXTENDING_BYTE: u8 = 0xff;
/// The bytes of `mastering_display_colour_volume( )` (section D.2.28).
pub(crate) const MASTERING_DISPLAY_BYTES: usize = 24;
/// The bytes of `content_light_level_info( )` (section D.2.35).
pub(crate) const CONTENT_LIGHT_LEVEL_BYTES: usize = 4;
/// `payloadType` 137, the mastering display colour volume (section D.2.1).
pub(crate) const MASTERING_DISPLAY: u64 = 137;
/// `payloadType` 144, the content light level information (section D.2.1).
pub(crate) const CONTENT_LIGHT_LEVEL: u64 = 144;
/// The units of a chromaticity coordinate of 1, each 0.00002 (section D.3.28).
pub(crate) const CHROMATICITY_DENOMINATOR: u64 = 50_000;
/// The units of a candela per square meter, each 0.0001 (section D.3.28).
pub(crate) const LUMINANCE_DENOMINATOR: u64 = 10_000;
/// The `display_primaries_x` and `white_point_x` that specify a coordinate; any other leaves it unknown.
pub(crate) const X_COORDINATES: RangeInclusive<u32> = 5..=37_000;
/// The `display_primaries_y` and `white_point_y` that specify a coordinate.
pub(crate) const Y_COORDINATES: RangeInclusive<u32> = 5..=42_000;
/// The `max_display_mastering_luminance` that specify a luminance.
pub(crate) const MAXIMUM_LUMINANCES: RangeInclusive<u32> = 50_000..=100_000_000;
/// The `min_display_mastering_luminance` that specify a luminance.
pub(crate) const MINIMUM_LUMINANCES: RangeInclusive<u32> = 1..=50_000;
