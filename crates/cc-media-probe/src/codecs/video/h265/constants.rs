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

//! The values of the H.265 reader and of its mapping (ITU-T H.265, sections 7.3.1.2, 7.3.4, 7.3.7, A.3, A.4.1, D.3.28
//! and E.3; the committed description of ISO/IEC 14496-15, section 3), and the codes and messages of its findings.

use std::ops::RangeInclusive;

use super::conformance::IndicationFindings;
use crate::codecs::CodecFinding;

/// The header storage that a stream's reader takes: the size of its continuation, rounded up.
pub(crate) const CHARGE: usize = 128;
/// The bytes of a NAL unit's header (section 7.3.1.2).
pub(crate) const UNIT_HEADER_BYTES: usize = 2;
/// `forbidden_zero_bit` in a NAL unit's first byte.
pub(crate) const FORBIDDEN_BIT: u8 = 0x80;
/// The bit of a NAL unit's first byte below `nal_unit_type`, the highest of `nuh_layer_id`.
pub(crate) const HIGHEST_LAYER_BIT: u8 = 1;
/// The place of that bit in `nuh_layer_id`.
pub(crate) const HIGHEST_LAYER_SHIFT: u32 = 5;
/// The bits of `nuh_temporal_id_plus1`, below the rest of `nuh_layer_id` in the second byte.
pub(crate) const LAYER_LOW_SHIFT: u32 = 3;
/// `nuh_temporal_id_plus1` in the second byte.
pub(crate) const TEMPORAL_MASK: u8 = 0x07;
/// The place of `nal_unit_type` in the first byte.
pub(crate) const UNIT_TYPE_SHIFT: u32 = 1;
/// `nal_unit_type`, once shifted.
pub(crate) const UNIT_TYPE_MASK: u8 = 0x3f;
/// The `nuh_layer_id` after which decoders ignore everything in a NAL unit (section 7.4.2.2).
pub(crate) const IGNORED_LAYER: u8 = 63;

/// The first half of the 88 bits of a sub-layer's profile, which a read of at most 64 bits passes over.
pub(crate) const PROFILE_HALF_BITS: u32 = 40;
/// The second half: the constraint flags.
pub(crate) const CONSTRAINT_HALF_BITS: u32 = 48;
/// The bits of `lt_ref_pic_poc_lsb_sps` beyond `log2_max_pic_order_cnt_lsb_minus4` (section 7.3.2.2.1).
pub(crate) const ORDER_COUNT_BITS: u32 = 4;
/// The flags of `sps_range_extension( )` (section 7.3.2.2.2).
pub(crate) const RANGE_EXTENSION_FLAGS: u32 = 9;
/// The sizes of the scaling lists, `sizeId` 0 to 3 (section 7.3.4).
pub(crate) const SCALING_SIZES: u32 = 4;
/// The matrices of each size, `matrixId` 0 to 5.
pub(crate) const MATRICES: u32 = 6;
/// The step of `matrixId` for the largest size.
pub(crate) const LARGE_MATRIX_STEP: usize = 3;
/// The sizes whose lists state `scaling_list_dc_coef_minus8`.
pub(crate) const DC_SIZES: RangeInclusive<u32> = 2..=3;
/// The base 2 logarithm of the entries of a list of the smallest size.
pub(crate) const SMALLEST_LIST_BITS: u32 = 4;
/// The most entries of a list.
pub(crate) const LARGEST_LIST: u32 = 64;
/// The most pictures of a short-term reference picture set: the pictures that a decoder holds, `MaxDpbSize`, 16
/// (section A.4.2), which bounds `NumDeltaPocs` through `sps_max_dec_pic_buffering_minus1` (section 7.4.8).
pub(crate) const MOST_REFERENCE_PICTURES: usize = 16;

