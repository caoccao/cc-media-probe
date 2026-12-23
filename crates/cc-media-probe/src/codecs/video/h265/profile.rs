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

//! ITU-T H.265, sections 7.3.3, 7.3.2.1 and 7.3.2.2.1: `profile_tier_level( )` and the picture buffering of the
//! sub-layers, which a video and a sequence parameter set read alike (R36). The general profile, tier and level are
//! kept, with the sub-layers whose own the set states and the reserved bits of those that it does not have, and the rest
//! is read past.

use super::constants::{CONSTRAINT_HALF_BITS, PROFILE_HALF_BITS};
use crate::codecs::video::parameter_sets::rbsp::Halt;
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h265::constants::{
  COMPATIBILITY_BITS, CONSTRAINT_BITS, LARGEST_SUB_LAYERS_MINUS_ONE, PROFILE_BITS, PROFILE_SPACE_BITS,
};
use crate::details::h265::layout::reserved_places_bits;
use crate::details::parameter_sets::ProfileTierLevel;
use crate::details::parameter_sets::constants::BYTE_BITS;

/// Reads `profile_tier_level( 1, sub_layers )`, `sub_layers` the set's temporal sub-layers less 1: more than the
/// specification allows, whose loops run past the storage of the details, are malformed.
pub(super) fn profile_tier_level<Fields: ProfileTierLevel>(
  reading: &mut Reading<'_, '_, Fields>,
  sub_layers: u8,
) -> Result<(), Halt> {
  reading.bits(PROFILE_SPACE_BITS, Fields::profile_space)?; // general_profile_space
  reading.flag(Fields::tier_flag)?; // general_tier_flag
  reading.bits(PROFILE_BITS, Fields::profile_indication)?; // general_profile_idc
  reading.bits(COMPATIBILITY_BITS, Fields::profile_compatibility_flags)?; // general_profile_compatibility_flag[ j ]
  // general_progressive_source_flag to general_inbld_flag or general_reserved_zero_bit
  reading.bits(CONSTRAINT_BITS, Fields::constraint_indicator_flags)?;
  reading.bits(BYTE_BITS, Fields::level_indication)?; // general_level_idc
  if sub_layers == 0 {
    return Ok(());
  }
  let (mut profiles, mut levels) = (0_u8, 0_u8);
  for layer in 0..sub_layers {
    let bit = 1_u8.wrapping_shl(u32::from(layer));
    if reading.rbsp.flag()? {
      profiles |= bit; // sub_layer_profile_present_flag[ i ]
    }
    if reading.rbsp.flag()? {
      levels |= bit; // sub_layer_level_present_flag[ i ]
    }
  }
  *Fields::sub_layer_profile_present_flags(reading.fields) = Some(profiles);
  *Fields::sub_layer_level_present_flags(reading.fields) = Some(levels);
  reading.room()?;
  reading.bits(reserved_places_bits(sub_layers.into()), Fields::sub_layer_reserved_bits)?; // reserved_zero_2bits[ i ]
  for layer in 0..sub_layers {
    let bit = 1_u8.wrapping_shl(u32::from(layer));
    if profiles & bit != 0 {
      // sub_layer_profile_space[ i ] to sub_layer_inbld_flag[ i ] or sub_layer_reserved_zero_bit[ i ]
      reading.rbsp.bits::<u64>(PROFILE_HALF_BITS)?;
      reading.rbsp.bits::<u64>(CONSTRAINT_HALF_BITS)?;
    }
    if levels & bit != 0 {
      reading.rbsp.bits::<u8>(BYTE_BITS)?; // sub_layer_level_idc[ i ]
    }
  }
  Ok(())
}

/// `sub_layers`, a set's `max_sub_layers_minus1`, malformed beyond 6 (sections 7.4.3.1 and 7.4.3.2.1).
pub(super) fn within_sub_layers(sub_layers: u8) -> Result<u8, Halt> {
  if sub_layers > LARGEST_SUB_LAYERS_MINUS_ONE {
    Err(Halt::Malformed)
  } else {
    Ok(sub_layers)
  }
}

/// Reads the flag that `slot` keeps, whether every sub-layer states its picture buffering, then past the three codes of
/// each that does: all of them, or the highest alone.
pub(super) fn ordering<Fields>(
  reading: &mut Reading<'_, '_, Fields>,
  slot: fn(&mut Fields) -> &mut Option<bool>,
  sub_layers: u8,
) -> Result<(), Halt> {
  let first = if reading.flag(slot)? { 0 } else { sub_layers };
  for _ in first..=sub_layers {
    reading.rbsp.unsigned()?; // max_dec_pic_buffering_minus1[ i ]
    reading.rbsp.unsigned()?; // max_num_reorder_pics[ i ]
    reading.rbsp.unsigned()?; // max_latency_increase_plus1[ i ]
  }
  Ok(())
}
