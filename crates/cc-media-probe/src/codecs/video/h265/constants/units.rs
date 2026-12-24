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

//! The numbers of the H.265 reader and of its mapping (ITU-T H.265, sections 7.3.1.2, 7.3.2.11, 7.3.4 to 7.3.7,
//! 7.4.2.2, 7.4.2.4.4, A.4.1, D.3.28 and E.3; the committed description of ISO/IEC 14496-15, section 3).

use std::ops::RangeInclusive;

/// The bytes that the reader's continuation value is charged at, at least its size on every target with the room of the
/// sets that it keeps outside itself (plan section 7.4, "Continuation"; `storage`): the 16 video, 16 sequence and 64
/// picture parameter sets that the walk of a stream's own data keeps, and the walk's place.
pub(crate) const CHARGE: usize = 16_384;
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
/// The `nal_unit_type` values of the coded slice segments that this version of the specification defines: 0 to 9, of
/// `TRAIL_N` to `RASL_R`, and 16 to 21, of `BLA_W_LP` to `CRA_NUT` (Table 7-1). Decoders remove the units of the VCL
/// types that it reserves, 10 to 15 and 22 to 31 (section 7.4.2.2).
pub(crate) const SLICE_TYPES: [RangeInclusive<u8>; 2] = [0..=9, 16..=21];
/// The `nal_unit_type` values that Table 7-1 classes VCL: 0 to 31.
pub(crate) const CODED_TYPES: RangeInclusive<u8> = 0..=31;
/// The `nal_unit_type` values of an IRAP picture, `BLA_W_LP` to `RSV_IRAP_VCL23`, whose slice segment header holds
/// `no_output_of_prior_pics_flag` (section 7.3.6.1) and whose `TemporalId` is 0 (section 7.4.2.2).
pub(crate) const RANDOM_ACCESS_TYPES: RangeInclusive<u8> = 16..=23;
/// The `nal_unit_type` values of a TSA picture, whose `TemporalId` is not 0 (section 7.4.2.2).
pub(crate) const SUB_LAYER_ACCESS_TYPES: RangeInclusive<u8> = 2..=3;
/// The `nal_unit_type` values of an STSA picture, whose `TemporalId` is not 0 in the base layer (section 7.4.2.2).
pub(crate) const STEP_WISE_ACCESS_TYPES: RangeInclusive<u8> = 4..=5;
/// The `nal_unit_type` values that a picture above the lowest sub-layer has where its sequence parameter set's
/// `sps_temporal_id_nesting_flag` is 1: those of a TSA picture, and of a RADL and a RASL one (section 7.4.2.2).
pub(crate) const NESTED_TYPES: [RangeInclusive<u8>; 2] = [SUB_LAYER_ACCESS_TYPES, 6..=9];
/// `nal_unit_type` of an access unit delimiter, `AUD_NUT`.
pub(crate) const ACCESS_UNIT_DELIMITER: u8 = 35;
/// `nal_unit_type` of the end of a sequence, `EOS_NUT`.
pub(crate) const END_OF_SEQUENCE: u8 = 36;
/// `nal_unit_type` of the end of the bitstream, `EOB_NUT`.
pub(crate) const END_OF_BITSTREAM: u8 = 37;
/// `nal_unit_type` of filler data, `FD_NUT`.
pub(crate) const FILLER_DATA: u8 = 38;
/// The `nal_unit_type` values that do not precede the first VCL NAL unit of their access unit: the two ends, which are
/// its last units, filler data and a suffix SEI NAL unit, and the reserved and unspecified types beside them (section
/// 7.4.2.4.4).
pub(crate) const AFTER_PICTURE_TYPES: [RangeInclusive<u8>; 4] = [36..=38, 40..=40, 45..=47, 56..=63];
/// The fields of a slice segment header that the walk reads: `first_slice_segment_in_pic_flag`,
/// `no_output_of_prior_pics_flag` and `slice_pic_parameter_set_id` (section 7.3.6.1).
pub(crate) const SLICE_FIELDS: u8 = 3;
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
