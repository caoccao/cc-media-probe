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

//! The values of the H.264 reader (ITU-T H.264, sections 7.3.1, 7.4.1, Annex A, Annex B and Annex E; the committed
//! description of ISO/IEC 14496-15, section 2), with the findings of its mapping.

use crate::codecs::CodecFinding;
use crate::codecs::video::constants::RESERVED_CODE_POINT;

/// The bytes that the reader's continuation value is charged at, at least its size on every target (plan section
/// 7.4, "Continuation"): the 32 sequence and 32 picture parameter sets that the walk of a stream's own data keeps,
/// with the walk's place.
pub(crate) const CHARGE: usize = 36_864;
/// The picture parameter set identifiers, 0 to 255 (section 7.4.2.2).
pub(super) const PICTURE_IDENTIFIERS: u32 = 256;

/// The bits of `forbidden_zero_bit`, `nal_ref_idc` and `nal_unit_type` after it in the NAL unit header (section 7.3.1).
pub(super) const UNIT_TYPE_BITS: u32 = 5;
/// The mask of `nal_unit_type` in the header byte.
pub(super) const UNIT_TYPE_MASK: u8 = 0x1f;
/// The mask of `nal_ref_idc` in the header byte, after its shift.
pub(super) const REFERENCE_INDICATION_MASK: u8 = 0x03;
/// The bit of `forbidden_zero_bit` in the header byte.
pub(super) const FORBIDDEN_BIT: u8 = 0x80;
/// `nal_unit_type` of a coded slice of a non-IDR picture (Table 7-1).
pub(super) const NON_IDR_SLICE: u8 = 1;
/// `nal_unit_type` of a coded slice data partition A, which holds the slice header.
pub(super) const PARTITION_A: u8 = 2;
/// `nal_unit_type` of a coded slice of an IDR picture.
pub(super) const IDR_SLICE: u8 = 5;
/// `nal_unit_type` of a sequence parameter set.
pub(super) const SEQUENCE_PARAMETER_SET: u8 = 7;
/// `nal_unit_type` of a picture parameter set.
pub(super) const PICTURE_PARAMETER_SET: u8 = 8;
/// `nal_unit_type` of a sequence parameter set extension.
pub(super) const SEQUENCE_PARAMETER_SET_EXTENSION: u8 = 13;
/// The VCL NAL unit types of a primary coded picture's first slice that the walk ends at: 1, 2 and 5 (section
/// 7.4.1.2.3), whose slice header names the picture parameter set.
pub(super) const FIRST_SLICE_TYPES: [u8; 3] = [NON_IDR_SLICE, PARTITION_A, IDR_SLICE];
/// The zero bytes of a start code prefix, `0x000001`, before its 1 (section B.1.1).
pub(super) const PREFIX_ZEROS: u8 = 2;
/// The last byte of a start code prefix.
pub(super) const PREFIX_ONE: u8 = 1;
/// The byte that may not follow two zero bytes within a NAL unit, `0x000002` (section 7.4.1).
pub(super) const FORBIDDEN_AFTER_ZEROS: u8 = 2;
/// The zero bytes of `0x000000`, which ends a NAL unit, after which only `trailing_zero_8bits` come before the next
/// start code prefix (sections 7.4.1, B.1.1 and B.2).
pub(super) const UNIT_END_ZEROS: u8 = 3;
/// `emulation_prevention_three_byte`, after two zero bytes within a NAL unit (section 7.4.1).
pub(super) const EMULATION_PREVENTION: u8 = 3;
/// The largest byte that may follow `0x000003` within a NAL unit, `0x00000303` (section 7.4.1).
pub(super) const LARGEST_ESCAPED_BYTE: u8 = 3;

/// `lastScale` and `nextScale` before a scaling list's first `delta_scale` (section 7.3.2.1.1.1).
pub(super) const SCALING_START: i64 = 8;
/// The modulus of `nextScale` (section 7.3.2.1.1.1).
pub(super) const SCALING_MODULUS: i64 = 256;
/// The entries of a scaling list of 4 by 4 blocks.
pub(super) const SMALL_LIST: usize = 16;
/// The entries of a scaling list of 8 by 8 blocks.
pub(super) const LARGE_LIST: usize = 64;
/// The scaling lists of 4 by 4 blocks, before those of 8 by 8 blocks.
pub(super) const SMALL_LISTS: u32 = 6;

