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

//! `H265VideoParameterSetDetails`, the fields of an H.265 video parameter set (ITU-T H.265, section 7.3.2.1).

use super::H265ParameterSetOrigin;
use super::H265VideoParameterSetFields;
use crate::details::parameter_sets::{identifier_accessors, stored_accessors, stored_record};

stored_record! {
  /// The fields of an H.265 video parameter set, `video_parameter_set_rbsp()` (ITU-T H.265, sections 7.3.2.1 and
  /// 7.3.3), each as stored, through its timing and the flag of its extension. A field that the set's branch of the
  /// syntax does not read, or that a cut left out, is absent.
  ///
  /// ```
  /// use cc_media_probe::details::H265Details;
  ///
  /// fn layers(details: &H265Details) -> Option<u8> {
  ///     details.video_parameter_sets().first()?.maximum_layers_minus_one()
  /// }
  /// ```
  H265VideoParameterSetDetails holds H265VideoParameterSetFields<H265ParameterSetOrigin>;
}

impl H265VideoParameterSetDetails {
  /// Where the set was read.
  #[must_use]
  pub fn origin(&self) -> &H265ParameterSetOrigin {
    &self.fields.origin
  }

  identifier_accessors! {
    fields;
    /// `vps_video_parameter_set_id`: the identifier of the set, 0 to 15.
    video_parameter_set_identifier,
  }

  stored_accessors! {
    fields;
    /// `vps_base_layer_internal_flag`: whether the base layer lies in the stream.
    base_layer_internal_flag: bool,
    /// `vps_base_layer_available_flag`: whether the base layer is available.
    base_layer_available_flag: bool,
    /// `vps_max_layers_minus1`: the most layers of a sequence that names the set, less 1.
    maximum_layers_minus_one: u8,
    /// `vps_max_sub_layers_minus1`: the most temporal sub-layers, less 1, 0 to 6.
    maximum_sub_layers_minus_one: u8,
    /// `vps_temporal_id_nesting_flag`: whether inter prediction is restricted so that a decoder can switch up between
    /// sub-layers.
    temporal_identifier_nesting_flag: bool,
    /// `vps_reserved_0xffff_16bits`: `0xFFFF`.
    reserved_ones: u16,
    /// `general_profile_space`: the context of `general_profile_idc`, 0 in this version of the specification.
    profile_space: u8,
    /// `general_tier_flag`: the High tier where set, the Main tier otherwise; at level 8.5, which has no
    /// tier, decoders ignore it.
    tier_flag: bool,
    /// `general_profile_idc`: the profile.
    profile_indication: u8,
    /// `general_profile_compatibility_flag[ j ]`: the profiles that the sequence conforms to, the flag of profile 0 the
    /// highest of the 32 bits.
    profile_compatibility_flags: u32,
    /// `general_progressive_source_flag`: the 48 bits after the compatibility flags: from the highest,
    /// `general_progressive_source_flag`, `general_interlaced_source_flag`, `general_non_packed_constraint_flag` and
    /// `general_frame_only_constraint_flag`, then the 44 bits whose meaning the profile gives.
    constraint_indicator_flags: u64,
    /// `general_level_idc`: 30 times the level.
    level_indication: u8,
    /// `sub_layer_profile_present_flag[ i ]`: the sub-layers whose profile the set states, bit `i` for sub-layer `i`;
    /// the profiles are read past.
    sub_layer_profile_present_flags: u8,
    /// `sub_layer_level_present_flag[ i ]`: the sub-layers whose level the set states, bit `i` for sub-layer `i`; the
    /// levels are read past.
    sub_layer_level_present_flags: u8,
    /// `reserved_zero_2bits[ i ]`: the bits in the places of the sub-layers that the set does not have, two for each, those
    /// of the lowest the highest, up to place 7; read where the set has more than one sub-layer: 0 in this version of the
    /// specification.
    sub_layer_reserved_bits: u16,
    /// `vps_sub_layer_ordering_info_present_flag`: whether the set states the picture buffering of every sub-layer; the
    /// values are read past.
    sub_layer_ordering_information_present_flag: bool,
    /// `vps_max_layer_id`: the largest `nuh_layer_id`.
    maximum_layer_identifier: u8,
    /// `vps_num_layer_sets_minus1`: the layer sets, less 1, 0 to 1023; their layers are read past.
    number_of_layer_sets_minus_one: u32,
    /// `vps_timing_info_present_flag`: whether the timing follows.
    timing_information_present_flag: bool,
    /// `vps_num_units_in_tick`: the units of `vps_time_scale` in a clock tick.
    number_of_units_in_tick: u32,
    /// `vps_time_scale`: the units in a second.
    time_scale: u32,
    /// `vps_poc_proportional_to_timing_flag`: whether the picture order count follows the output times.
    picture_order_count_proportional_to_timing_flag: bool,
    /// `vps_num_ticks_poc_diff_one_minus1`: the clock ticks of a difference of 1 in picture order count, less 1.
    number_of_ticks_picture_order_count_difference_one_minus_one: u32,
    /// `vps_num_hrd_parameters`: the `hrd_parameters()` of the set, which are not read.
    number_of_hypothetical_reference_decoder_parameters: u32,
    /// `vps_extension_flag`: whether extension data follows, which is not read; read where the set holds no
    /// `hrd_parameters()`.
    extension_flag: bool,
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &H265VideoParameterSetFields<H265ParameterSetOrigin> {
    &self.fields
  }
}
