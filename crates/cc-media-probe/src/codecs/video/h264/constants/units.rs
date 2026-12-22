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
//! description of ISO/IEC 14496-15, section 2) other than those of SEI messages.

use crate::utilities::{Crc32Parameters, EBML_CRC};

/// The bytes that the reader's continuation value is charged at, at least its size on every target with the room of the
/// sets that it keeps outside itself (plan section 7.4, "Continuation"; `storage`): the 32 sequence and 32 picture
/// parameter sets that the walk of a stream's own data keeps, the 8 KiB pool of their RBSPs, the 8 KiB of the set that
/// stands for an activated set that the walk holds no bytes of (the maintainer's choice at the review of revision 239
/// of plan Phase 4, task 8), what the walk read of the first picture's activation, and the walk's place.
pub(crate) const CHARGE: usize = 53_248;
/// The picture parameter set identifiers, 0 to 255 (section 7.4.2.2).
pub(crate) const PICTURE_IDENTIFIERS: u32 = 256;
/// The words of 64 bits that hold one bit for each picture parameter set identifier.
pub(crate) const IDENTIFIER_WORDS: usize = 4;

/// The bits of `forbidden_zero_bit`, `nal_ref_idc` and `nal_unit_type` after it in the NAL unit header (section 7.3.1).
pub(crate) const UNIT_TYPE_BITS: u32 = 5;
/// The mask of `nal_unit_type` in the header byte.
pub(crate) const UNIT_TYPE_MASK: u8 = 0x1f;
/// The mask of `nal_ref_idc` in the header byte, after its shift.
pub(crate) const REFERENCE_INDICATION_MASK: u8 = 0x03;
/// The bit of `forbidden_zero_bit` in the header byte.
pub(crate) const FORBIDDEN_BIT: u8 = 0x80;
/// `nal_unit_type` of a coded slice of a non-IDR picture (Table 7-1).
pub(crate) const NON_IDR_SLICE: u8 = 1;
/// `nal_unit_type` of a coded slice data partition A, which holds the slice header.
pub(crate) const PARTITION_A: u8 = 2;
/// `nal_unit_type` of a coded slice of an IDR picture.
pub(crate) const IDR_SLICE: u8 = 5;
/// `nal_unit_type` of supplemental enhancement information.
pub(crate) const SUPPLEMENTAL_ENHANCEMENT_INFORMATION: u8 = 6;
/// `nal_unit_type` of a sequence parameter set.
pub(crate) const SEQUENCE_PARAMETER_SET: u8 = 7;
/// `nal_unit_type` of a picture parameter set.
pub(crate) const PICTURE_PARAMETER_SET: u8 = 8;
/// `nal_unit_type` of an access unit delimiter.
pub(crate) const ACCESS_UNIT_DELIMITER: u8 = 9;
/// `nal_unit_type` of the end of a sequence.
pub(crate) const END_OF_SEQUENCE: u8 = 10;
/// `nal_unit_type` of the end of a stream.
pub(crate) const END_OF_STREAM: u8 = 11;
/// `nal_unit_type` of filler data.
pub(crate) const FILLER_DATA: u8 = 12;
/// `nal_unit_type` of a sequence parameter set extension.
pub(crate) const SEQUENCE_PARAMETER_SET_EXTENSION: u8 = 13;
/// `nal_unit_type` of a subset sequence parameter set.
pub(crate) const SUBSET_SEQUENCE_PARAMETER_SET: u8 = 15;
/// The `nal_unit_type` values whose `nal_ref_idc` is not 0: the parameter sets, their extension, the subset sequence
/// parameter set and a slice of an IDR picture (section 7.4.1).
pub(crate) const REFERENCED_UNIT_TYPES: [u8; 5] = [
  IDR_SLICE,
  SEQUENCE_PARAMETER_SET,
  PICTURE_PARAMETER_SET,
  SEQUENCE_PARAMETER_SET_EXTENSION,
  SUBSET_SEQUENCE_PARAMETER_SET,
];
/// The `nal_unit_type` values whose `nal_ref_idc` is 0: SEI, the access unit delimiter, the ends of a sequence and of a
/// stream, and filler data (section 7.4.1).
pub(crate) const UNREFERENCED_UNIT_TYPES: [u8; 5] = [
  SUPPLEMENTAL_ENHANCEMENT_INFORMATION,
  ACCESS_UNIT_DELIMITER,
  END_OF_SEQUENCE,
  END_OF_STREAM,
  FILLER_DATA,
];
/// The VCL NAL unit types of a primary coded picture's first slice that the walk ends at: 1, 2 and 5 (section
/// 7.4.1.2.3), whose slice header names the picture parameter set.
pub(crate) const FIRST_SLICE_TYPES: [u8; 3] = [NON_IDR_SLICE, PARTITION_A, IDR_SLICE];
/// `nal_unit_type` 0, unspecified (Table 7-1).
pub(crate) const UNSPECIFIED_UNIT: u8 = 0;
/// `nal_unit_type` of a coded slice data partition B.
pub(crate) const PARTITION_B: u8 = 3;
/// `nal_unit_type` of a coded slice data partition C.
pub(crate) const PARTITION_C: u8 = 4;
/// `nal_unit_type` of a coded slice of an auxiliary coded picture without partitioning.
pub(crate) const AUXILIARY_SLICE: u8 = 19;
/// The `nal_unit_type` values that section 7.4.1.2.3 places after the first VCL NAL unit of the primary coded picture
/// of their access unit: the slice data partitions B and C, after the partition A of their slice, a slice of an
/// auxiliary coded picture and the ends of a sequence and of the stream, after the primary coded picture, and filler
/// data and type 0, which do not precede that unit.
pub(crate) const AFTER_PRIMARY_TYPES: [u8; 7] = [
  UNSPECIFIED_UNIT,
  PARTITION_B,
  PARTITION_C,
  END_OF_SEQUENCE,
  END_OF_STREAM,
  FILLER_DATA,
  AUXILIARY_SLICE,
];
/// The `nal_unit_type` values of the ends of a sequence and of the stream, which follow the primary coded picture of
/// their access unit, after which no unit of that picture comes (sections 7.4.1.2.2 and 7.4.1.2.3).
pub(crate) const ENDING_TYPES: [u8; 2] = [END_OF_SEQUENCE, END_OF_STREAM];
/// `nal_unit_type` 20 to 31, which do not precede the first VCL NAL unit of the primary coded picture of their access
/// unit either (section 7.4.1.2.3).
pub(crate) const AFTER_PRIMARY_RANGE: std::ops::RangeInclusive<u8> = 20..=31;
/// `nal_unit_type` 14 to 18, the first of which after the last VCL NAL unit of a primary coded picture starts another
/// access unit, as an access unit delimiter, a parameter set or an SEI NAL unit does (section 7.4.1.2.3).
pub(crate) const ACCESS_UNIT_STARTS: std::ops::RangeInclusive<u8> = 14..=18;
/// The `nal_unit_type` values that Table 7-1 classes VCL in Annexes F to I alone: 20 to 23, the coded slice extensions
/// and the types reserved beside them in Annexes H and I, which section 7.4.1.2.3 places after the first VCL NAL unit
/// of the primary coded picture, so that a coded slice after one begins another access unit's picture.
pub(crate) const EXTENSION_UNIT_TYPES: std::ops::RangeInclusive<u8> = 20..=23;
/// The `nal_unit_type` values that Table 7-1 classes VCL in Annex A or in Annexes F to I: 1 to 5, the coded slices and
/// slice data partitions, and 20 to 23, the coded slice extensions and the types reserved beside them in Annexes H and
/// I, of which a primary coded picture is made.
pub(crate) const PICTURE_UNIT_TYPES: [std::ops::RangeInclusive<u8>; 2] = [1..=5, EXTENSION_UNIT_TYPES];
/// The zero bytes of a start code prefix, `0x000001`, before its 1 (section B.1.1).
pub(crate) const PREFIX_ZEROS: u8 = 2;
/// The last byte of a start code prefix.
pub(crate) const PREFIX_ONE: u8 = 1;
/// The byte that may not follow two zero bytes within a NAL unit, `0x000002` (section 7.4.1).
pub(crate) const FORBIDDEN_AFTER_ZEROS: u8 = 2;
/// The zero bytes of `0x000000`, which ends a NAL unit, after which only `trailing_zero_8bits` come before the next
/// start code prefix (sections 7.4.1, B.1.1 and B.2).
pub(crate) const UNIT_END_ZEROS: u8 = 3;
/// `emulation_prevention_three_byte`, after two zero bytes within a NAL unit (section 7.4.1).
pub(crate) const EMULATION_PREVENTION: u8 = 3;
/// The largest byte that may follow `0x000003` within a NAL unit, `0x00000303` (section 7.4.1).
pub(crate) const LARGEST_ESCAPED_BYTE: u8 = 3;

