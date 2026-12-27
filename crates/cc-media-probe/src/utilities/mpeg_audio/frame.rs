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

//! MPEG audio and ADTS frame sizes shared by detection and codec headers. ISO/IEC 11172-3 sections 2 to 5,
//! 13818-3 section 2 and 13818-7 section 2 of the project descriptions.

use super::constants::{
  ADTS_BLOCK_CHECK_LENGTH, ADTS_BLOCK_POSITION_LENGTH, ADTS_FIXED_HEADER_LENGTH, ADTS_PROTECTED_HEADER_LENGTH,
  LAYER_ONE, LAYER_ONE_FACTOR, LAYER_ONE_SLOT, LAYER_THREE, LAYER_TWO, LAYER_TWO_MONO_RATES, LAYER_TWO_STEREO_RATES,
  LOW_RATE_LAYER_THREE_FACTOR, MPEG_AUDIO_BIT_RATES, MPEG_AUDIO_SAMPLE_RATES, MPEG_ONE, MPEG_ONE_LAYER_ONE,
  MPEG_ONE_LAYER_THREE, MPEG_ONE_LAYER_TWO, MPEG_TWO, MPEG_TWO_HALF, MPEG_TWO_LAYER_ONE, MPEG_TWO_LAYERS_TWO_AND_THREE,
  ONE_BYTE_SLOT_FACTOR, RATES_PER_KILOBIT, SINGLE_CHANNEL,
};

/// The length of a frame of a header at the bit rate `index` with `padding`: `4 × (floor(12 × R / f) + p)` in Layer
/// I, `floor(144 × R / f) + p` in Layers II and III, and `floor(72 × R / f) + p` in MPEG-2 Layer III.
pub(crate) fn frame_length(version: u32, layer: u32, rate: u32, index: u32, padding: u32) -> Option<usize> {
  let bits_per_second = bit_rate(version, layer, index)?;
  let samples_per_second = sample_rate(version, rate)?;
  if version == MPEG_TWO_HALF && layer == LAYER_THREE {
    return None;
  }
  let length = if layer == LAYER_ONE {
    LAYER_ONE_FACTOR
      .checked_mul(bits_per_second)?
      .checked_div(samples_per_second)?
      .checked_add(padding)?
      .checked_mul(LAYER_ONE_SLOT)?
  } else {
    let factor = if version == MPEG_TWO && layer == LAYER_THREE {
      LOW_RATE_LAYER_THREE_FACTOR
    } else {
      ONE_BYTE_SLOT_FACTOR
    };
    factor
      .checked_mul(bits_per_second)?
      .checked_div(samples_per_second)?
      .checked_add(padding)?
  };
  usize::try_from(length).ok()
}

/// The bit rate in kilobits per second of `index`, from the column of `version` and `layer`.
fn kilobits(version: u32, layer: u32, index: u32) -> Option<u32> {
  let column = match (version == MPEG_ONE, layer) {
    (true, LAYER_ONE) => MPEG_ONE_LAYER_ONE,
    (true, LAYER_TWO) => MPEG_ONE_LAYER_TWO,
    (true, LAYER_THREE) => MPEG_ONE_LAYER_THREE,
    (false, LAYER_ONE) => MPEG_TWO_LAYER_ONE,
    (false, LAYER_TWO | LAYER_THREE) => MPEG_TWO_LAYERS_TWO_AND_THREE,
    _ => return None,
  };
  let row = usize::try_from(index).ok()?.checked_sub(1)?;
  MPEG_AUDIO_BIT_RATES.get(row)?.get(column).copied()
}

/// ISO/IEC 11172-3 description section 4 and 13818-3 section 2. Reserved fields have no rate.
pub(crate) fn sample_rate(version: u32, index: u32) -> Option<u32> {
  let row = match version {
    MPEG_ONE => MPEG_AUDIO_SAMPLE_RATES.first()?,
    MPEG_TWO => MPEG_AUDIO_SAMPLE_RATES.get(1)?,
    MPEG_TWO_HALF => MPEG_AUDIO_SAMPLE_RATES.last()?,
    _ => return None,
  };
  row.get(usize::try_from(index).ok()?).copied()
}

/// ISO/IEC 11172-3 description section 3. This is the rate of one frame only.
pub(crate) fn bit_rate(version: u32, layer: u32, index: u32) -> Option<u32> {
  if !matches!(version, MPEG_ONE | MPEG_TWO | MPEG_TWO_HALF) {
    return None;
  }
  kilobits(version, layer, index)?.checked_mul(RATES_PER_KILOBIT)
}

/// ISO/IEC 11172-3 description section 3. Only Layer II of MPEG-1 restricts the mode.
pub(crate) fn mode_allows_rate(version: u32, layer: u32, index: u32, mode: u32) -> bool {
  let refused = if mode == SINGLE_CHANNEL {
    LAYER_TWO_STEREO_RATES
  } else {
    LAYER_TWO_MONO_RATES
  };
  version != MPEG_ONE
    || layer != LAYER_TWO
    || kilobits(version, layer, index).is_none_or(|rate| !refused.contains(&rate))
}

/// The least `frame_length` of a frame: the header, and in a protected frame its CRC, or with several raw data blocks
/// the position of each block after the first, a header CRC and a CRC of each block, each of two bytes (the
/// description's section 2, `multimedia-wiki-adts`, the 16-bit "CRC check", and `uspto-us-7039850`, the syntax of
/// `adts_header_error_check()`, whose `raw_data_block_position` has 16 bits).
pub(crate) fn least_adts_length(unprotected: u32, blocks: u32) -> usize {
  if unprotected == 1 {
    return ADTS_FIXED_HEADER_LENGTH;
  }
  if blocks == 0 {
    return ADTS_PROTECTED_HEADER_LENGTH;
  }
  let blocks = usize::try_from(blocks).unwrap_or_default();
  let positions = blocks.saturating_mul(ADTS_BLOCK_POSITION_LENGTH);
  let block_checks = blocks.saturating_add(1).saturating_mul(ADTS_BLOCK_CHECK_LENGTH);
  ADTS_PROTECTED_HEADER_LENGTH
    .saturating_add(positions)
    .saturating_add(block_checks)
}