/// The bytes of the record's fixed fields, from `configurationVersion` to `numOfArrays`.
pub(crate) const RECORD_FIXED_BYTES: usize = 23;
/// The bytes of an array's header.
pub(crate) const ARRAY_BYTES: usize = 3;
/// The bytes of a field of 16 bits.
pub(crate) const WORD_BYTES: usize = 2;
/// The `lengthSizeMinusOne` that the record forbids, 2: the length sizes are 1, 2 and 4 bytes.
pub(crate) const FORBIDDEN_LENGTH_SIZE: u8 = 2;
/// The value of a run of four reserved bits that the record sets to ones.
pub(crate) const FOUR_ONES: u8 = 0x0f;
/// The value of a run of five reserved bits that the record sets to ones.
pub(crate) const FIVE_ONES: u8 = 0x1f;
/// The value of a run of six reserved bits that the record sets to ones.
pub(crate) const SIX_ONES: u8 = 0x3f;

/// The byte of a `payloadType` or `payloadSize` that another follows (section 7.3.5).
pub(crate) const EXTENDING_BYTE: u8 = 0xff;
/// The bytes of `mastering_display_colour_volume( )` (section D.2.28).
pub(crate) const MASTERING_DISPLAY_BYTES: u64 = 24;
/// The bytes of `content_light_level_info( )` (section D.2.35).
pub(crate) const CONTENT_LIGHT_LEVEL_BYTES: u64 = 4;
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

/// `general_progressive_source_flag` among the 48 bits after the compatibility flags (section 7.3.3).
pub(crate) const PROGRESSIVE_SOURCE: u64 = 1 << 47;
/// `general_interlaced_source_flag`.
pub(crate) const INTERLACED_SOURCE: u64 = 1 << 46;
/// `general_frame_only_constraint_flag`.
pub(crate) const FRAMES_ONLY: u64 = 1 << 44;
/// The profiles, as their flags among the 32 of `general_profile_compatibility_flag`, whose syntax states the nine
/// flags of Table A.2 after those four, 4 to 11 (section 7.3.3).
pub(crate) const PROFILES_OF_NINE_FLAGS: u32 = 0x0ff0_0000;
/// Those of them whose syntax states `general_max_14bit_constraint_flag` too: 5, 9, 10 and 11.
pub(crate) const PROFILES_OF_FOURTEEN_BITS: u32 = 0x0470_0000;
/// The profile whose syntax states `general_one_picture_only_constraint_flag` alone, 2.
pub(crate) const PROFILE_OF_ONE_PICTURE: u32 = 0x2000_0000;
/// The profiles whose syntax states `general_inbld_flag` in the last of the 48 bits: 1 to 5, 9 and 11, those of Annex
/// A.
pub(crate) const PROFILES_OF_INDEPENDENT_LAYERS: u32 = 0x7c50_0000;
/// `general_reserved_zero_33bits`, after `general_max_14bit_constraint_flag` (section 7.3.3).
pub(crate) const RESERVED_AFTER_FOURTEEN_BITS: u64 = 0x0003_ffff_fffe;
/// `general_reserved_zero_34bits`, after the nine flags.
pub(crate) const RESERVED_AFTER_NINE_FLAGS: u64 = 0x0007_ffff_fffe;
/// `general_reserved_zero_7bits` and `general_reserved_zero_35bits`, around
/// `general_one_picture_only_constraint_flag`.
pub(crate) const RESERVED_AROUND_ONE_PICTURE: u64 = 0x0fef_ffff_fffe;
/// `general_reserved_zero_43bits`, after the first four flags.
pub(crate) const RESERVED_AFTER_FOUR_FLAGS: u64 = 0x0fff_ffff_fffe;
/// `general_reserved_zero_bit`, in the place of `general_inbld_flag`.
pub(crate) const RESERVED_LAST_BIT: u64 = 1;
/// The place of the lowest of the nine flags of Table A.2, `general_lower_bit_rate_constraint_flag`.
pub(crate) const CONSTRAINT_FLAGS_SHIFT: u32 = 35;
/// Those nine flags, once shifted: `general_max_12bit_constraint_flag` the highest.
pub(crate) const CONSTRAINT_FLAGS_MASK: u64 = 0x1ff;
/// `general_max_14bit_constraint_flag`, below them.
pub(crate) const FOURTEEN_BIT_FLAG: u64 = 1 << 34;
/// Its place above the nine flags in the patterns of `PROFILES`, as Tables A.3, A.5 and A.7 order them.
pub(crate) const FOURTEEN_BIT_PLACE: u64 = 0x200;
/// The nine flags in those patterns.
pub(crate) const NINE_FLAGS: u16 = 0x1ff;
/// `general_one_picture_only_constraint_flag` in them.
pub(crate) const ONE_PICTURE_FLAG: u16 = 0b10;
/// `MinCbLog2SizeY` less `log2_min_luma_coding_block_size_minus3` (section 7.4.3.2.1, equation 7-10).
pub(crate) const SMALLEST_BLOCK_BITS: u32 = 3;
/// The largest `bit_depth_luma_minus8` and `bit_depth_chroma_minus8` (section 7.4.3.2.1).
pub(crate) const LARGEST_DEPTH_MINUS_EIGHT: u32 = 8;
/// The largest `elemental_duration_in_tc_minus1` (section E.3.2).
pub(crate) const LARGEST_ELEMENTAL_DURATION_MINUS_ONE: u32 = 2_047;
/// The sequence parameter set identifiers, 0 to 15 (section 7.4.3.2.1).
pub(crate) const SEQUENCE_IDENTIFIERS: u32 = 16;
/// The picture parameter set identifiers, 0 to 63 (section 7.4.3.3.1).
pub(crate) const PICTURE_IDENTIFIERS: u32 = 64;
/// `vps_reserved_0xffff_16bits` (section 7.4.3.1).
pub(crate) const RESERVED_ONES: u16 = 0xffff;