/// The fewest bytes of a coded slice's NAL unit that hold the first three fields of its header, of one bit each at
/// their fewest, before the stop bit of a unit that ends there: its header and one byte (sections 7.3.3 and 9.1).
pub(crate) const FEWEST_SLICE_BYTES: usize = 2;
/// The Exp-Golomb codes of a slice header that the walk reads: `first_mb_in_slice`, `slice_type` and
/// `pic_parameter_set_id` (section 7.3.3).
pub(crate) const SLICE_FIELDS: u8 = 3;
/// The place of `first_mb_in_slice` among the codes that the walk reads, the first (section 7.3.3).
pub(crate) const FIRST_MACROBLOCK_PLACE: u8 = 1;
/// The place of `slice_type` among the codes that the walk reads, the second (section 7.3.3).
pub(crate) const SLICE_TYPE_PLACE: u8 = 2;
/// The zero bits that the byte after an emulation prevention byte starts with, a byte of 0x00 to 0x03 (section 7.4.1).
pub(crate) const ESCAPED_ZERO_BITS: u8 = 6;
/// The largest `slice_type`, of an SI slice (Table 7-6).
pub(crate) const LARGEST_SLICE_TYPE: u32 = 9;
/// The `slice_type` values of I and SI slices, the only slices of an IDR picture and of a sequence whose
/// `max_num_ref_frames` is 0 (section 7.4.3).
pub(crate) const INTRA_SLICE_TYPES: [u32; 4] = [2, 4, 7, 9];
/// The bytes of the pool that holds the RBSP of each sequence parameter set kept of the stream's own data, for the
/// comparison of the activated set's content (`api.md` section 11.5; the maintainer's choice at plan Phase 4, task 8,
/// part 8b).
pub(crate) const CONTENT_POOL_BYTES: usize = 8_192;
/// The CRC that the stand-in of an activated set takes of all of its RBSP, beyond the bytes that it keeps, that of RFC
/// 2083 section 3.4, which EBML's CRC-32 elements carry: a CRC only shows two RBSPs different, so that any CRC would do
/// (the maintainer's choices at the reviews of revisions 237 and 239 of plan Phase 4, task 8).
pub(crate) static CONTENT_CRC: &Crc32Parameters = &EBML_CRC;

