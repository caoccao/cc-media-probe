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

//! The constants of the video rules, each with the section of its source.

/// The start code prefix of a byte stream (ITU-T H.264, annex B.1.1).
pub(crate) const START_CODE: &[u8] = &[0x00, 0x00, 0x01];
/// The zero bytes of the start code prefix.
pub(crate) const START_CODE_ZEROS: usize = 2;
/// The third byte of 0x000002, which no NAL unit holds at a byte-aligned position (ITU-T H.264, section 7.4.1; H.265
/// and H.266, section 7.4.2).
pub(crate) const FORBIDDEN_THIRD_BYTE: u8 = 2;
/// The third byte of 0x000003, `emulation_prevention_three_byte` after two zero bytes, which only a byte of at most
/// 0x03 may follow inside a NAL unit (ITU-T H.264, section 7.4.1; H.265 and H.266, section 7.4.2).
pub(crate) const EMULATION_PREVENTION_BYTE: u8 = 3;
/// 0x000003, which the byte after it decides inside a NAL unit, and which may end one (ITU-T H.264, section 7.4.1;
/// H.265 and H.266, section 7.4.2).
pub(crate) const EMULATION_PREVENTION: &[u8] = &[0x00, 0x00, EMULATION_PREVENTION_BYTE];
/// The units of a full run of NAL units, a choice of the proposal.
pub(crate) const NETWORK_ABSTRACTION_UNIT_RUN: usize = 3;
/// The bytes of an H.265 or H.266 NAL unit header.
pub(crate) const TWO_BYTE_HEADER: usize = 2;
/// The bits of `nuh_temporal_id_plus1`.
pub(crate) const TEMPORAL_BITS: u32 = 3;

/// The bits of `nal_ref_idc` (H.264, section 7.3.1).
pub(crate) const AVC_REFERENCE_BITS: u32 = 2;
/// The bits of `nal_unit_type`.
pub(crate) const AVC_TYPE_BITS: u32 = 5;
/// The unspecified and reserved types (table 7-1).
pub(crate) const AVC_INVALID_TYPES: &[u32] = &[0, 17, 18, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
/// The types whose `nal_ref_idc` is not 0 (section 7.4.1).
pub(crate) const AVC_NONZERO_REFERENCE_TYPES: &[u32] = &[5, 7, 8, 13, 15];
/// The types whose `nal_ref_idc` is 0.
pub(crate) const AVC_ZERO_REFERENCE_TYPES: &[u32] = &[6, 9, 10, 11, 12];
/// The coded slices: the slices and data partitions of the primary pictures, the slices of an auxiliary picture and
/// the coded slice extensions (table 7-1), none of which precedes the first sequence parameter set (the second review
/// of the proposal, which read a slice extension before it identified).
pub(crate) const AVC_SLICE_TYPES: &[u32] = &[1, 2, 3, 4, 5, 19, 20, 21];
/// The types whose header has an extension after its first byte (section 7.3.1).
pub(crate) const AVC_EXTENDED_TYPES: &[u32] = &[14, 20, 21];
/// The type whose extension may be the 3D-AVC one, which `avc_3d_extension_flag` chooses.
pub(crate) const AVC_DEPTH_TYPE: u32 = 21;
/// The bytes of the SVC and MVC extensions, `nalUnitHeaderBytes += 3`.
pub(crate) const AVC_EXTENSION_LENGTH: usize = 3;
/// The bytes of the 3D-AVC extension, `nalUnitHeaderBytes += 2`.
pub(crate) const AVC_DEPTH_EXTENSION_LENGTH: usize = 2;
/// The bytes of the longest header: its first byte and an extension of three.
pub(crate) const LARGEST_AVC_HEADER: usize = 4;
/// The sequence parameter set.
pub(crate) const AVC_SEQUENCE_PARAMETER_SET: u32 = 7;
/// The access unit delimiter (table 7-1), at most one in an access unit, its first NAL unit (section 7.4.1.2.3).
pub(crate) const AVC_ACCESS_UNIT_DELIMITER: u32 = 9;

/// The bits of `nal_unit_type` (H.265, section 7.3.1.2).
pub(crate) const HEVC_TYPE_BITS: u32 = 6;
/// The bits of `nuh_layer_id`.
pub(crate) const HEVC_LAYER_BITS: u32 = 6;
/// The types that are neither reserved nor unspecified (table 7-1).
pub(crate) const HEVC_VALID_TYPES: &[u32] = &[
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 17, 18, 19, 20, 21, 32, 33, 34, 35, 36, 37, 38, 39, 40,
];
/// The coded slices among them.
pub(crate) const HEVC_VCL_TYPES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 16, 17, 18, 19, 20, 21];
/// The types whose `TemporalId` is 0, so that `nuh_temporal_id_plus1` is 1 (section 7.4.2.2): the coded slices of
/// IRAP pictures, the video and sequence parameter sets, and the ends of a sequence and of the bitstream.
pub(crate) const HEVC_ZERO_TEMPORAL_TYPES: &[u32] = &[16, 17, 18, 19, 20, 21, 32, 33, 36, 37];
/// The types of TSA pictures, whose `TemporalId` is not 0 (section 7.4.2.2).
pub(crate) const HEVC_SWITCHING_TYPES: &[u32] = &[2, 3];
/// The types of STSA pictures, whose `TemporalId` is not 0 where `nuh_layer_id` is 0 (section 7.4.2.2).
pub(crate) const HEVC_STEP_TYPES: &[u32] = &[4, 5];
/// The sequence parameter set.
pub(crate) const HEVC_SEQUENCE_PARAMETER_SET: u32 = 33;
/// `AUD_NUT`, the access unit delimiter (table 7-1), of which an access unit holds at most one with `nuh_layer_id`
/// 0, its first NAL unit (section 7.4.2.4.4).
pub(crate) const HEVC_ACCESS_UNIT_DELIMITER: u32 = 35;

