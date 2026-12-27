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

//! A reader of bits, most significant first, as the syntax tables of the specifications write their fields. A bit may
//! be unknown where a byte of a word was read and the other was not, as in DTS's 16-bit words stored least
//! significant byte first (the review of the proposal, which read the odd byte after a whole frame dropped).
//!
//! A field read in part bounds the values that it can take: its least value of at least a minimum agrees with every
//! bit read, wherever the bits lacked lie, as the fourth review of the proposal asked, which read a 16-bit word stored
//! least significant byte first leave a middle byte of DTS's `FSIZE` unread, and the frame's least length taken as the
//! larger of the bits read, the rest as zeros, and the least `FSIZE`, 96 bytes where 110 is the least that agrees.

use super::constants::common::{BITS_PER_BYTE, LARGEST_FIELD_BITS, LAST_BIT_OF_BYTE};

/// One bit as the reader finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bit {
  /// A bit read, 0 or 1.
  Known(u32),
  /// A bit inside the bytes whose value was not read.
  Unknown,
  /// Past the bytes.
  End,
}

/// A field of up to 32 bits as far as its bits were read: their values, those lacked as zeros, and the mask of those
/// read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Partial {
  value: u32,
  known: u32,
  width: u32,
}

/// The mask of the low `width` bits of a field, at most 32.
fn mask_of(width: u32) -> u32 {
  u32::MAX
    .checked_shr(LARGEST_FIELD_BITS.saturating_sub(width))
    .filter(|_| width > 0)
    .unwrap_or_default()
}

impl Partial {
  /// Whether every bit of the field was read.
  pub(crate) fn whole(self) -> bool {
    self.width <= LARGEST_FIELD_BITS && self.known == mask_of(self.width)
  }

  /// The value with the bits lacked taken as zeros: the least that the bits read allow.
  pub(crate) fn floor(self) -> u32 {
    self.value
  }

  /// Whether `value` agrees with every bit read.
  pub(crate) fn agrees(self, value: u32) -> bool {
    value & self.known == self.value
  }

  /// The least value of at least `minimum` that agrees with every bit read, none where no value does: the minimum
  /// itself where it agrees, and otherwise the least value above it, which keeps the minimum's bits above the lowest
  /// bit where the minimum has 0 and the field can have 1, sets that bit, and below it keeps the bits read and clears
  /// the others.
  pub(crate) fn least(self, minimum: u32) -> Option<u32> {
    let all = mask_of(self.width);
    if minimum > all {
      return None;
    }
    if minimum & self.known == self.value {
      return Some(minimum);
    }
    (0..self.width.min(LARGEST_FIELD_BITS)).find_map(|bit| {
      let at = 1_u32.checked_shl(bit).unwrap_or_default();
      let below = at.saturating_sub(1);
      let above = all & !(at | below);
      let free = minimum & at == 0 && (self.known & at == 0 || self.value & at != 0);
      let agrees = minimum & self.known & above == self.value & above;
      (free && agrees).then_some((minimum & above) | at | (self.value & below))
    })
  }
}

/// Reads fields of up to 32 bits from a slice, most significant bit first, with the bits that a mask marks known.
pub(crate) struct Bits<'bytes> {
  bytes: &'bytes [u8],
  known: Option<&'bytes [u8]>,
  position: usize,
}

impl<'bytes> Bits<'bytes> {
  /// A reader at the first bit of `bytes`, every bit known.
  pub(crate) fn new(bytes: &'bytes [u8]) -> Self {
    let (known, position) = (None, 0);
    Self { bytes, known, position }
  }

  /// A reader at the first bit of `bytes`, whose bits that `known` sets are known.
  pub(crate) fn masked(bytes: &'bytes [u8], known: &'bytes [u8]) -> Self {
    Self {
      known: Some(known),
      ..Self::new(bytes)
    }
  }

  /// The next bit, past which the reader moves unless the bytes have ended.
  pub(crate) fn next(&mut self) -> Bit {
    let Some(index) = self.position.checked_div(BITS_PER_BYTE) else {
      return Bit::End;
    };
    let Some(byte) = self.bytes.get(index) else {
      return Bit::End;
    };
    let within = u32::try_from(self.position.checked_rem(BITS_PER_BYTE).unwrap_or_default()).unwrap_or_default();
    let shift = LAST_BIT_OF_BYTE.saturating_sub(within);
    self.position = self.position.saturating_add(1);
    let known = self.known.is_none_or(|known| {
      known
        .get(index)
        .is_some_and(|mask| mask.checked_shr(shift).unwrap_or_default() & 1 == 1)
    });
    if known {
      Bit::Known(u32::from(*byte).checked_shr(shift).unwrap_or_default() & 1)
    } else {
      Bit::Unknown
    }
  }

