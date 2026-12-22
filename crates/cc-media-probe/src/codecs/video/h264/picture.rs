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

//! ITU-T H.264, section 7.3.2.2: `pic_parameter_set_rbsp()`, each field kept as it is read, with the room check of the
//! sequence parameter set's reader. The slice group map's runs, rectangles and identifiers, and the scaling lists,
//! are passed over. The number of 8 by 8 scaling lists depends on `chroma_format_idc` of the sequence parameter set
//! that the set names: the latest one read with that identifier, or, where none was, the value 1 that a set which does
//! not read it takes (section 7.4.2.1.1). The fields that `more_rbsp_data()` announces are read where bits remain
//! before the stop bit, and in a unit that the end of a stream cut, whose end does not show them, where the bits held
//! after `redundant_pic_cnt_present_flag` cannot be the stop bit and its alignment alone, so that bits that neither
//! reading can hold make the set malformed whatever bytes come after them (the review of revision 240 of plan Phase
//! 4, task 8).

use super::rbsp::{Halt, Rbsp};
use super::reading::Reading;
use super::sequence::scaling_lists;
use crate::details::h264::H264PictureParameterSetFields;
use crate::details::h264::constants::{
  BIPREDICTION_BITS, CHANGING_MAPS, EIGHT_BY_EIGHT_LISTS, EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR, EXPLICIT_MAP,
  PICTURE_LISTS, RECTANGLE_MAP, RUN_LENGTH_MAP,
};
use crate::details::h264::layout::{Fewest, picture_items};

/// A picture parameter set's fields as the parser keeps them, without the origin that the details give.
pub(crate) type Picture = H264PictureParameterSetFields<()>;

/// The fewest bits that the fields of `fields` not read take, its 8 by 8 scaling lists those of a 4:4:4 sequence
/// parameter set where `four_four_four`.
pub(super) fn fewest(fields: &Picture, four_four_four: bool) -> u64 {
  let mut fewest = Fewest::default();
  picture_items(fields, Some(four_four_four), &mut |item| fewest.visit(item));
  fewest.total()
}

/// Reads the fields of a picture parameter set's payload into `fields`, whose `nal_ref_idc` its header gave, beside
/// the chroma format of the sequence parameter set that it names, through `four_four_four`, which says whether the
/// set of an identifier is 4:4:4 where one was read.
pub(super) fn picture(
  rbsp: &mut Rbsp<'_>,
  fields: &mut Picture,
  four_four_four: impl Fn(u32) -> Option<bool>,
) -> Result<(), Halt> {
  // Whether the sequence parameter set that the set names is 4:4:4, once its identifier is read.
  let wide = |fields: &Picture| {
    fields
      .sequence_parameter_set_identifier
      .and_then(|identifier| four_four_four(identifier.0))
      .unwrap_or(false)
  };
  let rest = |fields: &Picture| fewest(fields, wide(fields));
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &rest,
  };
  // pic_parameter_set_id, then seq_parameter_set_id
  reading.identifier(|fields| &mut fields.picture_parameter_set_identifier)?;
  reading.identifier(|fields| &mut fields.sequence_parameter_set_identifier)?;
  reading.flag(|fields| &mut fields.entropy_coding_mode_flag)?; // entropy_coding_mode_flag
  reading.flag(|fields| &mut fields.bottom_field_picture_order_in_frame_present_flag)?; // bottom_field_pic_order_in_frame_present_flag
  let groups = reading.unsigned(|fields| &mut fields.number_of_slice_groups_minus_one)?; // num_slice_groups_minus1
  if groups > 0 {
    slice_groups(&mut reading, groups)?;
  }
  // num_ref_idx_l0_default_active_minus1, num_ref_idx_l1_default_active_minus1
  reading.unsigned(|fields| &mut fields.number_of_reference_indices_in_list_0_default_active_minus_one)?;
  reading.unsigned(|fields| &mut fields.number_of_reference_indices_in_list_1_default_active_minus_one)?;
  reading.flag(|fields| &mut fields.weighted_prediction_flag)?; // weighted_pred_flag
  reading.bits(BIPREDICTION_BITS, |fields| &mut fields.weighted_biprediction_indication)?; // weighted_bipred_idc
  reading.signed(|fields| &mut fields.picture_initial_quantization_parameter_minus_26)?; // pic_init_qp_minus26
  reading.signed(|fields| &mut fields.picture_initial_switching_quantization_parameter_minus_26)?; // pic_init_qs_minus26
  reading.signed(|fields| &mut fields.chroma_quantization_parameter_index_offset)?; // chroma_qp_index_offset
  reading.flag(|fields| &mut fields.deblocking_filter_control_present_flag)?; // deblocking_filter_control_present_flag
  reading.flag(|fields| &mut fields.constrained_intra_prediction_flag)?; // constrained_intra_pred_flag
  reading.flag(|fields| &mut fields.redundant_picture_count_present_flag)?; // redundant_pic_cnt_present_flag
  let four_four_four = wide(reading.fields);
  match reading.rbsp.more_data() {
    Some(false) => {}
    Some(true) => announced(&mut reading, four_four_four)?,
    None => {
      // A unit that the end of a stream cut does not show where its syntax ends: where the bits held could be the stop
      // bit and its alignment alone, the set may end there, and stays cut; where they cannot, the fields come.
      if reading.rbsp.clone().trailing() != Err(Halt::Malformed) {
        return Err(Halt::Ended);
      }
      announced(&mut reading, four_four_four)?;
    }
  }
  reading.rbsp.trailing()
}