/// The bits of `nuh_layer_id` (H.266, section 7.3.1.2).
pub(crate) const VVC_LAYER_BITS: u32 = 6;
/// The largest `nuh_layer_id` that is not reserved (section 7.4.2.2).
pub(crate) const VVC_LARGEST_LAYER: u32 = 55;
/// The bits of `nal_unit_type`.
pub(crate) const VVC_TYPE_BITS: u32 = 5;
/// The types that are neither reserved nor unspecified (table 5).
pub(crate) const VVC_VALID_TYPES: &[u32] = &[
  0, 1, 2, 3, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
];
/// The coded slices among them.
pub(crate) const VVC_VCL_TYPES: &[u32] = &[0, 1, 2, 3, 7, 8, 9, 10];
/// The types whose `TemporalId` is 0, so that `nuh_temporal_id_plus1` is 1 (section 7.4.2.2): the coded slices of
/// IRAP pictures, the operating point and decoding capability information, the video and sequence parameter sets, and
/// the ends of a sequence and of the bitstream (the second review of the proposal, which read a sequence parameter set
/// of `TemporalId` 1 identified).
pub(crate) const VVC_ZERO_TEMPORAL_TYPES: &[u32] = &[7, 8, 9, 10, 12, 13, 14, 15, 21, 22];
/// The sequence parameter set.
pub(crate) const VVC_SEQUENCE_PARAMETER_SET: u32 = 15;
/// `AUD_NUT`, the AU delimiter (table 5), at most one in an AU, its first NAL unit (section 7.4.2.4.3).
pub(crate) const VVC_ACCESS_UNIT_DELIMITER: u32 = 20;

