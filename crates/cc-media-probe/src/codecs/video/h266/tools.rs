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

//! ITU-T H.266, sections 7.3.2.4, 7.3.4 and 7.3.10: the fields of a sequence parameter set from
//! `sps_entropy_coding_sync_enabled_flag` to its virtual boundaries, the coding tools, its reference picture lists and
//! the sizes of its picture buffer among them, which decide where the timing and the VUI after them lie. They are read
//! past, each held to its syntax and each count to the range that the specification gives it (the maintainer's choice at
//! plan Phase 4, task 9, part 9c).

use super::constants::{
  EXTENSIBLE_HEADERS, EXTRA_BYTES_BITS, FILTER_INTERVAL_BITS, INTRA_FLAGS, LARGEST_QUANTIZATION_POINTS_MINUS_ONE,
  MERGE_CANDIDATES, MOST_REFERENCE_LISTS, MOST_VIRTUAL_BOUNDARIES, ORDER_COUNT_BITS, ORDER_COUNT_WIDTH, PAIR,
  PARTITION_CANDIDATES, PICTURE_AXES, PICTURE_BUFFER_CODES, QUANTIZATION_TABLES, REFERENCE_DIRECTIONS, REFINED_TOOLS,
  SMALLEST_TREE_BITS,
};
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::details::h266::constants::{FOUR_FOUR_FOUR, FOUR_TWO_ZERO, MONOCHROME};

/// The fields before the coding tools that decide their branch.
pub(super) struct Coding {
  /// `sps_chroma_format_idc`.
  pub(super) format: u8,
  /// `CtbLog2SizeY`.
  pub(super) tree: u32,
  /// Whether `sps_video_parameter_set_id` is not 0.
  pub(super) layered: bool,
  /// `sps_max_sublayers_minus1` of a set that states its picture buffer.
  pub(super) buffers: Option<u8>,
}

/// `count`, malformed beyond `most`, the largest that the specification allows.
pub(super) fn within(count: u32, most: u32) -> Result<u32, Halt> {
  if count > most { Err(Halt::Malformed) } else { Ok(count) }
}

/// Reads past `count` flags.
fn flags(rbsp: &mut Rbsp<'_>, count: u32) -> Result<(), Halt> {
  (0..count).try_for_each(|_| rbsp.flag().map(drop))
}

/// Reads past `count` unsigned codes.
fn codes(rbsp: &mut Rbsp<'_>, count: u32) -> Result<(), Halt> {
  (0..count).try_for_each(|_| rbsp.unsigned().map(drop))
}

/// Reads past the coding tools of a set that `coding` describes: whether `sps_transform_skip_enabled_flag` is 1, which
/// the range extension asks.
pub(super) fn tools(rbsp: &mut Rbsp<'_>, coding: &Coding) -> Result<bool, Halt> {
  let chroma = coding.format != MONOCHROME;
  let order = headers(rbsp, coding.buffers)?;
  partitions(rbsp, chroma)?;
  // sps_max_luma_transform_size_64_flag, 0 where it is not read
  let large = coding.tree > SMALLEST_TREE_BITS && rbsp.flag()?;
  let (skipped, secondary) = transforms(rbsp, chroma)?;
  let weighted = filters(rbsp, chroma)?;
  let long_term = rbsp.flag()?; // sps_long_term_ref_pics_flag
  let lists = References {
    weighted,
    long_term: long_term.then_some(order),
    inter_layer: coding.layered && rbsp.flag()?, // sps_inter_layer_prediction_enabled_flag
  };
  references(rbsp, &lists)?;
  inter(rbsp)?;
  let adaptive = intra(rbsp, coding.format, large, skipped)?;
  scaling(rbsp, secondary, adaptive)?;
  // sps_virtual_boundaries_enabled_flag, then sps_virtual_boundaries_present_flag
  if rbsp.flag()? && rbsp.flag()? {
    for _ in 0..PICTURE_AXES {
      // sps_num_ver_virtual_boundaries or sps_num_hor_virtual_boundaries, then their places
      let count = within(rbsp.unsigned()?, MOST_VIRTUAL_BOUNDARIES)?;
      codes(rbsp, count)?;
    }
  }
  Ok(skipped)
}