/// `lastScale` and `nextScale` before a scaling list's first `delta_scale` (section 7.3.2.1.1.1).
pub(crate) const SCALING_START: i64 = 8;
/// The modulus of `nextScale` (section 7.3.2.1.1.1).
pub(crate) const SCALING_MODULUS: i64 = 256;
/// The entries of a scaling list of 4 by 4 blocks.
pub(crate) const SMALL_LIST: usize = 16;
/// The entries of a scaling list of 8 by 8 blocks.
pub(crate) const LARGE_LIST: usize = 64;
/// The scaling lists of 4 by 4 blocks, before those of 8 by 8 blocks.
pub(crate) const SMALL_LISTS: u32 = 6;

/// The bytes of the record's fixed fields, from `configurationVersion` to `numOfSequenceParameterSets`.
pub(crate) const RECORD_FIXED_BYTES: usize = 6;
/// The bytes of each parameter set's length in the record.
pub(crate) const RECORD_LENGTH_BYTES: usize = 2;
/// The bytes of `numOfPictureParameterSets`, after the record's sequence parameter sets.
pub(crate) const PICTURE_COUNT_BYTES: usize = 1;
/// The bytes of a NAL unit's header (section 7.3.1).
pub(crate) const UNIT_HEADER_BYTES: usize = 1;
/// The bits of a sequence parameter set before `seq_parameter_set_id`: `profile_idc`, the constraint flags with
/// `reserved_zero_2bits`, and `level_idc`, of 8 bits each (section 7.3.2.1.1).
pub(crate) const BITS_BEFORE_SEQUENCE_IDENTIFIER: u32 = 24;
/// The fewest bits of `seq_parameter_set_extension_rbsp()` before its stop bit: `seq_parameter_set_id` and
/// `aux_format_idc`, one bit each at their fewest, then `additional_extension_flag` (sections 7.3.2.1.2 and 9.1).
pub(crate) const FEWEST_EXTENSION_BITS: u64 = 3;
/// The `lengthSizeMinusOne` that the record forbids, 2: the length sizes are 1, 2 and 4 bytes.
pub(crate) const FORBIDDEN_LENGTH_SIZE: u8 = 2;
/// The value of a run of six reserved bits that the record sets to ones.
pub(crate) const SIX_ONES: u8 = 0x3f;
/// The value of a run of five reserved bits that the record sets to ones.
pub(crate) const FIVE_ONES: u8 = 0x1f;
/// The value of a run of three reserved bits that the record sets to ones.
pub(crate) const THREE_ONES: u8 = 0x07;

