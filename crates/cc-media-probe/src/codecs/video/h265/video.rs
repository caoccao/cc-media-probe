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

//! ITU-T H.265, section 7.3.2.1: `video_parameter_set_rbsp()`, each field kept as it is read, through its timing. Its
//! `hrd_parameters()` and its extension, which nothing that the details keep needs, are not read (the maintainer's
//! choice at plan Phase 4, task 9), so that a set without either ends at its trailing bits, and one with them where
//! they start, once the bits after that hold them at their fewest and the unit's last bytes are some that a NAL unit
//! holds (section 7.4.2).

use super::profile::{ordering, profile_tier_level, within_sub_layers};
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h265::H265VideoParameterSetFields;
use crate::details::h265::constants::{LAYER_BITS, RESERVED_ONES_BITS, SUB_LAYER_COUNT_BITS, VIDEO_IDENTIFIER_BITS};
use crate::details::h265::layout::video_items;
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::constants::TICK_BITS;
use crate::details::parameter_sets::layout::fewest_bits;

/// A video parameter set's fields as the parser keeps them, without the origin that the details give.
pub(crate) type Video = H265VideoParameterSetFields<()>;

/// The fewest bits that the fields of `fields` not read take.
pub(super) fn fewest(fields: &Video) -> u64 {
  fewest_bits(|visit| video_items(fields, visit))
}

/// Reads the fields of a video parameter set's payload into `fields`.
pub(super) fn video(rbsp: &mut Rbsp<'_>, fields: &mut Video) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &fewest,
  };
  let identifier = reading.rbsp.bits(VIDEO_IDENTIFIER_BITS)?; // vps_video_parameter_set_id
  reading.fields.video_parameter_set_identifier = Some(Decimal(identifier));
  reading.room()?;
  reading.flag(|fields| &mut fields.base_layer_internal_flag)?; // vps_base_layer_internal_flag
  reading.flag(|fields| &mut fields.base_layer_available_flag)?; // vps_base_layer_available_flag
  reading.bits(LAYER_BITS, |fields| &mut fields.maximum_layers_minus_one)?; // vps_max_layers_minus1
  // vps_max_sub_layers_minus1
  let sub_layers = reading.bits(SUB_LAYER_COUNT_BITS, |fields| &mut fields.maximum_sub_layers_minus_one)?;
  let sub_layers = within_sub_layers(sub_layers)?;
  reading.flag(|fields| &mut fields.temporal_identifier_nesting_flag)?; // vps_temporal_id_nesting_flag
  reading.bits(RESERVED_ONES_BITS, |fields| &mut fields.reserved_ones)?; // vps_reserved_0xffff_16bits
  profile_tier_level(&mut reading, sub_layers)?;
  // vps_sub_layer_ordering_info_present_flag
  ordering(
    &mut reading,
    |fields| &mut fields.sub_layer_ordering_information_present_flag,
    sub_layers,
  )?;
  let layers = reading.bits(LAYER_BITS, |fields| &mut fields.maximum_layer_identifier)?; // vps_max_layer_id
  let sets = reading.unsigned(|fields| &mut fields.number_of_layer_sets_minus_one)?; // vps_num_layer_sets_minus1
  for _ in 0..sets {
    reading.rbsp.bits::<u64>(u32::from(layers).saturating_add(1))?; // layer_id_included_flag[ i ][ j ]
  }
  // vps_timing_info_present_flag
  if reading.flag(|fields| &mut fields.timing_information_present_flag)? {
    reading.bits(TICK_BITS, |fields| &mut fields.number_of_units_in_tick)?; // vps_num_units_in_tick
    reading.bits(TICK_BITS, |fields| &mut fields.time_scale)?; // vps_time_scale
    // vps_poc_proportional_to_timing_flag
    if reading.flag(|fields| &mut fields.picture_order_count_proportional_to_timing_flag)? {
      // vps_num_ticks_poc_diff_one_minus1
      reading.unsigned(|fields| &mut fields.number_of_ticks_picture_order_count_difference_one_minus_one)?;
    }
    // vps_num_hrd_parameters
    let decoders = reading.unsigned(|fields| &mut fields.number_of_hypothetical_reference_decoder_parameters)?;
    if decoders > 0 {
      return reading.rbsp.deferred();
    }
  }
  // vps_extension_flag
  if reading.flag(|fields| &mut fields.extension_flag)? {
    return reading.rbsp.deferred();
  }
  reading.rbsp.trailing()
}