/// The fields of the headers of pictures and slices, then the picture buffer of a set that states one, of `buffers` + 1
/// sublayers: the bits of a picture order count.
fn headers(rbsp: &mut Rbsp<'_>, buffers: Option<u8>) -> Result<u32, Halt> {
  flags(rbsp, PAIR)?; // sps_entropy_coding_sync_enabled_flag, then sps_entry_point_offsets_present_flag
  let order: u32 = rbsp.bits(ORDER_COUNT_WIDTH)?; // sps_log2_max_pic_order_cnt_lsb_minus4
  // sps_poc_msb_cycle_flag, then sps_poc_msb_cycle_len_minus1
  if rbsp.flag()? {
    rbsp.unsigned()?;
  }
  for _ in 0..EXTENSIBLE_HEADERS {
    // sps_num_extra_ph_bytes or sps_num_extra_sh_bytes, then the flag of each of their bits
    let bytes: u32 = rbsp.bits(EXTRA_BYTES_BITS)?;
    flags(rbsp, bytes.saturating_mul(u8::BITS))?;
  }
  if let Some(sublayers) = buffers {
    let every = sublayers > 0 && rbsp.flag()?; // sps_sublayer_dpb_params_flag
    let stated = if every {
      u32::from(sublayers).saturating_add(1)
    } else {
      1
    };
    for _ in 0..stated {
      // dpb_max_dec_pic_buffering_minus1[ i ], dpb_max_num_reorder_pics[ i ], dpb_max_latency_increase_plus1[ i ]
      codes(rbsp, PICTURE_BUFFER_CODES)?;
    }
  }
  Ok(order.saturating_add(ORDER_COUNT_BITS))
}

/// The depth of a tree of coding blocks, then the two sizes that one other than 0 brings.
fn hierarchy(rbsp: &mut Rbsp<'_>) -> Result<(), Halt> {
  rbsp.unsigned()?; // sps_log2_diff_min_qt_min_cb_*
  if rbsp.unsigned()? != 0 {
    codes(rbsp, PAIR)?; // sps_log2_diff_max_bt_min_qt_*, then sps_log2_diff_max_tt_min_qt_*
  }
  Ok(())
}

/// The partitioning of the coding tree units.
fn partitions(rbsp: &mut Rbsp<'_>, chroma: bool) -> Result<(), Halt> {
  rbsp.unsigned()?; // sps_log2_min_luma_coding_block_size_minus2
  rbsp.flag()?; // sps_partition_constraints_override_enabled_flag
  hierarchy(rbsp)?;
  // sps_qtbtt_dual_tree_intra_flag
  if chroma && rbsp.flag()? {
    hierarchy(rbsp)?;
  }
  hierarchy(rbsp)
}

/// The transforms and the chroma quantization: whether `sps_transform_skip_enabled_flag` and
/// `sps_lfnst_enabled_flag` are 1.
fn transforms(rbsp: &mut Rbsp<'_>, chroma: bool) -> Result<(bool, bool), Halt> {
  let skipped = rbsp.flag()?; // sps_transform_skip_enabled_flag
  if skipped {
    rbsp.unsigned()?; // sps_log2_transform_skip_max_size_minus2
    rbsp.flag()?; // sps_bdpcm_enabled_flag
  }
  // sps_mts_enabled_flag, then sps_explicit_mts_intra_enabled_flag and sps_explicit_mts_inter_enabled_flag
  if rbsp.flag()? {
    flags(rbsp, PAIR)?;
  }
  let secondary = rbsp.flag()?; // sps_lfnst_enabled_flag
  if chroma {
    let joint = rbsp.flag()?; // sps_joint_cbcr_enabled_flag
    // sps_same_qp_table_for_chroma_flag
    let tables = if rbsp.flag()? {
      1
    } else if joint {
      QUANTIZATION_TABLES
    } else {
      QUANTIZATION_TABLES.saturating_sub(1)
    };
    for _ in 0..tables {
      rbsp.signed()?; // sps_qp_table_start_minus26[ i ]
      // sps_num_points_in_qp_table_minus1[ i ]
      let points = within(rbsp.unsigned()?, LARGEST_QUANTIZATION_POINTS_MINUS_ONE)?;
      for _ in 0..=points {
        codes(rbsp, PAIR)?; // sps_delta_qp_in_val_minus1[ i ][ j ], then sps_delta_qp_diff_val[ i ][ j ]
      }
    }
  }
  Ok((skipped, secondary))
}