/// The profiles of a base layer, each by its `general_profile_idc`, the constraint flags that tell it within its
/// family, as a mask and their value, and its name: section A.3 for 1 to 3, where
/// `general_one_picture_only_constraint_flag` tells Main 10 Still Picture, and Tables A.2, A.3, A.5 and A.7 for 4, 5, 9
/// and 11. The flags are `general_max_14bit_constraint_flag`, which Table A.2 lacks,
/// `general_max_12bit_constraint_flag`, those of 10 and of 8 bits, of 4:2:2, of 4:2:0 and of monochrome,
/// `general_intra_constraint_flag`, `general_one_picture_only_constraint_flag` and
/// `general_lower_bit_rate_constraint_flag`, which an intra profile leaves open.
pub(crate) static PROFILES: [(u8, u16, u16, &str); 36] = [
  (1, 0, 0, "Main"),
  (2, 0b00_0000_0010, 0b00_0000_0010, "Main 10 Still Picture"),
  (2, 0, 0, "Main 10"),
  (3, 0, 0, "Main Still Picture"),
  (4, 0b01_1111_1111, 0b01_1111_1001, "Monochrome"),
  (4, 0b01_1111_1111, 0b01_1011_1001, "Monochrome 10"),
  (4, 0b01_1111_1111, 0b01_0011_1001, "Monochrome 12"),
  (4, 0b01_1111_1111, 0b00_0011_1001, "Monochrome 16"),
  (4, 0b01_1111_1111, 0b01_0011_0001, "Main 12"),
  (4, 0b01_1111_1111, 0b01_1010_0001, "Main 4:2:2 10"),
  (4, 0b01_1111_1111, 0b01_0010_0001, "Main 4:2:2 12"),
  (4, 0b01_1111_1111, 0b01_1100_0001, "Main 4:4:4"),
  (4, 0b01_1111_1111, 0b01_1000_0001, "Main 4:4:4 10"),
  (4, 0b01_1111_1111, 0b01_0000_0001, "Main 4:4:4 12"),
  (4, 0b01_1111_1110, 0b01_1111_0100, "Main Intra"),
  (4, 0b01_1111_1110, 0b01_1011_0100, "Main 10 Intra"),
  (4, 0b01_1111_1110, 0b01_0011_0100, "Main 12 Intra"),
  (4, 0b01_1111_1110, 0b01_1010_0100, "Main 4:2:2 10 Intra"),
  (4, 0b01_1111_1110, 0b01_0010_0100, "Main 4:2:2 12 Intra"),
  (4, 0b01_1111_1110, 0b01_1100_0100, "Main 4:4:4 Intra"),
  (4, 0b01_1111_1110, 0b01_1000_0100, "Main 4:4:4 10 Intra"),
  (4, 0b01_1111_1110, 0b01_0000_0100, "Main 4:4:4 12 Intra"),
  (4, 0b01_1111_1110, 0b00_0000_0100, "Main 4:4:4 16 Intra"),
  (4, 0b01_1111_1110, 0b01_1100_0110, "Main 4:4:4 Still Picture"),
  (4, 0b01_1111_1110, 0b00_0000_0110, "Main 4:4:4 16 Still Picture"),
  (5, 0b11_1111_1111, 0b11_1100_0001, "High Throughput 4:4:4"),
  (5, 0b11_1111_1111, 0b11_1000_0001, "High Throughput 4:4:4 10"),
  (5, 0b11_1111_1111, 0b10_0000_0001, "High Throughput 4:4:4 14"),
  (5, 0b11_1111_1110, 0b00_0000_0100, "High Throughput 4:4:4 16 Intra"),
  (9, 0b11_1111_1111, 0b11_1111_0001, "Screen-Extended Main"),
  (9, 0b11_1111_1111, 0b11_1011_0001, "Screen-Extended Main 10"),
  (9, 0b11_1111_1111, 0b11_1100_0001, "Screen-Extended Main 4:4:4"),
  (9, 0b11_1111_1111, 0b11_1000_0001, "Screen-Extended Main 4:4:4 10"),
  (
    11,
    0b11_1111_1111,
    0b11_1100_0001,
    "Screen-Extended High Throughput 4:4:4",
  ),
  (
    11,
    0b11_1111_1111,
    0b11_1000_0001,
    "Screen-Extended High Throughput 4:4:4 10",
  ),
  (
    11,
    0b11_1111_1111,
    0b10_0000_0001,
    "Screen-Extended High Throughput 4:4:4 14",
  ),
];
/// The `general_profile_idc` whose profiles the constraint flags tell apart or confirm, beside that identifier and
/// beside its `general_profile_compatibility_flag` alike (sections A.3.5 to A.3.8, G.11.1, H.11.1 and I.11.1).
pub(crate) const PROFILES_OF_CONSTRAINTS: RangeInclusive<u8> = 4..=14;
/// The constraint flags that indicate a profile of a layer beside the base layer, each by its `general_profile_idc`,
/// with a mask and their value, ordered as in `PROFILES`: sections G.11.1.1, H.11.1.1, I.11.1.1 and G.11.1.2 for 6, 7,
/// 8, 12 and 13, which leave `general_max_14bit_constraint_flag` open, and Tables H.4 and G.2 for 10 and 14.
pub(crate) static LAYERED_PROFILES: [(u8, u16, u16); 15] = [
  (6, 0b01_1111_1111, 0b01_1111_0001),  // Multiview Main
  (6, 0b01_1111_1111, 0b01_1011_0001),  // Multiview Main 10
  (7, 0b01_1111_1111, 0b01_1111_0001),  // Scalable Main
  (7, 0b01_1111_1111, 0b01_1011_0001),  // Scalable Main 10
  (8, 0b01_1111_1111, 0b01_1111_0001),  // 3D Main
  (10, 0b11_1111_1111, 0b11_1111_1001), // Scalable Monochrome
  (10, 0b11_1111_1111, 0b11_0011_1001), // Scalable Monochrome 12
  (10, 0b11_1111_1111, 0b00_0011_1001), // Scalable Monochrome 16
  (10, 0b11_1111_1111, 0b11_1100_0001), // Scalable Main 4:4:4
  (12, 0b01_1111_1111, 0b01_1111_0001), // Multiview Extended
  (13, 0b01_1111_1111, 0b01_1011_0001), // Multiview Extended 10
  (14, 0b11_1111_1111, 0b11_1111_1001), // Multiview Monochrome
  (14, 0b11_1111_1111, 0b11_1011_1001), // Multiview Monochrome 10
  (14, 0b11_1111_1111, 0b11_0011_1001), // Multiview Monochrome 12
  (14, 0b11_1111_1111, 0b00_0011_1001), // Multiview Monochrome 16
];
/// The levels, each by its `general_level_idc`, 30 times its number (section A.4.1; Table A.8), with level 8.5.
pub(crate) static LEVELS: [(u8, &str); 18] = [
  (30, "1"),
  (60, "2"),
  (63, "2.1"),
  (90, "3"),
  (93, "3.1"),
  (120, "4"),
  (123, "4.1"),
  (150, "5"),
  (153, "5.1"),
  (156, "5.2"),
  (180, "6"),
  (183, "6.1"),
  (186, "6.2"),
  (189, "6.3"),
  (210, "7"),
  (213, "7.1"),
  (216, "7.2"),
  (255, "8.5"),
];