/// The OBUs of a full run, a choice of the proposal.
pub(crate) const OBU_RUN: usize = 3;
/// The least OBU: its header and an `obu_size` of one byte, 0 (sections 5.3.1 and 4.10.5).
pub(crate) const SMALLEST_OBU: usize = 2;
/// The bits of `obu_type` (AV1 specification, section 5.3.2).
pub(crate) const OBU_TYPE_BITS: u32 = 4;
/// The types that are not reserved (section 6.2.2).
pub(crate) const OBU_VALID_TYPES: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 15];
/// `OBU_SEQUENCE_HEADER`.
pub(crate) const OBU_SEQUENCE_HEADER: u32 = 1;
/// `OBU_TEMPORAL_DELIMITER`.
pub(crate) const OBU_TEMPORAL_DELIMITER: u32 = 2;
/// The frame headers, tile groups, frames, redundant frame headers and tile lists, none of which precedes the first
/// sequence header (section 7.5).
pub(crate) const OBU_FRAME_TYPES: &[u32] = &[3, 4, 6, 7, 8];
/// The bits of `temporal_id` and `spatial_id` in the extension (section 5.3.3).
pub(crate) const OBU_EXTENSION_SKIPPED_BITS: u32 = 5;
/// The bits of `extension_header_reserved_3bits`.
pub(crate) const OBU_EXTENSION_RESERVED_BITS: u32 = 3;
/// The most bytes of `leb128()` (section 4.10.5).
pub(crate) const LARGEST_SIZE_BYTES: usize = 8;
/// The bits of a `leb128()` byte that hold the value.
pub(crate) const SIZE_VALUE_BITS: u32 = 7;
/// The bit of a `leb128()` byte that says more follow.
pub(crate) const SIZE_CONTINUES: u8 = 0x80;
/// The largest value of `leb128()`, `(1 << 32) - 1` (section 4.10.5), whatever its bytes.
pub(crate) const LARGEST_SIZE_VALUE: u64 = 4_294_967_295;

/// `sequence_header_code` (H.262, section 6.3.3).
pub(crate) const MPEG_VIDEO_SEQUENCE_HEADER: &[u8] = &[0x00, 0x00, 0x01, 0xB3];
/// The bytes of the sequence header after its code, to the marker bit.
pub(crate) const MPEG_VIDEO_HEADER_LENGTH: usize = 7;
/// The bits of `horizontal_size_value` and of `vertical_size_value`.
pub(crate) const SIZE_BITS: u32 = 12;
/// The bits of `aspect_ratio_information`.
pub(crate) const ASPECT_BITS: u32 = 4;
/// The largest aspect code that one of the two standards defines: MPEG-1's 14 (`iso-iec-11172-2.md`, section 2).
pub(crate) const LARGEST_ASPECT: u32 = 14;
/// The bits of `frame_rate_code`.
pub(crate) const FRAME_RATE_BITS: u32 = 4;
/// The largest defined `frame_rate_code` (table 6-4).
pub(crate) const LARGEST_FRAME_RATE: u32 = 8;
/// The bits of `bit_rate_value`.
pub(crate) const BIT_RATE_BITS: u32 = 18;

/// The start code and suffix of a VC-1 sequence header (SMPTE ST 421, annex E.5, table 256).
pub(crate) const VC1_SEQUENCE_HEADER: &[u8] = &[0x00, 0x00, 0x01, 0x0F];
/// The bytes of the sequence header's first fields.
pub(crate) const VC1_HEADER_LENGTH: usize = 1;
/// The bits of `PROFILE` (section 6.1.1).
pub(crate) const PROFILE_BITS: u32 = 2;
/// The advanced profile.
pub(crate) const VC1_ADVANCED_PROFILE: u32 = 3;
/// The bits of `LEVEL` (section 6.1.2).
pub(crate) const LEVEL_BITS: u32 = 3;
/// The largest level that is not reserved (table 4).
pub(crate) const LARGEST_LEVEL: u32 = 4;
/// The bits of `COLORDIFF_FORMAT` (section 6.1.3).
pub(crate) const COLOR_FORMAT_BITS: u32 = 2;
/// The 4:2:0 format, the only one permitted (table 5).
pub(crate) const VC1_COLOR_FORMAT: u32 = 1;

/// The parse info prefix "BBCD" (SMPTE ST 2042-1, section 10.5.1).
pub(crate) const DIRAC_PREFIX: &[u8] = b"BBCD";
/// The parse code of a sequence header (section 10.5.2).
pub(crate) const DIRAC_SEQUENCE_HEADER: &[u8] = &[0x00];