/// The fields that `more_rbsp_data()` announces after `redundant_pic_cnt_present_flag`, their 8 by 8 scaling lists
/// those of a 4:4:4 sequence parameter set where `four_four_four` (section 7.3.2.2).
fn announced(reading: &mut Reading<'_, '_, Picture>, four_four_four: bool) -> Result<(), Halt> {
  let transform = reading.flag(|fields| &mut fields.transform_8_by_8_mode_flag)?; // transform_8x8_mode_flag
  // pic_scaling_matrix_present_flag
  if reading.flag(|fields| &mut fields.picture_scaling_matrix_present_flag)? {
    let eight = match (transform, four_four_four) {
      (false, _) => 0,
      (true, false) => EIGHT_BY_EIGHT_LISTS,
      (true, true) => EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR,
    };
    let present = scaling_lists(reading.rbsp, PICTURE_LISTS.saturating_add(eight))?;
    reading.fields.picture_scaling_list_present_flags = Some(present);
    reading.room()?;
  }
  reading.signed(|fields| &mut fields.second_chroma_quantization_parameter_index_offset)?; // second_chroma_qp_index_offset
  Ok(())
}

/// The slice group map's fields (section 7.3.2.2), for `groups` + 1 slice groups.
fn slice_groups(reading: &mut Reading<'_, '_, Picture>, groups: u32) -> Result<(), Halt> {
  let map = reading.unsigned(|fields| &mut fields.slice_group_map_type)?; // slice_group_map_type
  if map == RUN_LENGTH_MAP {
    for _ in 0..=groups {
      reading.rbsp.unsigned()?; // run_length_minus1[ iGroup ], passed over
    }
  } else if map == RECTANGLE_MAP {
    for _ in 0..groups {
      reading.rbsp.unsigned()?; // top_left[ iGroup ], passed over
      reading.rbsp.unsigned()?; // bottom_right[ iGroup ], passed over
    }
  } else if CHANGING_MAPS.contains(&map) {
    reading.flag(|fields| &mut fields.slice_group_change_direction_flag)?; // slice_group_change_direction_flag
    reading.unsigned(|fields| &mut fields.slice_group_change_rate_minus_one)?; // slice_group_change_rate_minus1
  } else if map == EXPLICIT_MAP {
    let units = reading.unsigned(|fields| &mut fields.picture_size_in_map_units_minus_one)?; // pic_size_in_map_units_minus1
    // slice_group_id[ i ], of Ceil( Log2( num_slice_groups_minus1 + 1 ) ) bits, passed over
    let width = u32::BITS.saturating_sub(groups.leading_zeros());
    for _ in 0..=units {
      reading.rbsp.bits::<u32>(width)?;
    }
  }
  Ok(())
}