/// The bytes of the record's fixed fields, from `configurationVersion` to `numOfSequenceParameterSets`.
pub(super) const RECORD_FIXED_BYTES: usize = 6;
/// The bytes of each parameter set's length in the record.
pub(super) const RECORD_LENGTH_BYTES: usize = 2;
/// The bytes of `numOfPictureParameterSets`, after the record's sequence parameter sets.
pub(super) const PICTURE_COUNT_BYTES: usize = 1;
/// The bytes of a NAL unit's header (section 7.3.1).
pub(super) const UNIT_HEADER_BYTES: usize = 1;
/// The fewest bits of `seq_parameter_set_extension_rbsp()` before its stop bit: `seq_parameter_set_id` and
/// `aux_format_idc`, one bit each at their fewest, then `additional_extension_flag` (sections 7.3.2.1.2 and 9.1).
pub(super) const FEWEST_EXTENSION_BITS: u64 = 3;
/// The `lengthSizeMinusOne` that the record forbids, 2: the length sizes are 1, 2 and 4 bytes.
pub(super) const FORBIDDEN_LENGTH_SIZE: u8 = 2;
/// The value of a run of six reserved bits that the record sets to ones.
pub(super) const SIX_ONES: u8 = 0x3f;
/// The value of a run of five reserved bits that the record sets to ones.
pub(super) const FIVE_ONES: u8 = 0x1f;
/// The value of a run of three reserved bits that the record sets to ones.
pub(super) const THREE_ONES: u8 = 0x07;