/// The `general_level_idc` of level 4, the lowest that has the High tier (section A.4.1; Table A.8).
pub(crate) const LOWEST_LEVEL_OF_HIGH_TIER: u8 = 120;
/// The `general_level_idc` of level 8.5, which sets no limits and has no tier: its `general_tier_flag` is 1, which
/// decoders ignore (section A.4.1).
pub(crate) const UNLIMITED_LEVEL: u8 = 255;
/// `general_profile_compatibility_flag[ 0 ]`, the first of the 32 (section 7.3.3); that of each identifier is as many
/// places below it.
pub(crate) const FIRST_COMPATIBILITY_FLAG: u32 = 0x8000_0000;
/// The flags of the identifiers that no annex specifies, 0 and 15 to 31, which are 0 (section 7.4.4; Annexes A, G, H
/// and I).
pub(crate) const RESERVED_COMPATIBILITY_FLAGS: u32 = 0x8001_ffff;
/// The flags of the identifiers that Annex A does not specify, which are 0 where the bitstream has the base layer
/// alone: section 7.4.4 allows those of Annex A, and section F.7.4.4 the others for a bitstream of several layers.
pub(crate) const RESERVED_BESIDE_ONE_LAYER: u32 = !PROFILES_OF_INDEPENDENT_LAYERS;
/// The `vps_max_layers_minus1` and the `vps_max_layer_id` that section 7.4.3.1 reserves, which decoders allow.
pub(crate) const RESERVED_LAYERS: u8 = 63;

