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

//! RFC 9043, section 3.8.1: the range decoder of FFV1's binary and nonbinary values in Closed mode, whose bytes beyond
//! the bytestream's known length are read as 0 (section 3.8.1.1.1). Its states move by the default state transition
//! table (sections 3.8.1.4 and 3.8.1.5), the parameters' table; a custom table, which the slices alone take, is checked
//! to keep each state within a byte's range.

use super::constants::{
  BYTE_BITS, CONTEXT_SIZE, DEFAULT_STATE_TRANSITION, EXPONENT_CONTEXT, INITIAL_RANGE, LARGEST_EXPONENT, LARGEST_OFFSET,
  LARGEST_SIGN_OFFSET, MANTISSA_CONTEXT, REFILL_BELOW, SIGN_CONTEXT, STATES,
};
use crate::codecs::reading::Stop;

/// The bytes of a range-coded bytestream, one at a time, 0 past its known end.
pub(super) trait Bytes {
  /// The next byte.
  fn next(&mut self) -> Result<u8, Stop>;
}

/// The bytes of a slice whose length is the bytestream's.
pub(super) struct Slice<'bytes> {
  /// The bytes not yet read.
  pub(super) rest: &'bytes [u8],
}

impl Bytes for Slice<'_> {
  fn next(&mut self) -> Result<u8, Stop> {
    let Some((&byte, rest)) = self.rest.split_first() else {
      return Ok(0);
    };
    self.rest = rest;
    Ok(byte)
  }
}

/// The state transition table: the state after a binary value of 1, and after one of 0 (Figures 22 and 23).
#[derive(Clone)]
pub(super) struct Transitions {
  one: [u16; STATES],
  zero: [u16; STATES],
}

impl Transitions {
  /// The default table, with `deltas`, the custom `state_transition_delta` of states 1 to 255, where they are stated:
  /// none where a state leaves a byte's range.
  pub(super) fn new(deltas: Option<&[i64]>) -> Option<Self> {
    let mut one = [0; STATES];
    for (index, slot) in one.iter_mut().enumerate() {
      let default = i64::from(DEFAULT_STATE_TRANSITION.get(index).copied().unwrap_or_default());
      let delta = index
        .checked_sub(1)
        .and_then(|offset| deltas.and_then(|deltas| deltas.get(offset)))
        .copied()
        .unwrap_or_default();
      *slot = u16::try_from(default.checked_add(delta)?)
        .ok()
        .filter(|&state| usize::from(state) < STATES)?;
    }
    let mut zero = [0; STATES];
    for (index, slot) in zero.iter_mut().enumerate().skip(1) {
      let mirrored = one.get(STATES.saturating_sub(index)).copied().unwrap_or_default();
      *slot = u16::try_from(STATES).ok()?.checked_sub(mirrored)?;
    }
    Some(Self { one, zero })
  }
}

/// A range decoder of a bytestream.
pub(super) struct RangeDecoder<Source> {
  bytes: Source,
  transitions: Transitions,
  range: u32,
  low: u32,
  /// Whether the decoder reads no more bytes (Figure 18).
  finished: bool,
}

impl<Source: Bytes> RangeDecoder<Source> {
  /// A decoder of `bytes` from their first, which reads two (Figures 11 to 13 and 18).
  pub(super) fn new(mut bytes: Source) -> Result<Self, Stop> {
    let high = u32::from(bytes.next()?);
    let low = high.wrapping_shl(BYTE_BITS) | u32::from(bytes.next()?);
    let finished = low >= INITIAL_RANGE;
    Ok(Self {
      bytes,
      transitions: Transitions::new(None).ok_or(Stop::Malformed)?,
      range: INITIAL_RANGE,
      low: low.min(INITIAL_RANGE),
      finished,
    })
  }

  /// A binary value of `state`, which moves by the table (Figure 20).
  pub(super) fn binary(&mut self, state: &mut u8) -> Result<bool, Stop> {
    let share = self.range.saturating_mul(u32::from(*state)).wrapping_shr(BYTE_BITS);
    self.range = self.range.saturating_sub(share);
    let (value, next) = if self.low < self.range {
      (false, &self.transitions.zero)
    } else {
      self.low = self.low.saturating_sub(self.range);
      self.range = share;
      (true, &self.transitions.one)
    };
    let moved = next.get(usize::from(*state)).copied().unwrap_or_default();
    *state = u8::try_from(moved).map_err(|_| Stop::Malformed)?;
    self.refill()?;
    Ok(value)
  }

  /// Reads a byte where the Range has narrowed below 256 (Figure 19).
  fn refill(&mut self) -> Result<(), Stop> {
    if self.range < REFILL_BELOW {
      self.range = self.range.wrapping_shl(BYTE_BITS);
      self.low = self.low.wrapping_shl(BYTE_BITS);
      if !self.finished {
        self.low |= u32::from(self.bytes.next()?);
      }
    }
    Ok(())
  }

  /// A nonbinary value of the context `states`, signed where `signed` (Figure 21). An exponent past 31 bits gives no
  /// value that a field holds, and is malformed.
  pub(super) fn value(&mut self, states: &mut [u8; CONTEXT_SIZE], signed: bool) -> Result<i64, Stop> {
    if self.binary(state(states, 0)?)? {
      return Ok(0);
    }
    let mut exponent: u32 = 0;
    loop {
      let offset = usize::try_from(exponent).unwrap_or(usize::MAX).min(LARGEST_OFFSET);
      if !self.binary(state(states, EXPONENT_CONTEXT.saturating_add(offset))?)? {
        break;
      }
      exponent = exponent.saturating_add(1);
      if exponent > LARGEST_EXPONENT {
        return Err(Stop::Malformed);
      }
    }
    let mut magnitude: i64 = 1;
    for bit in (0..exponent).rev() {
      let offset = usize::try_from(bit).unwrap_or(usize::MAX).min(LARGEST_OFFSET);
      let set = self.binary(state(states, MANTISSA_CONTEXT.saturating_add(offset))?)?;
      magnitude = magnitude.saturating_add(magnitude).saturating_add(i64::from(set));
    }
    let offset = usize::try_from(exponent).unwrap_or(usize::MAX).min(LARGEST_SIGN_OFFSET);
    if signed && self.binary(state(states, SIGN_CONTEXT.saturating_add(offset))?)? {
      Ok(magnitude.saturating_neg())
    } else {
      Ok(magnitude)
    }
  }

  /// An unsigned value of the context `states`, which 32 bits hold.
  pub(super) fn unsigned(&mut self, states: &mut [u8; CONTEXT_SIZE]) -> Result<u32, Stop> {
    u32::try_from(self.value(states, false)?).map_err(|_| Stop::Malformed)
  }

  /// A binary value of the context `states`, its first state's, as a nonbinary value's first decision is.
  pub(super) fn flag(&mut self, states: &mut [u8; CONTEXT_SIZE]) -> Result<bool, Stop> {
    self.binary(state(states, 0)?)
  }
}

/// The state `index` of a context.
fn state(states: &mut [u8; CONTEXT_SIZE], index: usize) -> Result<&mut u8, Stop> {
  states.get_mut(index).ok_or(Stop::Malformed)
}