  /// The next `width` bits, at most 32, or `None` where one is unknown or the slice ends first.
  pub(crate) fn read(&mut self, width: u32) -> Option<u32> {
    let (value, whole) = self.read_least(width);
    whole.then_some(value)
  }

  /// The next `width` bits, at most 32, those unknown or past the slice's end taken as zeros, as the toy format reads
  /// a cut offset: the least value that the bits read allow, and whether every bit was read.
  pub(crate) fn read_least(&mut self, width: u32) -> (u32, bool) {
    let partial = self.read_partial(width);
    (partial.floor(), partial.whole())
  }

  /// The next `width` bits, at most 32, as far as they were read.
  pub(crate) fn read_partial(&mut self, width: u32) -> Partial {
    let mut value = 0_u32;
    let mut known = 0_u32;
    for _ in 0..width.min(LARGEST_FIELD_BITS) {
      let (bit, read) = match self.next() {
        Bit::Known(bit) => (bit, 1),
        Bit::Unknown | Bit::End => (0, 0),
      };
      value = value.checked_shl(1).unwrap_or_default() | bit;
      known = known.checked_shl(1).unwrap_or_default() | read;
    }
    Partial { value, known, width }
  }

  /// Skips `width` bits, or gives `None` where the slice ends first.
  pub(crate) fn skip(&mut self, width: u32) -> Option<()> {
    for _ in 0..width {
      if self.next() == Bit::End {
        return None;
      }
    }
    Some(())
  }
}

/// The big-endian number of `bytes`, at most four of them.
pub(crate) fn big_endian(bytes: &[u8]) -> Option<u32> {
  Bits::new(bytes).read(u32::try_from(bytes.len().checked_mul(BITS_PER_BYTE)?).ok()?)
}

/// The big-endian number of a field of `width` bytes whose first bytes are `held`, each byte lacked taken as `lacked`.
fn completed_big_endian(held: &[u8], width: usize, lacked: u8) -> u64 {
  (0..width).fold(0_u64, |value, at| {
    value.checked_shl(u8::BITS).unwrap_or_default() | u64::from(held.get(at).copied().unwrap_or(lacked))
  })
}

/// The big-endian number of a field of `width` bytes whose first bytes are `held`, those lacked taken as zeros: the
/// least value that the bytes read allow, as the toy format reads a cut offset.
pub(crate) fn least_big_endian(held: &[u8], width: usize) -> u64 {
  completed_big_endian(held, width, 0)
}

/// The big-endian number of a field of `width` bytes whose first bytes are `held`, those lacked taken with every bit
/// set: the greatest value that the bytes read allow, as the Matroska check reads an Element ID held in part.
pub(crate) fn greatest_big_endian(held: &[u8], width: usize) -> u64 {
  completed_big_endian(held, width, u8::MAX)
}

/// The little-endian number of a field of `width` bytes whose first bytes, its least significant, are `held`, those
/// lacked taken as zeros: the least value that the bytes read allow, as the AVI check reads a cut chunk size.
pub(crate) fn least_little_endian(held: &[u8], width: usize) -> u64 {
  (0..width).rev().fold(0_u64, |value, at| {
    value.checked_shl(u8::BITS).unwrap_or_default() | u64::from(held.get(at).copied().unwrap_or_default())
  })
}

/// The least value of at least `minimum` of a little-endian field of `width` bytes whose first bytes, its least
/// significant, are `held`: the value of the bytes held where it reaches the minimum, and otherwise that value with
/// the least multiple of the range of the bytes held that reaches it, which the bytes lacked add; none where no value
/// of the field does, as the AVI check reads a cut list's size, which the list's least size bounds below.
pub(crate) fn least_little_endian_reaching(held: &[u8], width: usize, minimum: u64) -> Option<u64> {
  let known = held.len().min(width);
  let value = least_little_endian(held, known);
  if value >= minimum {
    return Some(value);
  }
  let bits = |count: usize| u32::try_from(count).ok()?.checked_mul(u8::BITS);
  let range = |count: usize| bits(count).and_then(|bits| 1_u64.checked_shl(bits));
  let step = range(known).filter(|_| known < width)?;
  let least = minimum
    .saturating_sub(value)
    .div_ceil(step)
    .checked_mul(step)?
    .checked_add(value)?;
  let greatest = range(width).map_or(u64::MAX, |range| range.saturating_sub(1));
  (least <= greatest).then_some(least)
}

/// The little-endian number of `bytes`, at most four of them.
pub(crate) fn little_endian(bytes: &[u8]) -> Option<u32> {
  let reversed: Vec<u8> = bytes.iter().rev().copied().collect();
  big_endian(&reversed)
}