/// The record's reserved bits are not all ones, or an array's is not 0 (`iso-iec-14496-15.md` section 3).
pub(crate) const RECORD_RESERVED: CodecFinding = CodecFinding::Warning(
  "h265_configuration.reserved_bits",
  "the configuration record's reserved bits are not all ones, or the reserved bit of one of its arrays is not 0",
);
/// The record's `general_level_idc` names no level, so the record declares none (section A.4.1).
pub(crate) const RECORD_LEVEL: CodecFinding = CodecFinding::Warning(
  "h265_configuration.level",
  "the configuration record's general_level_idc names no level of Table A.8, nor level 8.5",
);
/// The record's `general_profile_space` is not 0, so the record declares no profile, tier or level (section 7.4.4).
pub(crate) const RECORD_PROFILE_SPACE: CodecFinding = CodecFinding::Warning(
  "h265_configuration.profile_space",
  "the configuration record's general_profile_space is not 0; the record declares no profile, tier or level",
);
/// The record's `general_profile_idc` and constraint flags indicate no profile, so the record declares none (section
/// 7.4.4).
pub(crate) const RECORD_PROFILE: CodecFinding = CodecFinding::Warning(
  "h265_configuration.profile",
  "the configuration record's general_profile_idc and constraint flags indicate no profile of Annex A; the record declares no profile",
);
/// The record's `general_profile_compatibility_flag` of its own profile is 0, or that of a reserved one, or of one that
/// the record's constraint flags do not indicate, 1 (section 7.4.4; Annexes A, G, H and I).
pub(crate) const RECORD_PROFILE_COMPATIBILITY: CodecFinding = CodecFinding::Warning(
  "h265_configuration.profile_compatibility",
  "the configuration record's general_profile_compatibility_flag of its general_profile_idc is 0, or that of an identifier that no annex specifies, or of which the record's constraint flags indicate no profile, is 1",
);
/// One of the record's 48 constraint bits that the syntax of its profile reserves is 1 (section 7.4.4).
pub(crate) const RECORD_RESERVED_CONSTRAINTS: CodecFinding = CodecFinding::Warning(
  "h265_configuration.reserved_constraint_bits",
  "one of the configuration record's constraint bits that section 7.4.4 of ITU-T H.265 reserves for its profile is not 0",
);
/// The record's `general_tier_flag` is one that its level forbids, so the record declares no tier (section A.4.1).
pub(crate) const RECORD_TIER: CodecFinding = CodecFinding::Warning(
  "h265_configuration.tier",
  "the configuration record's general_tier_flag is 1 for a level below 4, or 0 for level 8.5; the record declares no tier",
);
/// What the record's profile, tier and level warn of.
pub(crate) const RECORD_INDICATION: IndicationFindings = IndicationFindings {
  space: RECORD_PROFILE_SPACE,
  profile: RECORD_PROFILE,
  compatibility: RECORD_PROFILE_COMPATIBILITY,
  reserved: RECORD_RESERVED_CONSTRAINTS,
  level: RECORD_LEVEL,
  tier: RECORD_TIER,
};
/// `lengthSizeMinusOne` is 2, which the record does not allow.
pub(crate) const RECORD_LENGTH_SIZE: CodecFinding = CodecFinding::Warning(
  "h265_configuration.length_size",
  "the configuration record's lengthSizeMinusOne is 2, which states no length size of 1, 2 or 4 bytes",
);
/// Bytes after the record were passed over unread.
pub(crate) const RECORD_UNREAD_BYTES: CodecFinding = CodecFinding::Warning(
  "h265_configuration.unread_bytes",
  "bytes after the configuration record were passed over unread; the details give their count",
);
/// A video or sequence parameter set's NAL unit has a `TemporalId` other than 0 (section 7.4.2.2).
pub(crate) const TEMPORAL_IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h265.temporal_identifier",
  "the TemporalId of a video or sequence parameter set's NAL unit is not 0",
);
/// A video parameter set's `vps_reserved_0xffff_16bits` is not 0xFFFF (section 7.4.3.1).
pub(crate) const VIDEO_RESERVED: CodecFinding = CodecFinding::Warning(
  "h265.reserved_ones",
  "a video parameter set's vps_reserved_0xffff_16bits is not 0xFFFF",
);
/// An identifier lies beyond its range (sections 7.4.3.2.1 and 7.4.3.3.1).
pub(crate) const IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h265.identifier",
  "a parameter set identifier lies beyond its range, 0 to 15 for a sequence and 0 to 63 for a picture parameter set",
);
/// A set of one temporal sub-layer states a `vps_temporal_id_nesting_flag` or a `sps_temporal_id_nesting_flag` of 0
/// (sections 7.4.3.1 and 7.4.3.2.1).
pub(crate) const TEMPORAL_NESTING: CodecFinding = CodecFinding::Warning(
  "h265.temporal_nesting",
  "a video or sequence parameter set of one temporal sub-layer has a temporal_id_nesting_flag of 0, which must be 1",
);
/// A set's `general_profile_space` is not 0, so the set gives no profile, tier or level (section 7.4.4).
pub(crate) const PROFILE_SPACE: CodecFinding = CodecFinding::Warning(
  "h265.profile_space",
  "a video or sequence parameter set's general_profile_space is not 0; the set gives no profile, tier or level",
);
/// A set's `general_level_idc` names no level, so the set gives none (section A.4.1).
pub(crate) const LEVEL: CodecFinding = CodecFinding::Warning(
  "h265.level",
  "a video or sequence parameter set's general_level_idc names no level of Table A.8, nor level 8.5",
);
/// A set's `general_profile_idc` and constraint flags indicate no profile, so the set gives none (section 7.4.4).
pub(crate) const PROFILE: CodecFinding = CodecFinding::Warning(
  "h265.profile",
  "a video or sequence parameter set's general_profile_idc and constraint flags indicate no profile of Annex A; the set gives no profile",
);
/// A set's `general_profile_compatibility_flag` of its own profile is 0, or that of a reserved one, or of one that the
/// set's constraint flags do not indicate, or, in a video parameter set of one layer, of one that Annex A does not
/// specify, 1 (sections 7.4.4 and F.7.4.4; Annexes A, G, H and I).
pub(crate) const PROFILE_COMPATIBILITY: CodecFinding = CodecFinding::Warning(
  "h265.profile_compatibility",
  "a video or sequence parameter set's general_profile_compatibility_flag of its general_profile_idc is 0, or that of an identifier that no annex specifies, or that Annex A does not specify beside a vps_max_layers_minus1 of 0, or of which the set's constraint flags indicate no profile, is 1",
);
/// One of a set's 48 constraint bits that the syntax of its profile reserves is 1 (section 7.4.4).
pub(crate) const RESERVED_CONSTRAINTS: CodecFinding = CodecFinding::Warning(
  "h265.reserved_constraint_bits",
  "one of a video or sequence parameter set's constraint bits that section 7.4.4 reserves for its profile is not 0",
);
/// A set's `reserved_zero_2bits`, in the places of the sub-layers that it does not have, are not all 0 (section 7.4.4).
pub(crate) const RESERVED_SUB_LAYERS: CodecFinding = CodecFinding::Warning(
  "h265.reserved_sub_layer_bits",
  "a video or sequence parameter set's reserved_zero_2bits, after its sub_layer_level_present_flag, are not all 0",
);
/// A sequence parameter set's `sps_extension_4bits` is not 0 (section 7.4.3.2.1).
pub(crate) const RESERVED_EXTENSIONS: CodecFinding = CodecFinding::Warning(
  "h265.reserved_extension_bits",
  "a sequence parameter set's sps_extension_4bits is not 0; the data that it announces is not read",
);
/// A video parameter set's `vps_max_layers_minus1` or `vps_max_layer_id` is 63 (section 7.4.3.1).
pub(crate) const RESERVED_LAYER_COUNT: CodecFinding = CodecFinding::Warning(
  "h265.reserved_layers",
  "a video parameter set's vps_max_layers_minus1 or vps_max_layer_id is 63, which the specification reserves",
);
/// A video parameter set whose base layer the bitstream does not hold states a bit other than 0 where it may not, or no
/// layer beside the base layer (sections 7.4.3.1 and F.7.4.4).
pub(crate) const EXTERNAL_BASE_LAYER: CodecFinding = CodecFinding::Warning(
  "h265.external_base_layer",
  "a video parameter set whose vps_base_layer_internal_flag is 0 states a profile_tier_level( ) or a vps_sub_layer_ordering_info_present_flag that is not 0, or a vps_max_layers_minus1 of 0",
);
/// A set's `general_tier_flag` is one that its level forbids, so the set gives no tier (section A.4.1).
pub(crate) const TIER: CodecFinding = CodecFinding::Warning(
  "h265.tier",
  "a video or sequence parameter set's general_tier_flag is 1 for a level below 4, or 0 for level 8.5; the set gives no tier",
);
/// What the profile, the tier and the level of a video or sequence parameter set warn of.
pub(crate) const SET_INDICATION: IndicationFindings = IndicationFindings {
  space: PROFILE_SPACE,
  profile: PROFILE,
  compatibility: PROFILE_COMPATIBILITY,
  reserved: RESERVED_CONSTRAINTS,
  level: LEVEL,
  tier: TIER,
};
/// A sequence parameter set's `chroma_format_idc` lies beyond 3, so the set gives no chroma format (section 7.4.3.2.1).
pub(crate) const CHROMA_FORMAT: CodecFinding = CodecFinding::Warning(
  "h265.chroma_format",
  "a sequence parameter set's chroma_format_idc lies beyond 3; the set gives no chroma format",
);
/// A bit depth lies beyond 16, so the set gives none, but luma's where it is monochrome and that one is allowed (section
/// 7.4.3.2.1).
pub(crate) const BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "h265.bit_depth",
  "a sequence parameter set's bit_depth_luma_minus8 or bit_depth_chroma_minus8 lies beyond 8; the set gives no bit depth, but a monochrome one whose luma's is allowed gives that",
);
/// The conformance window leaves no sample, so the set gives no visible size (section 7.4.3.2.1).
pub(crate) const CONFORMANCE_WINDOW: CodecFinding = CodecFinding::Warning(
  "h265.conformance_window",
  "a sequence parameter set's conformance window leaves no sample of the picture; the set gives no visible size",
);
/// The width or the height is 0 or no multiple of `MinCbSizeY`, so the set gives no size (section 7.4.3.2.1).
pub(crate) const PICTURE_SIZE: CodecFinding = CodecFinding::Warning(
  "h265.picture_size",
  "a sequence parameter set's picture width or height is 0 or no multiple of its smallest coding block; the set gives no coded or visible size",
);
/// `aspect_ratio_idc` is one that Table E.1 reserves, or `sar_width` and `sar_height` are not relatively prime, so the
/// set gives no pixel aspect ratio (section E.3.1).
pub(crate) const ASPECT_RATIO: CodecFinding = CodecFinding::Warning(
  "h265.aspect_ratio",
  "a sequence parameter set's aspect_ratio_idc is reserved, or its sar_width and sar_height are not relatively prime; the set gives no pixel aspect ratio",
);
/// `matrix_coeffs` is one that section E.3.1 forbids beside the set's chroma format, bit depths or `colour_primaries`,
/// so the set gives no matrix coefficients.
pub(crate) const MATRIX_COEFFICIENTS: CodecFinding = CodecFinding::Warning(
  "h265.matrix_coefficients",
  "a sequence parameter set's matrix_coeffs is one that section E.3.1 does not allow beside its chroma format, its bit depths or its colour_primaries; the set gives no matrix coefficients",
);
/// A tick or a time scale is 0, or the duration of a sub-layer lies beyond its range, so that it gives no frame rate
/// (sections 7.4.3.1, E.3.1 and E.3.2).
pub(crate) const TIMING: CodecFinding = CodecFinding::Warning(
  "h265.timing",
  "a parameter set's num_units_in_tick or time_scale is 0, or a sub-layer's elemental_duration_in_tc_minus1 lies beyond 2047; such a value gives no frame rate",
);
/// `frame_field_info_present_flag` is 0 beside a `field_seq_flag` of 1 or beside both source scan flags at 1, or
/// `field_seq_flag` is 1 beside a `general_frame_only_constraint_flag` of 1, so the set gives no frame rate (section
/// E.3.1).
pub(crate) const FRAME_FIELD_INFORMATION: CodecFinding = CodecFinding::Warning(
  "h265.frame_field_information",
  "a sequence parameter set's frame_field_info_present_flag or field_seq_flag is one that section E.3.1 does not allow beside its other flags; the set gives no frame rate",
);
/// A SEI NAL unit's messages break their syntax, so that it gives those before the fault alone (section 7.3.5).
pub(crate) const SUPPLEMENTAL_MESSAGE: CodecFinding = CodecFinding::Warning(
  "h265.supplemental_message",
  "a supplemental enhancement information NAL unit does not follow its syntax; it gives the messages before the fault alone",
);
/// The mastering display's `min_display_mastering_luminance` is 50,000 beside a `max_display_mastering_luminance` of
/// 50,000, so the message gives no minimum luminance (section D.3.28).
pub(crate) const MASTERING_DISPLAY_LUMINANCE: CodecFinding = CodecFinding::Warning(
  "h265.mastering_display",
  "the mastering display's max_display_mastering_luminance and min_display_mastering_luminance are both 50000, which section D.3.28 does not allow; the message gives no minimum luminance",
);
/// Two messages of a kind differ, though all that apply to one coded video sequence have the same content (sections
/// D.3.28 and D.3.35).
pub(crate) const MESSAGES_DISAGREE: CodecFinding = CodecFinding::Warning(
  "h265.messages_disagree",
  "the header's mastering display messages, or its content light level messages, do not all have the same content; the first of each kind stands",
);
/// More sets of a kind than the details keep (the maintainer's choice at plan Phase 4, task 9).
pub(crate) const OMITTED_SETS: CodecFinding = CodecFinding::Warning(
  "h265.omitted_parameter_sets",
  "the header holds more parameter sets than the 16 video, 16 sequence and 64 picture parameter sets that the details keep; the details count the others",
);

/// The code of candidates that disagree on a field.
pub(crate) const CANDIDATES_DISAGREE_CODE: &str = "h265.candidates_disagree";
/// The message of candidates that disagree, before the fields that they disagree on.
pub(crate) const CANDIDATES_DISAGREE_MESSAGE: &str =
  "the parameter sets that the first picture could activate disagree, so that they give none of these fields";
/// The code of a header whose sets give no field, since not every candidate, a sequence parameter set, was read and
/// kept.
pub(crate) const CANDIDATES_MISSING_CODE: &str = "h265.candidates_missing";
/// The message of a header whose sets give no field for want of candidates.
pub(crate) const CANDIDATES_MISSING_MESSAGE: &str = "not every sequence parameter set that the first picture could activate was read and kept, so that the parameter sets give no field";
