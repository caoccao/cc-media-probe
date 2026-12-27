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

//! The numbers of the H.266 reader and of its mapping (ITU-T H.266, sections 7.3.1.2, 7.3.2.4, 7.3.3.2, 7.4.2.2, 7.4.2.4
//! and 7.4.3.4).

use std::ops::RangeInclusive;

/// The bytes that the reader's continuation value is charged at, at least its size on every target with the room of the
/// sets that it keeps outside itself (plan section 7.4, "Continuation"; `parameter_sets::kept`): the 16 video, 16
/// sequence and 64 picture parameter sets that the walk keeps, and the walk's place.
pub(crate) const CHARGE: usize = 8_192;
/// The bytes of a NAL unit's header (section 7.3.1.2).
pub(crate) const UNIT_HEADER_BYTES: usize = 2;
/// `forbidden_zero_bit` in a NAL unit's first byte.
pub(crate) const FORBIDDEN_BIT: u8 = 0x80;
/// `nuh_reserved_zero_bit` in a NAL unit's first byte, beside which decoders ignore the unit (section 7.4.2.2).
pub(crate) const RESERVED_BIT: u8 = 0x40;
/// `nuh_layer_id` in a NAL unit's first byte.
pub(crate) const LAYER_MASK: u8 = 0x3f;
/// The largest `nuh_layer_id` whose units decoders do not ignore (section 7.4.2.2).
pub(crate) const LARGEST_LAYER: u8 = 55;
/// The bits of `nuh_temporal_id_plus1`, below `nal_unit_type` in the second byte.
pub(crate) const UNIT_TYPE_SHIFT: u32 = 3;
/// `nuh_temporal_id_plus1` in the second byte.
pub(crate) const TEMPORAL_MASK: u8 = 0x07;

/// The `nal_unit_type` values of the coded slices that this version of the specification defines: 0 to 3, of
/// `TRAIL_NUT` to `RASL_NUT`, and 7 to 10, of `IDR_W_RADL` to `GDR_NUT` (Table 5). Decoders remove the units of the VCL
/// types that it reserves, 4 to 6 and 11 (section 7.4.2.2).
pub(crate) const SLICE_TYPES: [RangeInclusive<u8>; 2] = [0..=3, 7..=10];
/// The `nal_unit_type` values that Table 5 classes VCL: 0 to 11.
pub(crate) const CODED_TYPES: RangeInclusive<u8> = 0..=11;
/// `nal_unit_type` of a video parameter set, `VPS_NUT`.
pub(crate) const VIDEO_PARAMETER_SET: u8 = 14;
/// `nal_unit_type` of a sequence parameter set, `SPS_NUT`.
pub(crate) const SEQUENCE_PARAMETER_SET: u8 = 15;
/// `nal_unit_type` of a picture parameter set, `PPS_NUT`.
pub(crate) const PICTURE_PARAMETER_SET: u8 = 16;
/// `nal_unit_type` of a picture header, `PH_NUT`.
pub(crate) const PICTURE_HEADER: u8 = 19;
/// `nal_unit_type` of the end of a sequence, `EOS_NUT`.
pub(crate) const END_OF_SEQUENCE: u8 = 21;
/// `nal_unit_type` of the end of the bitstream, `EOB_NUT`.
pub(crate) const END_OF_BITSTREAM: u8 = 22;
/// `nal_unit_type` of supplemental enhancement information ahead of a picture, `PREFIX_SEI_NUT`.
pub(crate) const PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION: u8 = 23;
/// The `nal_unit_type` values that do not precede the first VCL NAL unit of their picture unit: a suffix adaptation
/// parameter set, the two ends, a suffix SEI NAL unit and filler data, and the reserved and unspecified types beside
/// them (sections 7.4.2.4.3 and 7.4.2.4.4).
pub(crate) const AFTER_PICTURE_TYPES: [RangeInclusive<u8>; 5] = [18..=18, 21..=22, 24..=25, 27..=27, 30..=31];
/// The `nal_unit_type` values of the units that never come between a picture header and the first slice of its picture,
/// so that the header before one is of a picture before the next slice's: the operating points, the decoding capability,
/// the parameter sets and the delimiter come before the header, and a suffix adaptation parameter set and the two ends
/// after the last slice (sections 7.4.2.4.3 and 7.4.2.4.4).
pub(crate) const HEADER_ENDING_TYPES: [RangeInclusive<u8>; 3] = [12..=16, 18..=18, 20..=22];