/// `chroma_format_idc` 0, monochrome (Table 6-1).
pub(crate) const MONOCHROME: u32 = 0;
/// `chroma_format_idc` 1, 4:2:0, which a set that does not read it takes (section 7.4.2.1.1).
pub(crate) const FOUR_TWO_ZERO: u32 = 1;
/// `chroma_format_idc` 2, 4:2:2.
pub(crate) const FOUR_TWO_TWO: u32 = 2;
/// The largest `bit_depth_luma_minus8` and `bit_depth_chroma_minus8`, 6 (section 7.4.2.1.1).
pub(crate) const LARGEST_DEPTH_MINUS_EIGHT: u32 = 6;
/// The bit depth that `bit_depth_luma_minus8` and `bit_depth_chroma_minus8` add to, and of a set that reads neither.
pub(crate) const EIGHT_BITS: u32 = 8;
/// The fields of a frame, by which a map unit of a field-coded sequence counts twice (equation 7-18).
pub(crate) const FIELDS_PER_FRAME: u64 = 2;
/// `SubWidthC` of 4:2:0 and 4:2:2, and `SubHeightC` of 4:2:0 (Table 6-1).
pub(crate) const SUBSAMPLING: u64 = 2;
/// The samples of a macroblock's side (section 6.3).
pub(crate) const MACROBLOCK_SIDE: u64 = 16;
/// The sample aspect ratios of `aspect_ratio_idc` 1 to 16, width then height (Table E-1).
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
/// The clock ticks of a frame where `fixed_frame_rate_flag` is 1 and `pic_struct_present_flag` is 0 (section E.2.1,
/// Table E-6).
pub(crate) const TICKS_PER_FRAME: u64 = 2;

/// `constraint_set1_flag` in the constraint byte of the details, whose bit 7 holds `constraint_set0_flag`.
pub(crate) const CONSTRAINT_SET_1: u8 = 0x40;
/// `constraint_set3_flag` in the constraint byte.
pub(crate) const CONSTRAINT_SET_3: u8 = 0x10;
/// `constraint_set4_flag` in the constraint byte.
pub(crate) const CONSTRAINT_SET_4: u8 = 0x08;
/// `constraint_set5_flag` in the constraint byte.
pub(crate) const CONSTRAINT_SET_5: u8 = 0x04;
/// The profiles of ITU-T H.264, each with the constraint set flags that it needs and its name, the most specific of a
/// `profile_idc` first (sections A.2, F.6.1, G.6.1, H.6.1 and I.6.1).
pub(crate) const PROFILES: [(u8, u8, &str); 26] = [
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
pub(crate) const ELEVEN_FOR_ONE_B: [u8; 3] = [66, 77, 88];
/// `level_idc` 11, level 1.1, or level 1b for the profiles of `ELEVEN_FOR_ONE_B` with `constraint_set3_flag`.
pub(crate) const LEVEL_ELEVEN: u8 = 11;
/// `level_idc` 9, level 1b for every other profile (sections A.3.2, F.6.2, G.6.2, H.6.2 and I.6.2).
pub(crate) const LEVEL_NINE: u8 = 9;
/// The name of level 1b.
pub(crate) const ONE_B: &str = "1b";
/// The levels of Table A-1, each `level_idc` with its name.
pub(crate) const LEVELS: [(u8, &str); 19] = [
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
