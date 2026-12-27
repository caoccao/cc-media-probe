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

//! One H.264 picture parameter set (ITU-T H.264, section 7.3.2.2), with where it was read.

use super::{H264ParameterSetOrigin, H264PictureParameterSetFields};
use crate::details::parameter_sets::{identifier_accessors, stored_accessors};

/// One picture parameter set NAL unit read, with where it was read (ITU-T H.264, sections 7.3.1 and 7.3.2.2): its
/// fields as stored, each absent where the set's branch of the syntax does not read it or where a cut fell before it.
/// The set's own identifier comes first, so a set cut short can keep it without the sequence parameter set that it
/// names (`api.md` section 11.5).
///
/// ```
/// use cc_media_probe::details::H264Details;
///
/// fn links(details: &H264Details) -> Vec<(u32, Option<u32>)> {
///     details
///         .picture_parameter_sets()
///         .iter()
///         .filter_map(|set| Some((set.picture_parameter_set_identifier()?, set.sequence_parameter_set_identifier())))
///         .collect()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct H264PictureParameterSetDetails {
  fields: H264PictureParameterSetFields<H264ParameterSetOrigin>,
}

impl H264PictureParameterSetDetails {
  /// Where the set was read: the configuration record, the stream's own data or a linked parameter-set track.
  #[must_use]
  pub fn origin(&self) -> &H264ParameterSetOrigin {
    &self.fields.origin
  }

  identifier_accessors! {
    fields;
    /// `pic_parameter_set_id`, the set's identifier, 0 to 255.
    picture_parameter_set_identifier,
    /// `seq_parameter_set_id`: the identifier of the sequence parameter set that the set names.
    sequence_parameter_set_identifier,
  }

  stored_accessors! {
    fields;
    /// The NAL unit header's `nal_ref_idc`, which a parameter set does not set to 0 (section 7.4.1).
    network_abstraction_layer_reference_indication: u8,
    /// `entropy_coding_mode_flag`: CABAC where set, CAVLC otherwise.
    entropy_coding_mode_flag: bool,
    /// `bottom_field_pic_order_in_frame_present_flag`.
    bottom_field_picture_order_in_frame_present_flag: bool,
    /// `num_slice_groups_minus1`.
    number_of_slice_groups_minus_one: u32,
    /// `slice_group_map_type`, read where there is more than one slice group.
    slice_group_map_type: u32,
    /// `slice_group_change_direction_flag`, read for the map types 3 to 5.
    slice_group_change_direction_flag: bool,
    /// `slice_group_change_rate_minus1`, read for the map types 3 to 5.
    slice_group_change_rate_minus_one: u32,
    /// `pic_size_in_map_units_minus1`, read for the map type 6.
    picture_size_in_map_units_minus_one: u32,
    /// `num_ref_idx_l0_default_active_minus1`.
    number_of_reference_indices_in_list_0_default_active_minus_one: u32,
    /// `num_ref_idx_l1_default_active_minus1`.
    number_of_reference_indices_in_list_1_default_active_minus_one: u32,
    /// `weighted_pred_flag`.
    weighted_prediction_flag: bool,
    /// `weighted_bipred_idc`.
    weighted_biprediction_indication: u8,
    /// `pic_init_qp_minus26`.
    picture_initial_quantization_parameter_minus_26: i32,
    /// `pic_init_qs_minus26`: the initial quantization parameter, less 26, of the SP and SI slices.
    picture_initial_switching_quantization_parameter_minus_26: i32,
    /// `chroma_qp_index_offset`.
    chroma_quantization_parameter_index_offset: i32,
    /// `deblocking_filter_control_present_flag`.
    deblocking_filter_control_present_flag: bool,
    /// `constrained_intra_pred_flag`.
    constrained_intra_prediction_flag: bool,
    /// `redundant_pic_cnt_present_flag`.
    redundant_picture_count_present_flag: bool,
    /// `transform_8x8_mode_flag`, absent where the set ends before the fields that `more_rbsp_data()` announces.
    transform_8_by_8_mode_flag: bool,
    /// `pic_scaling_matrix_present_flag`.
    picture_scaling_matrix_present_flag: bool,
    /// `pic_scaling_list_present_flag` of each list, bit `i` for list `i`; the lists themselves are passed over.
    picture_scaling_list_present_flags: u16,
    /// `second_chroma_qp_index_offset`.
    second_chroma_quantization_parameter_index_offset: i32,
  }

  /// The record of `fields`, which the parser read or the form gave.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(fields: H264PictureParameterSetFields<H264ParameterSetOrigin>) -> Self {
    Self { fields }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &H264PictureParameterSetFields<H264ParameterSetOrigin> {
    &self.fields
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.11).
#[cfg(feature = "serde")]
impl serde::Serialize for H264PictureParameterSetDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.fields.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for H264PictureParameterSetDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    H264PictureParameterSetFields::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for H264PictureParameterSetDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}
