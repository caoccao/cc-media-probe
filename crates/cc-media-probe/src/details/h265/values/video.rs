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

//! The fields of an H.265 video parameter set (ITU-T H.265, sections 7.3.2.1, 7.3.3 and 7.4.3.1), which the parser
//! fills by value and the public record `H265VideoParameterSetDetails` holds, generic over where the set was read.

use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::origin_record;

origin_record! {
  /// The fields of one video parameter set, in their order, through its timing and the flag of its extension: a field
  /// that the set's branch of the syntax does not read is absent, and a cut leaves the fields after it absent. Its
  /// `hrd_parameters()` are not read (the maintainer's choice at plan Phase 4, task 9).
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265VideoParameterSetFields<Origin> {
    /// Where the set was read.
    pub(crate) origin: Origin,
    /// `vps_video_parameter_set_id`: the identifier of the set, 0 to 15.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_parameter_set_identifier: Option<Decimal<u32>>,
    /// `vps_base_layer_internal_flag`: whether the base layer lies in the stream.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) base_layer_internal_flag: Option<bool>,
    /// `vps_base_layer_available_flag`: whether the base layer is available.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) base_layer_available_flag: Option<bool>,
    /// `vps_max_layers_minus1`: the most layers of a sequence that names the set, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_layers_minus_one: Option<u8>,
    /// `vps_max_sub_layers_minus1`: the most temporal sub-layers, less 1, 0 to 6.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_sub_layers_minus_one: Option<u8>,
    /// `vps_temporal_id_nesting_flag`: whether inter prediction is restricted so that a decoder can switch up between
    /// sub-layers.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) temporal_identifier_nesting_flag: Option<bool>,
    /// `vps_reserved_0xffff_16bits`: `0xFFFF`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_ones: Option<u16>,
    /// `general_profile_space`: the context of `general_profile_idc`, 0 in this version of the specification.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_space: Option<u8>,
    /// `general_tier_flag`: the High tier where set, the Main tier otherwise.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) tier_flag: Option<bool>,
    /// `general_profile_idc`: the profile.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_indication: Option<u8>,
    /// `general_profile_compatibility_flag[ j ]`: the profiles that the sequence conforms to, the flag of profile 0 the
    /// highest of the 32 bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_compatibility_flags: Option<u32>,
    /// `general_progressive_source_flag`: the 48 bits after the compatibility flags: from the highest,
    /// `general_progressive_source_flag`, `general_interlaced_source_flag`, `general_non_packed_constraint_flag` and
    /// `general_frame_only_constraint_flag`, then the 44 bits whose meaning the profile gives.
    /// The form writes them as a decimal string, as it does every integer that a detail stores at 64 bits
    /// (`json-output.md` section 5.5).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) constraint_indicator_flags: Option<u64>,
    /// `general_level_idc`: 30 times the level.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level_indication: Option<u8>,
    /// `sub_layer_profile_present_flag[ i ]`: the sub-layers whose profile the set states, bit `i` for sub-layer `i`;
    /// the profiles are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_profile_present_flags: Option<u8>,
    /// `sub_layer_level_present_flag[ i ]`: the sub-layers whose level the set states, bit `i` for sub-layer `i`; the
    /// levels are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_level_present_flags: Option<u8>,
    /// `reserved_zero_2bits[ i ]`: the bits in the places of the sub-layers that the set does not have, two for each, those
    /// of the lowest the highest, up to place 7; read where the set has more than one sub-layer: 0 in this version of the
    /// specification.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_reserved_bits: Option<u16>,
    /// `vps_sub_layer_ordering_info_present_flag`: whether the set states the picture buffering of every sub-layer; the
    /// values are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_layer_ordering_information_present_flag: Option<bool>,
    /// `vps_max_layer_id`: the largest `nuh_layer_id`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_layer_identifier: Option<u8>,
    /// `vps_num_layer_sets_minus1`: the layer sets, less 1, 0 to 1023; their layers are read past.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_layer_sets_minus_one: Option<u32>,
    /// `vps_timing_info_present_flag`: whether the timing follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) timing_information_present_flag: Option<bool>,
    /// `vps_num_units_in_tick`: the units of `vps_time_scale` in a clock tick.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_units_in_tick: Option<u32>,
    /// `vps_time_scale`: the units in a second.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) time_scale: Option<u32>,
    /// `vps_poc_proportional_to_timing_flag`: whether the picture order count follows the output times.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_order_count_proportional_to_timing_flag: Option<bool>,
    /// `vps_num_ticks_poc_diff_one_minus1`: the clock ticks of a difference of 1 in picture order count, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_ticks_picture_order_count_difference_one_minus_one: Option<u32>,
    /// `vps_num_hrd_parameters`: the `hrd_parameters()` of the set, which are not read.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_hypothetical_reference_decoder_parameters: Option<u32>,
    /// `vps_extension_flag`: whether extension data follows, which is not read; read where the set holds no
    /// `hrd_parameters()`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) extension_flag: Option<bool>,
  }
  check = super::super::validation::check_video;
}