/// The loop filters and the weighted prediction: whether `sps_weighted_pred_flag` or `sps_weighted_bipred_flag` is 1.
fn filters(rbsp: &mut Rbsp<'_>, chroma: bool) -> Result<bool, Halt> {
  rbsp.flag()?; // sps_sao_enabled_flag
  // sps_alf_enabled_flag, then sps_ccalf_enabled_flag
  if rbsp.flag()? && chroma {
    rbsp.flag()?;
  }
  rbsp.flag()?; // sps_lmcs_enabled_flag
  // sps_weighted_pred_flag, then sps_weighted_bipred_flag
  let (single, both) = (rbsp.flag()?, rbsp.flag()?);
  Ok(single || both)
}

/// What decides the syntax of the entries of a reference picture list.
struct References {
  /// Whether `sps_weighted_pred_flag` or `sps_weighted_bipred_flag` is 1.
  weighted: bool,
  /// The bits of a long-term picture's order count, where the set allows such pictures.
  long_term: Option<u32>,
  /// `sps_inter_layer_prediction_enabled_flag`.
  inter_layer: bool,
}

/// The reference picture lists.
fn references(rbsp: &mut Rbsp<'_>, set: &References) -> Result<(), Halt> {
  rbsp.flag()?; // sps_idr_rpl_present_flag
  let directions = if rbsp.flag()? { 1 } else { REFERENCE_DIRECTIONS }; // sps_rpl1_same_as_rpl0_flag
  for _ in 0..directions {
    let lists = within(rbsp.unsigned()?, MOST_REFERENCE_LISTS)?; // sps_num_ref_pic_lists[ i ]
    for _ in 0..lists {
      reference_list(rbsp, set)?;
    }
  }
  Ok(())
}

/// `ref_pic_list_struct( listIdx, rplsIdx )` of a sequence parameter set (section 7.3.10).
fn reference_list(rbsp: &mut Rbsp<'_>, set: &References) -> Result<(), Halt> {
  // num_ref_entries[ listIdx ][ rplsIdx ], bound by the bits of the set, of which each entry takes one at least
  let entries = rbsp.unsigned()?;
  // ltrp_in_header_flag[ listIdx ][ rplsIdx ]
  let in_header = set.long_term.is_some() && entries > 0 && rbsp.flag()?;
  for index in 0..entries {
    // inter_layer_ref_pic_flag[ listIdx ][ rplsIdx ][ i ]
    if set.inter_layer && rbsp.flag()? {
      rbsp.unsigned()?; // ilrp_idx[ listIdx ][ rplsIdx ][ i ]
      continue;
    }
    match set.long_term {
      // st_ref_pic_flag[ listIdx ][ rplsIdx ][ i ]
      Some(order) if !rbsp.flag()? => {
        if !in_header {
          rbsp.bits::<u32>(order)?; // rpls_poc_lsb_lt[ listIdx ][ rplsIdx ][ j ]
        }
      }
      _ => short_term(rbsp, set.weighted && index > 0)?,
    }
  }
  Ok(())
}

/// A short-term entry of a reference picture list, whose distance `AbsDeltaPocSt` is its code, or one more unless it
/// is `exact`, as every entry but the first is beside weighted prediction (equation 150): one of 0 has no sign.
fn short_term(rbsp: &mut Rbsp<'_>, exact: bool) -> Result<(), Halt> {
  // abs_delta_poc_st[ listIdx ][ rplsIdx ][ i ], then strp_entry_sign_flag[ listIdx ][ rplsIdx ][ i ]
  if rbsp.unsigned()? > 0 || !exact {
    rbsp.flag()?;
  }
  Ok(())
}

