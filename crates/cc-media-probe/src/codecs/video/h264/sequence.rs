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

//! ITU-T H.264, sections 7.3.2.1.1 and 7.3.2.1.1.1: `seq_parameter_set_data()` through `vui_parameters_present_flag`,
//! then the VUI of `usability.rs` and `rbsp_trailing_bits()`. Each field is kept as it is read, and after each the
//! bits before the stop bit must hold the fewest that the rest of the set takes along its branch (`details::h264::
//! layout`), so a whole unit too short for its fields is malformed at the first field that shows it. The scaling
//! lists and `offset_for_ref_frame` are passed over, their presence flags and their count kept.

use super::constants::{LARGE_LIST, SCALING_MODULUS, SCALING_START, SMALL_LIST, SMALL_LISTS};
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h264::H264SequenceParameterSetFields;
use crate::details::h264::constants::{
  CHROMA_PROFILES, CONSTRAINT_BITS, FOUR_FOUR_FOUR, ORDER_COUNT_CYCLE, ORDER_COUNT_LEAST_SIGNIFICANT_BITS,
  RESERVED_ZERO_BITS, SEQUENCE_LISTS, SEQUENCE_LISTS_FOUR_FOUR_FOUR,
};
use crate::details::h264::layout::sequence_items;
use crate::details::parameter_sets::constants::BYTE_BITS;
use crate::details::parameter_sets::layout::fewest_bits;

/// A sequence parameter set's fields as the parser keeps them, without the origin that the details give.
pub(crate) type Sequence = H264SequenceParameterSetFields<()>;

/// The reading of a sequence parameter set.
pub(super) type SequenceReading<'reading, 'bytes> = Reading<'reading, 'bytes, Sequence>;

/// The fewest bits that the fields of `fields` not read take.
pub(super) fn fewest(fields: &Sequence) -> u64 {
  fewest_bits(|visit| sequence_items(fields, visit))
}

/// Reads the fields of a sequence parameter set's payload into `fields`, whose `nal_ref_idc` its header gave.
pub(super) fn sequence(rbsp: &mut Rbsp<'_>, fields: &mut Sequence) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &fewest,
  };
  let profile = reading.bits(BYTE_BITS, |fields| &mut fields.profile_indication)?; // profile_idc
  // constraint_set0_flag to constraint_set5_flag, then reserved_zero_2bits
  let flags: u8 = reading.rbsp.bits(CONSTRAINT_BITS.saturating_sub(RESERVED_ZERO_BITS))?;
  reading.fields.constraint_set_flags = Some(flags.wrapping_shl(RESERVED_ZERO_BITS));
  reading.room()?;
  reading.bits(RESERVED_ZERO_BITS, |fields| &mut fields.reserved_zero_bits)?; // reserved_zero_2bits
  reading.bits(BYTE_BITS, |fields| &mut fields.level_indication)?; // level_idc
  reading.identifier(|fields| &mut fields.sequence_parameter_set_identifier)?; // seq_parameter_set_id
  if CHROMA_PROFILES.contains(&profile) {
    chroma(&mut reading)?;
  }
  reading.unsigned(|fields| &mut fields.log2_maximum_frame_number_minus_four)?; // log2_max_frame_num_minus4
  let order = reading.unsigned(|fields| &mut fields.picture_order_count_type)?; // pic_order_cnt_type
  if order == ORDER_COUNT_LEAST_SIGNIFICANT_BITS {
    // log2_max_pic_order_cnt_lsb_minus4
    reading.unsigned(|fields| &mut fields.log2_maximum_picture_order_count_least_significant_bits_minus_four)?;
  } else if order == ORDER_COUNT_CYCLE {
    reading.flag(|fields| &mut fields.delta_picture_order_always_zero_flag)?; // delta_pic_order_always_zero_flag
    reading.signed(|fields| &mut fields.offset_for_non_reference_picture)?; // offset_for_non_ref_pic
    reading.signed(|fields| &mut fields.offset_for_top_to_bottom_field)?; // offset_for_top_to_bottom_field
    // num_ref_frames_in_pic_order_cnt_cycle
    let frames = reading.unsigned(|fields| &mut fields.number_of_reference_frames_in_picture_order_count_cycle)?;
    for _ in 0..frames {
      reading.rbsp.signed()?; // offset_for_ref_frame, passed over
    }
  }
  frame(&mut reading)?;
  // vui_parameters_present_flag
  if reading.flag(|fields| &mut fields.video_usability_information_present_flag)? {
    super::usability::usability(&mut reading)?;
  }
  reading.rbsp.trailing()
}

