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

//! ITU-T H.266, section 7.3.5: the timing of a sequence parameter set, `general_timing_hrd_parameters( )` and
//! `ols_timing_hrd_parameters( )`: the clock, the two flags that announce buffers, and the picture rate of the highest
//! sublayer, whose pictures are all of the stream. The buffers and the lower sublayers are read past, and a
//! `hrd_cpb_cnt_minus1` above 31 makes the set malformed there.

use super::constants::{
  BUFFER_CODES, LARGEST_BUFFER_COUNT_MINUS_ONE, SCALE_BITS, TICK_DIVISOR_BITS, UNIT_BUFFER_CODES,
};
use super::sequence::SequenceReading;
use super::tools::within;
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::details::parameter_sets::constants::TICK_BITS;

/// What the fields that the sublayers share say of the buffers of each.
#[derive(Clone, Copy, Default)]
struct Buffers {
  /// The lists of buffers of a sublayer: those of the NAL units and those of the VCL NAL units.
  lists: u32,
  /// `hrd_cpb_cnt_minus1`.
  count: u32,
  /// `general_du_hrd_params_present_flag`.
  units: bool,
}

/// Reads the timing of a set of `sublayers` + 1 sublayers behind `sps_timing_hrd_params_present_flag`.
pub(super) fn timing(reading: &mut SequenceReading<'_, '_>, sublayers: u8) -> Result<(), Halt> {
  // sps_timing_hrd_params_present_flag
  if !reading.flag(|fields| &mut fields.timing_parameters_present_flag)? {
    return Ok(());
  }
  reading.bits(TICK_BITS, |fields| &mut fields.number_of_units_in_tick)?; // num_units_in_tick
  reading.bits(TICK_BITS, |fields| &mut fields.time_scale)?; // time_scale
  // general_nal_hrd_params_present_flag, then general_vcl_hrd_params_present_flag
  let network = reading.flag(|fields| &mut fields.network_abstraction_layer_parameters_present_flag)?;
  let video = reading.flag(|fields| &mut fields.video_coding_layer_parameters_present_flag)?;
  let lists = u32::from(network).saturating_add(u32::from(video));
  let buffers = if lists > 0 {
    common(reading.rbsp, lists)?
  } else {
    Buffers::default()
  };
  // sps_sublayer_cpb_params_present_flag
  if sublayers > 0 && reading.rbsp.flag()? {
    for _ in 0..sublayers {
      lower_sublayer(reading.rbsp, buffers)?;
    }
  }
  // fixed_pic_rate_general_flag[ i ], then fixed_pic_rate_within_cvs_flag[ i ]
  let fixed = reading.flag(|fields| &mut fields.fixed_picture_rate_general_flag)?
    || reading.flag(|fields| &mut fields.fixed_picture_rate_within_sequence_flag)?;
  if fixed {
    // elemental_duration_in_tc_minus1[ i ]
    reading.unsigned(|fields| &mut fields.elemental_duration_in_ticks_minus_one)?;
  }
  delivery(reading.rbsp, buffers, fixed)
}

/// The fields after the two flags of `general_timing_hrd_parameters( )` where either is 1.
fn common(rbsp: &mut Rbsp<'_>, lists: u32) -> Result<Buffers, Halt> {
  rbsp.flag()?; // general_same_pic_timing_in_all_ols_flag
  let units = rbsp.flag()?; // general_du_hrd_params_present_flag
  if units {
    rbsp.bits::<u8>(TICK_DIVISOR_BITS)?; // tick_divisor_minus2
  }
  rbsp.bits::<u8>(SCALE_BITS)?; // bit_rate_scale
  rbsp.bits::<u8>(SCALE_BITS)?; // cpb_size_scale
  if units {
    rbsp.bits::<u8>(SCALE_BITS)?; // cpb_size_du_scale
  }
  let count = within(rbsp.unsigned()?, LARGEST_BUFFER_COUNT_MINUS_ONE)?; // hrd_cpb_cnt_minus1
  Ok(Buffers { lists, count, units })
}

/// Reads past the fields of a sublayer below the highest.
fn lower_sublayer(rbsp: &mut Rbsp<'_>, buffers: Buffers) -> Result<(), Halt> {
  // fixed_pic_rate_general_flag[ i ], then fixed_pic_rate_within_cvs_flag[ i ]
  let fixed = rbsp.flag()? || rbsp.flag()?;
  if fixed {
    rbsp.unsigned()?; // elemental_duration_in_tc_minus1[ i ]
  }
  delivery(rbsp, buffers, fixed)
}

/// Reads past `low_delay_hrd_flag[ i ]`, of a sublayer of one buffer whose rate is not `fixed`, and its buffers
/// (section 7.3.5.3).
fn delivery(rbsp: &mut Rbsp<'_>, buffers: Buffers, fixed: bool) -> Result<(), Halt> {
  if !fixed && buffers.lists > 0 && buffers.count == 0 {
    rbsp.flag()?; // low_delay_hrd_flag[ i ]
  }
  let codes = if buffers.units { UNIT_BUFFER_CODES } else { BUFFER_CODES };
  let each = buffers.lists.saturating_mul(buffers.count.saturating_add(1));
  for _ in 0..each {
    for _ in 0..codes {
      // bit_rate_value_minus1, cpb_size_value_minus1, cpb_size_du_value_minus1 and bit_rate_du_value_minus1
      rbsp.unsigned()?;
    }
    rbsp.flag()?; // cbr_flag[ subLayerId ][ j ]
  }
  Ok(())
}