/// `chroma_format_idc` 0, monochrome (Table 6-1).
pub(super) const MONOCHROME: u32 = 0;
/// `chroma_format_idc` 1, 4:2:0, which a set that does not read it takes (section 7.4.2.1.1).
pub(super) const FOUR_TWO_ZERO: u32 = 1;
/// `chroma_format_idc` 2, 4:2:2.
pub(super) const FOUR_TWO_TWO: u32 = 2;
/// The largest `bit_depth_luma_minus8` and `bit_depth_chroma_minus8`, 6 (section 7.4.2.1.1).
pub(super) const LARGEST_DEPTH_MINUS_EIGHT: u32 = 6;
/// The bit depth that `bit_depth_luma_minus8` and `bit_depth_chroma_minus8` add to, and of a set that reads neither.
pub(super) const EIGHT_BITS: u32 = 8;
/// The fields of a frame, by which a map unit of a field-coded sequence counts twice (equation 7-18).
pub(super) const FIELDS_PER_FRAME: u64 = 2;
/// `SubWidthC` of 4:2:0 and 4:2:2, and `SubHeightC` of 4:2:0 (Table 6-1).
pub(super) const SUBSAMPLING: u64 = 2;
/// The samples of a macroblock's side (section 6.3).
pub(super) const MACROBLOCK_SIDE: u64 = 16;
/// The sample aspect ratios of `aspect_ratio_idc` 1 to 16, width then height (Table E-1).
pub(super) const SAMPLE_ASPECT_RATIOS: [(u64, u64); 16] = [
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
/// The clock ticks of a frame where `fixed_frame_rate_flag` is 1 and `pic_struct_present_flag` is 0 (section E.2.1,
/// Table E-6).
pub(super) const TICKS_PER_FRAME: u64 = 2;

/// `constraint_set1_flag` in the constraint byte of the details, whose bit 7 holds `constraint_set0_flag`.
pub(super) const CONSTRAINT_SET_1: u8 = 0x40;
/// `constraint_set3_flag` in the constraint byte.
pub(super) const CONSTRAINT_SET_3: u8 = 0x10;
/// `constraint_set4_flag` in the constraint byte.
pub(super) const CONSTRAINT_SET_4: u8 = 0x08;
/// `constraint_set5_flag` in the constraint byte.
pub(super) const CONSTRAINT_SET_5: u8 = 0x04;
/// The profiles of ITU-T H.264, each with the constraint set flags that it needs and its name, the most specific of a
/// `profile_idc` first (sections A.2, F.6.1, G.6.1, H.6.1 and I.6.1).
pub(super) const PROFILES: [(u8, u8, &str); 26] = [
  (66, CONSTRAINT_SET_1, "Constrained Baseline"),
  (66, 0, "Baseline"),
  (77, 0, "Main"),
  (88, 0, "Extended"),
  (100, CONSTRAINT_SET_4 | CONSTRAINT_SET_5, "Constrained High"),
  (100, CONSTRAINT_SET_4, "Progressive High"),
  (100, 0, "High"),
  (110, CONSTRAINT_SET_3, "High 10 Intra"),
  (110, CONSTRAINT_SET_4, "Progressive High 10"),
  (110, 0, "High 10"),
  (122, CONSTRAINT_SET_3, "High 4:2:2 Intra"),
  (122, 0, "High 4:2:2"),
  (244, CONSTRAINT_SET_3, "High 4:4:4 Intra"),
  (244, 0, "High 4:4:4 Predictive"),
  (44, 0, "CAVLC 4:4:4 Intra"),
  (83, CONSTRAINT_SET_5, "Scalable Constrained Baseline"),
  (83, 0, "Scalable Baseline"),
  (86, CONSTRAINT_SET_3, "Scalable High Intra"),
  (86, CONSTRAINT_SET_5, "Scalable Constrained High"),
  (86, 0, "Scalable High"),
  (118, 0, "Multiview High"),
  (128, 0, "Stereo High"),
  (134, 0, "MFC High"),
  (135, 0, "MFC Depth High"),
  (138, 0, "Multiview Depth High"),
  (139, 0, "Enhanced Multiview Depth High"),
];
/// The profiles whose `level_idc` 11 with `constraint_set3_flag` names level 1b, and whose `level_idc` 9 names none
/// (section A.3.1).
pub(super) const ELEVEN_FOR_ONE_B: [u8; 3] = [66, 77, 88];
/// `level_idc` 11, level 1.1, or level 1b for the profiles of `ELEVEN_FOR_ONE_B` with `constraint_set3_flag`.
pub(super) const LEVEL_ELEVEN: u8 = 11;
/// `level_idc` 9, level 1b for every other profile (sections A.3.2, F.6.2, G.6.2, H.6.2 and I.6.2).
pub(super) const LEVEL_NINE: u8 = 9;
/// The name of level 1b.
pub(super) const ONE_B: &str = "1b";
/// The levels of Table A-1, each `level_idc` with its name.
pub(super) const LEVELS: [(u8, &str); 19] = [
  (10, "1"),
  (11, "1.1"),
  (12, "1.2"),
  (13, "1.3"),
  (20, "2"),
  (21, "2.1"),
  (22, "2.2"),
  (30, "3"),
  (31, "3.1"),
  (32, "3.2"),
  (40, "4"),
  (41, "4.1"),
  (42, "4.2"),
  (50, "5"),
  (51, "5.1"),
  (52, "5.2"),
  (60, "6"),
  (61, "6.1"),
  (62, "6.2"),
];
/// The sample entry codes whose codecs parameter takes the set's three bytes in hexadecimal (RFC 6381 section 3.3).
pub(crate) const CODEC_STRING_ENTRIES: [&str; 4] = ["avc1", "avc2", "avc3", "avc4"];

/// The record's reserved bits are not all ones (`iso-iec-14496-15.md` section 2).
pub(super) const RECORD_RESERVED: CodecFinding = CodecFinding::Warning(
  "h264_configuration.reserved_bits",
  "the configuration record's reserved bits are not all ones",
);
/// `lengthSizeMinusOne` is 2, which the record does not allow.
pub(super) const RECORD_LENGTH_SIZE: CodecFinding = CodecFinding::Warning(
  "h264_configuration.length_size",
  "the configuration record's lengthSizeMinusOne is 2, which states no length size of 1, 2 or 4 bytes",
);
/// Bytes after the record were passed over unread (the maintainer's choice at plan Phase 4, task 8).
pub(super) const RECORD_UNREAD_BYTES: CodecFinding = CodecFinding::Warning(
  "h264_configuration.unread_bytes",
  "bytes after the configuration record were passed over unread; the details give their count",
);
/// A parameter set's `nal_ref_idc` is 0 (section 7.4.1).
pub(super) const REFERENCE_INDICATION: CodecFinding = CodecFinding::Warning(
  "h264.reference_indication",
  "a parameter set's nal_ref_idc is 0, which section 7.4.1 does not allow",
);
/// `reserved_zero_2bits` is not 0 (section 7.4.2.1.1).
pub(super) const RESERVED_ZERO_BITS: CodecFinding = CodecFinding::Warning(
  "h264.reserved_zero_bits",
  "a sequence parameter set's reserved_zero_2bits is not 0",
);
/// An identifier lies beyond its range (sections 7.4.2.1.1 and 7.4.2.2).
pub(super) const IDENTIFIER: CodecFinding = CodecFinding::Warning(
  "h264.identifier",
  "a parameter set identifier lies beyond its range, 0 to 31 for a sequence and 0 to 255 for a picture parameter set",
);
/// `chroma_format_idc` lies beyond 3, so no chroma format is given (section 7.4.2.1.1).
pub(super) const CHROMA_FORMAT: CodecFinding = CodecFinding::Warning(
  "h264.chroma_format",
  "chroma_format_idc lies beyond 3; the chroma format is not given",
);
/// A bit depth lies beyond 14, so no bit depth is given (section 7.4.2.1.1).
pub(super) const BIT_DEPTH: CodecFinding = CodecFinding::Warning(
  "h264.bit_depth",
  "bit_depth_luma_minus8 or bit_depth_chroma_minus8 lies beyond 6; the bit depth is not given",
);
/// The cropping offsets leave no visible picture, so no visible size is given (section 7.4.2.1.1).
pub(super) const CROPPING: CodecFinding = CodecFinding::Warning(
  "h264.cropping",
  "the frame cropping offsets leave no visible picture; the visible size is not given",
);
/// `aspect_ratio_idc` is reserved, 17 to 254, so no pixel aspect ratio is given (Table E-1).
pub(super) const ASPECT_RATIO: CodecFinding = CodecFinding::Warning(
  "h264.aspect_ratio",
  "aspect_ratio_idc is reserved; the pixel aspect ratio is not given",
);
/// `num_units_in_tick` or `time_scale` is 0, so no frame rate is given (section E.2.1).
pub(super) const TIMING: CodecFinding = CodecFinding::Warning(
  "h264.timing",
  "num_units_in_tick or time_scale is 0, which section E.2.1 does not allow; the frame rate is not given",
);
/// `level_idc` names no level of Table A-1 for its profile (section A.3).
pub(super) const LEVEL: CodecFinding = CodecFinding::Warning(
  "h264.level",
  "level_idc names no level of Table A-1 for the set's profile",
);
/// The walk of the stream's own data kept 32 sets of a kind and counted the others (the maintainer's choice at plan
/// Phase 4, task 8).
pub(super) const OMITTED_SETS: CodecFinding = CodecFinding::Warning(
  "h264.omitted_parameter_sets",
  "more than 32 parameter sets of one kind were read; the details count those after the first 32",
);
/// A byte stream's slices before its first sequence parameter set were passed over (the maintainer's choice at plan
/// Phase 4, task 8).
pub(super) const SLICES_PASSED_OVER: CodecFinding = CodecFinding::Warning(
  "h264.slices_passed_over",
  "coded slices before the byte stream's first sequence parameter set were passed over; the details count them",
);
/// The warnings that a parameter set's values give, each once, in the order that the findings list them: those of
/// sections 7.4.1, 7.4.2.1.1 and 7.4.2.2, then those of the fields that a sequence parameter set gives, from its level
/// to its frame rate (field guide section 5.1).
pub(super) const SET_WARNINGS: [CodecFinding; 10] = [
  REFERENCE_INDICATION,
  RESERVED_ZERO_BITS,
  IDENTIFIER,
  LEVEL,
  CHROMA_FORMAT,
  CROPPING,
  ASPECT_RATIO,
  BIT_DEPTH,
  RESERVED_CODE_POINT,
  TIMING,
];