/// The chroma format, the bit depths and the scaling matrix, which the profiles that the syntax lists read.
fn chroma(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  let format = reading.unsigned(|fields| &mut fields.chroma_format_indication)?; // chroma_format_idc
  if format == FOUR_FOUR_FOUR {
    reading.flag(|fields| &mut fields.separate_color_plane_flag)?; // separate_colour_plane_flag
  }
  reading.unsigned(|fields| &mut fields.bit_depth_luma_minus_eight)?; // bit_depth_luma_minus8
  reading.unsigned(|fields| &mut fields.bit_depth_chroma_minus_eight)?; // bit_depth_chroma_minus8
  reading.flag(|fields| &mut fields.quantization_parameter_prime_y_zero_transform_bypass_flag)?; // qpprime_y_zero_transform_bypass_flag
  // seq_scaling_matrix_present_flag
  if reading.flag(|fields| &mut fields.sequence_scaling_matrix_present_flag)? {
    let lists = if format == FOUR_FOUR_FOUR {
      SEQUENCE_LISTS_FOUR_FOUR_FOUR
    } else {
      SEQUENCE_LISTS
    };
    let present = scaling_lists(reading.rbsp, lists)?;
    reading.fields.sequence_scaling_list_present_flags = Some(present);
    reading.room()?;
  }
  Ok(())
}

/// The presence flags of `lists` scaling lists, each list passed over where its flag is set, bit `i` for list `i`
/// (sections 7.3.2.1.1 and 7.3.2.2).
pub(super) fn scaling_lists(rbsp: &mut Rbsp<'_>, lists: u32) -> Result<u16, Halt> {
  let mut present: u16 = 0;
  for list in 0..lists {
    // seq_scaling_list_present_flag[ i ] or pic_scaling_list_present_flag[ i ]
    if rbsp.flag()? {
      present |= 1_u16.wrapping_shl(list);
      scaling_list(rbsp, if list < SMALL_LISTS { SMALL_LIST } else { LARGE_LIST })?;
    }
  }
  Ok(present)
}

/// The frame's fields, from `max_num_ref_frames` to the cropping offsets.
fn frame(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  reading.unsigned(|fields| &mut fields.maximum_number_of_reference_frames)?; // max_num_ref_frames
  reading.flag(|fields| &mut fields.gaps_in_frame_number_value_allowed_flag)?; // gaps_in_frame_num_value_allowed_flag
  reading.unsigned(|fields| &mut fields.picture_width_in_macroblocks_minus_one)?; // pic_width_in_mbs_minus1
  reading.unsigned(|fields| &mut fields.picture_height_in_map_units_minus_one)?; // pic_height_in_map_units_minus1
  // frame_mbs_only_flag
  if !reading.flag(|fields| &mut fields.frame_macroblocks_only_flag)? {
    reading.flag(|fields| &mut fields.macroblock_adaptive_frame_field_flag)?; // mb_adaptive_frame_field_flag
  }
  reading.flag(|fields| &mut fields.direct_8_by_8_inference_flag)?; // direct_8x8_inference_flag
  // frame_cropping_flag
  if reading.flag(|fields| &mut fields.frame_cropping_flag)? {
    reading.unsigned(|fields| &mut fields.frame_crop_left_offset)?; // frame_crop_left_offset
    reading.unsigned(|fields| &mut fields.frame_crop_right_offset)?; // frame_crop_right_offset
    reading.unsigned(|fields| &mut fields.frame_crop_top_offset)?; // frame_crop_top_offset
    reading.unsigned(|fields| &mut fields.frame_crop_bottom_offset)?; // frame_crop_bottom_offset
  }
  Ok(())
}

/// Passes over `scaling_list( )` of `size` entries (section 7.3.2.1.1.1), each `delta_scale` read until one makes
/// `nextScale` 0.
fn scaling_list(rbsp: &mut Rbsp<'_>, size: usize) -> Result<(), Halt> {
  let mut last: i64 = SCALING_START;
  let mut next = last;
  for _ in 0..size {
    if next != 0 {
      let delta = i64::from(rbsp.signed()?);
      next = last.saturating_add(delta).rem_euclid(SCALING_MODULUS);
    }
    if next != 0 {
      last = next;
    }
  }
  Ok(())
}