/// The bits of `gci_num_additional_bits` (section 7.3.3.2).
pub(crate) const ADDITIONAL_COUNT_BITS: u32 = 8;
/// The bits of the general constraints between `gci_present_flag` and `gci_num_additional_bits` (section 7.3.3.2).
pub(crate) const CONSTRAINT_BITS: u32 = 71;
/// The first of them that one read passes over.
pub(crate) const CONSTRAINT_HALF_BITS: u32 = 40;
/// The largest `sps_subpic_id_len_minus1` (section 7.4.3.4).
pub(crate) const LARGEST_SUBPICTURE_IDENTIFIER_BITS_MINUS_ONE: u32 = 15;
/// `CtbLog2SizeY` less `sps_log2_ctu_size_minus5` (section 7.4.3.4, equation 35).
pub(crate) const SMALLEST_TREE_BITS: u32 = 5;
/// The bits of `sps_log2_max_pic_order_cnt_lsb_minus4`.
pub(crate) const ORDER_COUNT_WIDTH: u32 = 4;
/// The bits of a picture order count beyond `sps_log2_max_pic_order_cnt_lsb_minus4`, 4 of them (equation 40).
pub(crate) const ORDER_COUNT_BITS: u32 = 4;
/// The bits of `sps_num_extra_ph_bytes` and `sps_num_extra_sh_bytes`.
pub(crate) const EXTRA_BYTES_BITS: u32 = 2;
/// The most points of a table of the chroma quantization: `sps_num_points_in_qp_table_minus1` is at most 36 less
/// `sps_qp_table_start_minus26`, which is at least -26 less 6 × 8 (section 7.4.3.4).
pub(crate) const LARGEST_QUANTIZATION_POINTS_MINUS_ONE: u32 = 110;
/// The tables of the chroma quantization of a set whose components each have their own, with joint coding.
pub(crate) const QUANTIZATION_TABLES: u32 = 3;
/// The largest `sps_num_ref_pic_lists` (section 7.4.3.4).
pub(crate) const MOST_REFERENCE_LISTS: u32 = 64;
/// `MaxNumMergeCand` less `sps_six_minus_max_num_merge_cand` (equation 58).
pub(crate) const MERGE_CANDIDATES: u32 = 6;
/// The merging candidates from which `sps_gpm_enabled_flag` is read, and then
/// `sps_max_num_merge_cand_minus_max_num_gpm_cand`.
pub(crate) const PARTITION_CANDIDATES: [u32; 2] = [2, 3];
/// The bits of `sps_num_ladf_intervals_minus2`.
pub(crate) const FILTER_INTERVAL_BITS: u32 = 2;
/// The largest `sps_num_ver_virtual_boundaries` and `sps_num_hor_virtual_boundaries` (section 7.4.3.4).
pub(crate) const MOST_VIRTUAL_BOUNDARIES: u32 = 3;
/// The largest `hrd_cpb_cnt_minus1` (section 7.4.6.1).
pub(crate) const LARGEST_BUFFER_COUNT_MINUS_ONE: u32 = 31;
/// The bits of `tick_divisor_minus2` (section 7.3.5.1).
pub(crate) const TICK_DIVISOR_BITS: u32 = 8;
/// The bits of `bit_rate_scale`, `cpb_size_scale` and `cpb_size_du_scale`.
pub(crate) const SCALE_BITS: u32 = 4;
/// The flags of `sps_range_extension( )` without `sps_ts_residual_coding_rice_present_in_sh_flag` (section 7.3.2.22).
pub(crate) const RANGE_EXTENSION_FLAGS: u32 = 4;
/// The fewest flags of a picture header from `ph_gdr_or_irap_pic_flag` to `ph_pic_parameter_set_id`: that one,
/// `ph_non_ref_pic_flag` and `ph_inter_slice_allowed_flag` (section 7.3.2.8).
pub(crate) const FEWEST_HEADER_FLAGS: u64 = 3;
/// The fewest of them from `ph_non_ref_pic_flag` on, or from `ph_gdr_pic_flag` on: that one and
/// `ph_inter_slice_allowed_flag`.
pub(crate) const FEWEST_LATER_HEADER_FLAGS: u64 = 2;
/// The axes of a picture, across and down, along each of which the syntax places subpictures and virtual boundaries.
pub(crate) const PICTURE_AXES: usize = 2;
/// The flags of a subpicture that is not independent: `sps_subpic_treated_as_pic_flag[ i ]` and
/// `sps_loop_filter_across_subpic_enabled_flag[ i ]` (section 7.3.2.4).
pub(crate) const SUBPICTURE_FLAGS: u32 = 2;
/// The codes of a buffer: `bit_rate_value_minus1` and `cpb_size_value_minus1` (section 7.3.5.3).
pub(crate) const BUFFER_CODES: u32 = 2;
/// Those of a buffer that holds decoding units too, `cpb_size_du_value_minus1` and `bit_rate_du_value_minus1` beside
/// them.
pub(crate) const UNIT_BUFFER_CODES: u32 = 4;
/// The flags, or the codes, that the syntax of the coding tools reads two at a time, each named where it is read
/// (section 7.3.2.4).
pub(crate) const PAIR: u32 = 2;
/// The headers that a set announces extra bytes of: a picture's and a slice's (section 7.3.2.4).
pub(crate) const EXTENSIBLE_HEADERS: usize = 2;
/// The codes of a picture buffer of one sublayer (section 7.3.4).
pub(crate) const PICTURE_BUFFER_CODES: u32 = 3;
/// The directions of the reference picture lists (section 7.3.2.4).
pub(crate) const REFERENCE_DIRECTIONS: u32 = 2;
/// The tools of inter prediction that follow `sps_smvd_enabled_flag`, each a flag and one behind it: the refinement of
/// motion vectors on the decoder's side, and the merge mode with a difference of motion vectors (section 7.3.2.4).
pub(crate) const REFINED_TOOLS: usize = 2;
/// The flags of the first tools of intra prediction: `sps_isp_enabled_flag`, `sps_mrl_enabled_flag` and
/// `sps_mip_enabled_flag` (section 7.3.2.4).
pub(crate) const INTRA_FLAGS: u32 = 3;

/// The largest `sps_bitdepth_minus8` (section 7.4.3.4).
pub(crate) const LARGEST_DEPTH_MINUS_EIGHT: u32 = 8;
/// The luma samples that `sps_pic_width_max_in_luma_samples` and `sps_pic_height_max_in_luma_samples` are multiples of
/// at least (section 7.4.3.4).
pub(crate) const SMALLEST_PICTURE_STEP: u32 = 8;
/// `sps_log2_ctu_size_minus5` 3, which the specification reserves.
pub(crate) const RESERVED_TREE_SIZE: u8 = 3;
/// The largest `elemental_duration_in_tc_minus1` (section 7.4.6.2).
pub(crate) const LARGEST_ELEMENTAL_DURATION_MINUS_ONE: u32 = 2_047;
/// The picture parameter set identifiers, 0 to 63 (section 7.4.3.5).
pub(crate) const PICTURE_IDENTIFIERS: u32 = 64;
