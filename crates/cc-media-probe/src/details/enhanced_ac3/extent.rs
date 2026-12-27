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

//! ETSI TS 102 366 annex E sections E.1.2.2 and E.1.3.1.3: the fewest bits that an E-AC-3 syncframe's header takes,
//! through each field that the details keep and in whole, which the syncframe that its `frmsiz` declares must hold,
//! as the review of revision 180 asked. The fields that the details do not keep count at their shortest: a flag that
//! is clear, and no optional field after it.

use super::EnhancedAc3SubstreamValues;
use super::constants::{CHANNEL_MAP_BITS, DEPENDENT};
use crate::details::Shape;
use crate::details::ac3::constants::{
  BIT_STREAM_MODE_BITS, BOTH_SURROUNDS, CONVERTED, DIALOGUE_NORMALIZATION_BITS, ENHANCED_SYNCHRONIZED_BITS, FIELD_PAIR,
  MODE_BITS, SIX_BLOCKS, STEREO_MODE,
};
use crate::utilities::ac3::constants::{AC3_CODE_BITS, AC3_RESERVED_RATE, AC3_SYNCHRONIZATION_BITS};

/// The shape of an E-AC-3 syncframe's header, whose fields have the shape `shape` in their order, as the size that its
/// `frmsiz` declares allows: the fields through `bsid`, which the header keeps together, may run past it, or leave no
/// room for `dialnorm` after them, only as the last fields of a malformed header; a later field never runs past it;
/// and a header too long for it in whole is cut.
pub(super) fn fit(substream: &EnhancedAc3SubstreamValues, shape: Shape) -> Shape {
  let Some(size) = substream.frame_size else {
    return shape;
  };
  let declared = u32::from(size).saturating_add(1).saturating_mul(u16::BITS);
  let (kept, whole) = least(substream);
  if substream.dialogue_normalization.is_none() {
    return if dialogue_end() > declared {
      Shape::Malformed
    } else {
      shape
    };
  }
  if kept > declared {
    Shape::Invalid
  } else if shape == Shape::Complete && whole > declared {
    Shape::Prefix
  } else {
    shape
  }
}

/// The bits from the syncword through `dialnorm` (section E.1.2.2).
fn dialogue_end() -> u32 {
  AC3_SYNCHRONIZATION_BITS
    .saturating_add(ENHANCED_SYNCHRONIZED_BITS)
    .saturating_add(DIALOGUE_NORMALIZATION_BITS)
}

/// The fewest bits through the last field kept after `dialnorm`, or through `dialnorm`, and through the whole bit
/// stream information (section E.1.2.2).
fn least(substream: &EnhancedAc3SubstreamValues) -> (u32, u32) {
  let mode = substream.audio_coding_mode.unwrap_or_default();
  let dual = mode == 0;
  let kind = substream.stream_type.unwrap_or_default();
  let mut end = dialogue_end();
  let mut kept = end;
  // compre
  end = end.saturating_add(1);
  if dual {
    // dialnorm2
    end = end.saturating_add(DIALOGUE_NORMALIZATION_BITS);
    if substream.second_dialogue_normalization.is_some() {
      kept = end;
    }
    // compr2e
    end = end.saturating_add(1);
  }
  if kind == DEPENDENT {
    // chanmape, then chanmap where it is set
    end = end.saturating_add(1);
    if substream.channel_map.is_some() {
      end = end.saturating_add(CHANNEL_MAP_BITS);
      kept = end;
    }
  }
  // mixmdate, infomdate
  end = end.saturating_add(1).saturating_add(1);
  if substream.bit_stream_mode.is_some() {
    end = end.saturating_add(BIT_STREAM_MODE_BITS);
    kept = end;
    end = end.saturating_add(informational(substream, mode));
  }
  if kind == 0 && substream.block_count_code != Some(SIX_BLOCKS) {
    // convsync
    end = end.saturating_add(1);
  }
  if kind == CONVERTED {
    // blkid, which six blocks imply and whose set value adds frmsizecod
    end = end.saturating_add(if substream.block_count_code == Some(SIX_BLOCKS) {
      AC3_CODE_BITS
    } else {
      1
    });
  }
  // addbsie
  (kept, end.saturating_add(1))
}

/// The informational metadata's fixed fields after `bsmod` (section E.1.2.2): `copyrightb` and `origbs`, the modes of
/// the 2/0 mode and of both surround channels, the production flags and `sourcefscod`.
fn informational(substream: &EnhancedAc3SubstreamValues, mode: u8) -> u32 {
  let stereo = if mode == STEREO_MODE {
    MODE_BITS.saturating_mul(FIELD_PAIR)
  } else {
    0
  };
  let surround = if mode >= BOTH_SURROUNDS { MODE_BITS } else { 0 };
  let second = u32::from(mode == 0);
  let source = u32::from(
    substream
      .sample_rate_code
      .is_some_and(|code| u32::from(code) < AC3_RESERVED_RATE),
  );
  // copyrightb, origbs, audprodie, then audprodi2e and sourcefscod
  [1, 1, stereo, surround, 1, second, source]
    .into_iter()
    .fold(0, u32::saturating_add)
}
