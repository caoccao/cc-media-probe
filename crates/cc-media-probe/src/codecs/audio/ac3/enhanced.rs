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

//! ETSI TS 102 366 annex E section E.1.2.2: E-AC-3's bit stream information after `bsid`. The details keep
//! `dialnorm`, `dialnorm2`, `chanmap` and the `bsmod` of the informational metadata; the other fields are passed over
//! (the maintainer's choice at plan Phase 4, task 5).

use super::super::bits::Bits;
use super::super::record::Stop;
use super::constants::{
  BLOCK_MIXING_BITS, BLOCKS, BYTE_FIELD_BITS, ENHANCED_PRODUCTION_BITS, LOW_FREQUENCY_MIX_BITS, MIX_LEVEL_CODE_BITS,
  MIXING_LENGTH_BITS, MIXING_LENGTH_OFFSET, PAN_BITS, PROGRAM_SCALE_BITS, SECOND_MIXING_BITS, THIRD_MIXING_BITS,
  THIRD_MIXING_OPTION,
};
use crate::details::ac3::constants::{
  BIT_STREAM_MODE_BITS, BOTH_SURROUNDS, CONVERTED, DIALOGUE_NORMALIZATION_BITS, FIELD_PAIR, MODE_BITS, SIX_BLOCKS,
  STEREO_MODE, SURROUND_FLAG,
};
use crate::details::enhanced_ac3::EnhancedAc3SubstreamValues;
use crate::details::enhanced_ac3::constants::{CHANNEL_MAP_BITS, DEPENDENT};
use crate::utilities::ac3::constants::{AC3_CODE_BITS, AC3_RESERVED_RATE};

/// The values of the fixed part that the rest of the bit stream information depends on.
#[derive(Clone, Copy)]
struct Fixed {
  kind: u8,
  mode: u8,
  low_frequency: bool,
  rate: u8,
  blocks: u8,
}

/// The bit stream information after `bsid` of a substream whose fixed part `start` read (section E.1.2.2).
pub(super) fn information(bits: &mut Bits<'_>, substream: &mut EnhancedAc3SubstreamValues) -> Result<(), Stop> {
  let fixed = Fixed {
    kind: substream.stream_type.unwrap_or_default(),
    mode: substream.audio_coding_mode.unwrap_or_default(),
    low_frequency: substream.low_frequency_effects.unwrap_or_default(),
    rate: substream.sample_rate_code.unwrap_or_default(),
    blocks: substream.block_count_code.unwrap_or_default(),
  };
  substream.dialogue_normalization = Some(bits.read(DIALOGUE_NORMALIZATION_BITS)?); // dialnorm
  bits.optional(BYTE_FIELD_BITS)?; // compre, compr
  if fixed.mode == 0 {
    substream.second_dialogue_normalization = Some(bits.read(DIALOGUE_NORMALIZATION_BITS)?); // dialnorm2
    bits.optional(BYTE_FIELD_BITS)?; // compr2e, compr2
  }
  if fixed.kind == DEPENDENT && bits.flag()? {
    // chanmape
    substream.channel_map = Some(bits.read(CHANNEL_MAP_BITS)?); // chanmap
  }
  if bits.flag()? {
    // mixmdate
    mixing(bits, fixed)?;
  }
  if bits.flag()? {
    // infomdate
    substream.bit_stream_mode = Some(bits.read(BIT_STREAM_MODE_BITS)?); // bsmod
    informational(bits, fixed)?;
  }
  if fixed.kind == 0 && fixed.blocks != SIX_BLOCKS {
    bits.skip(1)?; // convsync
  }
  if fixed.kind == CONVERTED {
    // blkid, which six blocks imply
    if fixed.blocks == SIX_BLOCKS || bits.flag()? {
      bits.skip(AC3_CODE_BITS)?; // frmsizecod
    }
  }
  super::syntax::additional(bits)
}

/// The mixing metadata (section E.1.2.2).
fn mixing(bits: &mut Bits<'_>, fixed: Fixed) -> Result<(), Stop> {
  let mode = fixed.mode;
  if mode > STEREO_MODE {
    bits.skip(MODE_BITS)?; // dmixmod
  }
  if mode & 1 == 1 && mode > STEREO_MODE {
    bits.skip(MIX_LEVEL_CODE_BITS.saturating_mul(FIELD_PAIR))?; // ltrtcmixlev, lorocmixlev
  }
  if mode & SURROUND_FLAG != 0 {
    bits.skip(MIX_LEVEL_CODE_BITS.saturating_mul(FIELD_PAIR))?; // ltrtsurmixlev, lorosurmixlev
  }
  if fixed.low_frequency {
    bits.optional(LOW_FREQUENCY_MIX_BITS)?; // lfemixlevcode, lfemixlevcod
  }
  if fixed.kind != 0 {
    return Ok(());
  }
  bits.optional(PROGRAM_SCALE_BITS)?; // pgmscle, pgmscl
  if mode == 0 {
    bits.optional(PROGRAM_SCALE_BITS)?; // pgmscl2e, pgmscl2
  }
  bits.optional(PROGRAM_SCALE_BITS)?; // extpgmscle, extpgmscl
  let definition: u8 = bits.read(MODE_BITS)?; // mixdef
  match definition {
    0 => {}
    1 => bits.skip(SECOND_MIXING_BITS)?, // premixcmpsel, drcsrc, premixcmpscl
    THIRD_MIXING_OPTION => bits.skip(THIRD_MIXING_BITS)?, // mixdata
    _ => {
      // mixdeflen, then the mixing data of mixdeflen + 2 bytes, its fill included (sections E.1.3.1.22 and
      // E.1.3.1.52)
      let length: u32 = bits.read(MIXING_LENGTH_BITS)?;
      bits.skip(length.saturating_add(MIXING_LENGTH_OFFSET).saturating_mul(u8::BITS))?;
    }
  }
  if mode < STEREO_MODE {
    bits.optional(PAN_BITS)?; // paninfoe, panmean, paninfo
    if mode == 0 {
      bits.optional(PAN_BITS)?; // paninfo2e, panmean2, paninfo2
    }
  }
  if bits.flag()? {
    // frmmixcfginfoe
    if fixed.blocks == 0 {
      bits.skip(BLOCK_MIXING_BITS)?; // blkmixcfginfo[0]
    } else {
      let count = BLOCKS.get(usize::from(fixed.blocks)).copied().unwrap_or_default();
      for _ in 0..count {
        bits.optional(BLOCK_MIXING_BITS)?; // blkmixcfginfoe, blkmixcfginfo[blk]
      }
    }
  }
  Ok(())
}

/// The informational metadata after `bsmod` (section E.1.2.2).
fn informational(bits: &mut Bits<'_>, fixed: Fixed) -> Result<(), Stop> {
  bits.skip(1)?; // copyrightb
  bits.skip(1)?; // origbs
  if fixed.mode == STEREO_MODE {
    bits.skip(MODE_BITS.saturating_mul(FIELD_PAIR))?; // dsurmod, dheadphonmod
  }
  if fixed.mode >= BOTH_SURROUNDS {
    bits.skip(MODE_BITS)?; // dsurexmod
  }
  bits.optional(ENHANCED_PRODUCTION_BITS)?; // audprodie, mixlevel, roomtyp, adconvtyp
  if fixed.mode == 0 {
    bits.optional(ENHANCED_PRODUCTION_BITS)?; // audprodi2e, mixlevel2, roomtyp2, adconvtyp2
  }
  if u32::from(fixed.rate) < AC3_RESERVED_RATE {
    bits.skip(1)?; // sourcefscod
  }
  Ok(())
}
