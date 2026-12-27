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

//! The fields of an H.264 picture parameter set NAL unit (ITU-T H.264, sections 7.3.1 and 7.3.2.2), which the parser
//! fills by value and the public record `H264PictureParameterSetDetails` holds, generic over the set's origin as the
//! sequence parameter set's fields are.

use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::origin_record;

origin_record! {
  /// The fields of one picture parameter set NAL unit, in their order: its NAL unit header's `nal_ref_idc`, then
  /// `pic_parameter_set_rbsp()`. A field that the set's branch of the syntax does not read is absent, and a cut leaves
  /// the fields after it absent. The slice group map's runs, rectangles and identifiers, and the scaling lists, are
  /// passed over, their presence flags kept; the fields that `more_rbsp_data()` announces are absent where the set ends
  /// before them.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H264PictureParameterSetFields<Origin> {
    /// Where the set was read.
    pub(crate) origin: Origin,
    /// The NAL unit header's `nal_ref_idc`, two bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) network_abstraction_layer_reference_indication: Option<u8>,
    /// `pic_parameter_set_id`, an identifier, 0 to 255.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_parameter_set_identifier: Option<Decimal<u32>>,
    /// `seq_parameter_set_id`, an identifier: the sequence parameter set that the picture parameter set names.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_parameter_set_identifier: Option<Decimal<u32>>,
    /// `entropy_coding_mode_flag`: CABAC where set, CAVLC otherwise.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) entropy_coding_mode_flag: Option<bool>,
    /// `bottom_field_pic_order_in_frame_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bottom_field_picture_order_in_frame_present_flag: Option<bool>,
    /// `num_slice_groups_minus1`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_slice_groups_minus_one: Option<u32>,
    /// `slice_group_map_type`, read where there is more than one slice group.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) slice_group_map_type: Option<u32>,
    /// `slice_group_change_direction_flag`, read for the map types 3 to 5.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) slice_group_change_direction_flag: Option<bool>,
    /// `slice_group_change_rate_minus1`, read for the map types 3 to 5.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) slice_group_change_rate_minus_one: Option<u32>,
    /// `pic_size_in_map_units_minus1`, read for the map type 6, before the identifiers that are passed over.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_size_in_map_units_minus_one: Option<u32>,
    /// `num_ref_idx_l0_default_active_minus1`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_reference_indices_in_list_0_default_active_minus_one: Option<u32>,
    /// `num_ref_idx_l1_default_active_minus1`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_reference_indices_in_list_1_default_active_minus_one: Option<u32>,
    /// `weighted_pred_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) weighted_prediction_flag: Option<bool>,
    /// `weighted_bipred_idc`, two bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) weighted_biprediction_indication: Option<u8>,
    /// `pic_init_qp_minus26`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_initial_quantization_parameter_minus_26: Option<i32>,
    /// `pic_init_qs_minus26`: the initial quantization parameter, less 26, of the SP and SI slices.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_initial_switching_quantization_parameter_minus_26: Option<i32>,
    /// `chroma_qp_index_offset`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_quantization_parameter_index_offset: Option<i32>,
    /// `deblocking_filter_control_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) deblocking_filter_control_present_flag: Option<bool>,
    /// `constrained_intra_pred_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) constrained_intra_prediction_flag: Option<bool>,
    /// `redundant_pic_cnt_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) redundant_picture_count_present_flag: Option<bool>,
    /// `transform_8x8_mode_flag`, the first field that `more_rbsp_data()` announces.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) transform_8_by_8_mode_flag: Option<bool>,
    /// `pic_scaling_matrix_present_flag`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_scaling_matrix_present_flag: Option<bool>,
    /// `pic_scaling_list_present_flag` of each list, bit `i` for list `i`, read once all are read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_scaling_list_present_flags: Option<u16>,
    /// `second_chroma_qp_index_offset`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) second_chroma_quantization_parameter_index_offset: Option<i32>,
  }
  check = super::super::validation::check_picture;
}