/// The tools of inter prediction.
fn inter(rbsp: &mut Rbsp<'_>) -> Result<(), Halt> {
  rbsp.flag()?; // sps_ref_wraparound_enabled_flag
  // sps_temporal_mvp_enabled_flag, then sps_sbtmvp_enabled_flag
  if rbsp.flag()? {
    rbsp.flag()?;
  }
  let adaptive = rbsp.flag()?; // sps_amvr_enabled_flag
  // sps_bdof_enabled_flag, then sps_bdof_control_present_in_ph_flag
  if rbsp.flag()? {
    rbsp.flag()?;
  }
  rbsp.flag()?; // sps_smvd_enabled_flag
  for _ in 0..REFINED_TOOLS {
    // sps_dmvr_enabled_flag, then sps_dmvr_control_present_in_ph_flag; sps_mmvd_enabled_flag, then
    // sps_mmvd_fullpel_only_enabled_flag
    if rbsp.flag()? {
      rbsp.flag()?;
    }
  }
  // sps_six_minus_max_num_merge_cand
  let candidates = MERGE_CANDIDATES.saturating_sub(within(rbsp.unsigned()?, MERGE_CANDIDATES.saturating_sub(1))?);
  rbsp.flag()?; // sps_sbt_enabled_flag
  // sps_affine_enabled_flag
  if rbsp.flag()? {
    rbsp.unsigned()?; // sps_five_minus_max_num_subblock_merge_cand
    rbsp.flag()?; // sps_6param_affine_enabled_flag
    if adaptive {
      rbsp.flag()?; // sps_affine_amvr_enabled_flag
    }
    // sps_affine_prof_enabled_flag, then sps_prof_control_present_in_ph_flag
    if rbsp.flag()? {
      rbsp.flag()?;
    }
  }
  flags(rbsp, PAIR)?; // sps_bcw_enabled_flag, then sps_ciip_enabled_flag
  let [partitions, counted] = PARTITION_CANDIDATES;
  // sps_gpm_enabled_flag, then sps_max_num_merge_cand_minus_max_num_gpm_cand
  if candidates >= partitions && rbsp.flag()? && candidates >= counted {
    rbsp.unsigned()?;
  }
  rbsp.unsigned().map(drop) // sps_log2_parallel_merge_level_minus2
}

/// The tools of intra prediction, the palette and the block copy, with the deblocking of luma levels: whether
/// `sps_act_enabled_flag` is 1.
fn intra(rbsp: &mut Rbsp<'_>, format: u8, large: bool, skipped: bool) -> Result<bool, Halt> {
  flags(rbsp, INTRA_FLAGS)?; // sps_isp_enabled_flag, sps_mrl_enabled_flag and sps_mip_enabled_flag
  if format != MONOCHROME {
    rbsp.flag()?; // sps_cclm_enabled_flag
  }
  if format == FOUR_TWO_ZERO {
    // sps_chroma_horizontal_collocated_flag, then sps_chroma_vertical_collocated_flag
    flags(rbsp, PAIR)?;
  }
  let palette = rbsp.flag()?; // sps_palette_enabled_flag
  let adaptive = format == FOUR_FOUR_FOUR && !large && rbsp.flag()?; // sps_act_enabled_flag
  if skipped || palette {
    rbsp.unsigned()?; // sps_min_qp_prime_ts
  }
  // sps_ibc_enabled_flag, then sps_six_minus_max_num_ibc_merge_cand
  if rbsp.flag()? {
    rbsp.unsigned()?;
  }
  // sps_ladf_enabled_flag
  if rbsp.flag()? {
    let intervals: u32 = rbsp.bits(FILTER_INTERVAL_BITS)?; // sps_num_ladf_intervals_minus2
    rbsp.signed()?; // sps_ladf_lowest_interval_qp_offset
    for _ in 0..=intervals {
      rbsp.signed()?; // sps_ladf_qp_offset[ i ]
      rbsp.unsigned()?; // sps_ladf_delta_threshold_minus1[ i ]
    }
  }
  Ok(adaptive)
}

/// The scaling lists and the last flags of the quantization, beside `sps_lfnst_enabled_flag` `secondary` and
/// `sps_act_enabled_flag` `adaptive`.
fn scaling(rbsp: &mut Rbsp<'_>, secondary: bool, adaptive: bool) -> Result<(), Halt> {
  let explicit = rbsp.flag()?; // sps_explicit_scaling_list_enabled_flag
  if secondary && explicit {
    rbsp.flag()?; // sps_scaling_matrix_for_lfnst_disabled_flag
  }
  // sps_scaling_matrix_for_alternative_colour_space_disabled_flag, then
  // sps_scaling_matrix_designated_colour_space_flag
  if adaptive && explicit && rbsp.flag()? {
    rbsp.flag()?;
  }
  flags(rbsp, PAIR) // sps_dep_quant_enabled_flag, then sps_sign_data_hiding_enabled_flag
}
