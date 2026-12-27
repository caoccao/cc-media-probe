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

//! `BitModel`, the model of a bit reader in the readers' target. It takes the payload beforehand: the bytes
//! themselves, borrowed, or for a NAL unit's payload the bytes with each emulation prevention byte removed, up to the
//! first byte sequence that a NAL unit may not hold (ITU-T H.264 clause 7.4.1; ITU-T H.265 clause 7.4.2.1) and no
//! further than the script's reads can reach, as the second review of plan Phase 3, task 9, found the model copying
//! an input of 1 MiB for a script of one bit. It then reads each bit by its index in the payload: bit `index` is in
//! byte `index ÷ 8`, counted from the byte's most or least significant bit as the order says.
//!
//! A read that ends past the payload is invalid where a forbidden sequence ended it. Otherwise it needs the fewest
//! bytes, counted in the input's own bytes, with which it could end: those that its bits end in, or, for a NAL unit's
//! payload, those that would complete a forbidden sequence after the input, where they are fewer. An Exp-Golomb code
//! is its leading zero bits and then, as one number, its 1 and its suffix, which is codeNum + 1 (ITU-T H.264 Table
//! 9-2); before its 1 it could end with that bit and a suffix of as many bits as its zeros, or with the zeros that
//! make 32, where they are fewer.

use std::borrow::Cow;

use super::compared::Position;
use super::constants::{EMULATION_PREVENTION, ZERO_PAIR};
use crate::utilities::{BitOrder, ReadError};

/// Why the payload ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
  /// At the end of the bytes, after which, for a NAL unit's payload, `forbidding` bytes would complete a byte
  /// sequence that it may not hold.
  Bytes {
    /// The bytes after the input that would complete a forbidden sequence, for a NAL unit's payload.
    forbidding: Option<usize>,
  },
  /// At a byte sequence that a NAL unit may not hold.
  Forbidden,
}

/// The model of a bit reader.
#[derive(Debug)]
pub(super) struct BitModel<'bytes> {
  /// The payload.
  payload: Cow<'bytes, [u8]>,
  /// Why the payload ends.
  end: End,
  /// The bytes of the input, of which every one gave the payload where it ends with them.
  input_length: usize,
  /// The order of the bits.
  order: BitOrder,
  /// The index of the next bit of the payload.
  cursor: u64,
}

impl Position for BitModel<'_> {
  fn has_moved(&self) -> bool {
    self.cursor > 0
  }
}

impl<'bytes> BitModel<'bytes> {
  /// The model of a reader of `bytes` in `order`, whose payload is the bytes.
  pub(super) fn new(bytes: &'bytes [u8], order: BitOrder) -> BitModel<'bytes> {
    BitModel::of(bytes, order, None)
  }

  /// The model of a reader of `bytes`, a NAL unit's payload after its header, most significant bit first, whose reads
  /// reach no further than `reach` bytes of the payload.
  pub(super) fn unescaped(bytes: &'bytes [u8], reach: usize) -> BitModel<'bytes> {
    BitModel::of(bytes, BitOrder::MostSignificantFirst, Some(reach))
  }

  /// The model of a reader of `bytes` in `order`, whose payload, where a `reach` is given, is the unescaped payload
  /// of a NAL unit up to that many bytes.
  fn of(bytes: &'bytes [u8], order: BitOrder, reach: Option<usize>) -> BitModel<'bytes> {
    let (payload, end) = match reach {
      Some(reach) => {
        let (payload, end) = unescape(bytes, reach);
        (Cow::Owned(payload), end)
      }
      None => (Cow::Borrowed(bytes), End::Bytes { forbidding: None }),
    };
    BitModel {
      payload,
      end,
      input_length: bytes.len(),
      order,
      cursor: 0,
    }
  }

  /// The unsigned integer of the next `count` bits, at most 64, read in the model's order.
  pub(super) fn bits(&mut self, count: u32) -> Result<u64, ReadError> {
    if count > u64::BITS {
      return Err(ReadError::Invalid);
    }
    let start = self.cursor;
    let end = self.reach(u64::from(count))?;
    let value = (start..end).fold(0_u64, |value, index| match self.order {
      BitOrder::MostSignificantFirst => value.wrapping_shl(1) | self.bit_at(index),
      BitOrder::LeastSignificantFirst => {
        value
          | self
            .bit_at(index)
            .wrapping_shl(u32::try_from(index.wrapping_sub(start)).unwrap_or_default())
      }
    });
    self.cursor = end;
    Ok(value)
  }

  /// Passes over the next `count` bits.
  pub(super) fn skip(&mut self, count: u64) -> Result<(), ReadError> {
    self.cursor = self.reach(count)?;
    Ok(())
  }

  /// An unsigned Exp-Golomb code: as many leading zero bits as the code has, at most 31, and then its 1 and its
  /// suffix, of as many bits as the zeros, read as one number, which is codeNum + 1.
  pub(super) fn unsigned_exp_golomb(&mut self) -> Result<u32, ReadError> {
    let mut zeros = 0_u32;
    loop {
      // Until its 1, the code could end with that bit and a suffix of as many bits as the zeros so far, or with the
      // zeros that make 32.
      let valued = u64::from(zeros).saturating_add(1);
      let refused = u64::from(u32::BITS.saturating_sub(zeros));
      self
        .reach(1)
        .map_err(|_| self.beyond(self.cursor.saturating_add(valued.min(refused))))?;
      if self.bit_at(self.cursor) == 1 {
        break;
      }
      self.cursor = self.cursor.saturating_add(1);
      zeros = zeros.saturating_add(1);
      if zeros >= u32::BITS {
        return Err(ReadError::Invalid);
      }
    }
    let coded = self.bits(zeros.saturating_add(1))?;
    u32::try_from(coded.saturating_sub(1)).map_err(|_| ReadError::Invalid)
  }

  /// A signed Exp-Golomb code: codeNum k is (−1)^(k+1) Ceil( k ÷ 2 ) (ITU-T H.264 Table 9-3), the half of k + 1,
  /// rounded down, positive for an odd k.
  pub(super) fn signed_exp_golomb(&mut self) -> Result<i32, ReadError> {
    let code_number = i64::from(self.unsigned_exp_golomb()?);
    let magnitude = code_number.saturating_add(1).wrapping_shr(1);
    let value = if code_number & 1 == 1 {
      magnitude
    } else {
      magnitude.saturating_neg()
    };
    i32::try_from(value).map_err(|_| ReadError::Invalid)
  }

  /// The index of the bit `count` bits after the cursor, where the payload reaches it, or why it does not.
  fn reach(&self, count: u64) -> Result<u64, ReadError> {
    let end = self.cursor.saturating_add(count);
    let available = u64::try_from(self.payload.len())
      .unwrap_or(u64::MAX)
      .saturating_mul(u64::from(u8::BITS));
    if end <= available {
      Ok(end)
    } else {
      Err(self.beyond(end))
    }
  }

  /// The failure of a read whose bits end at `end`, past the payload: the bytes that they end in, or the fewer that
  /// would complete a forbidden sequence.
  fn beyond(&self, end: u64) -> ReadError {
    match self.end {
      End::Forbidden => ReadError::Invalid,
      End::Bytes { forbidding } => {
        let bytes = end.div_ceil(u64::from(u8::BITS));
        let beyond = usize::try_from(bytes)
          .unwrap_or(usize::MAX)
          .saturating_sub(self.payload.len());
        ReadError::Short {
          needed: self
            .input_length
            .saturating_add(forbidding.map_or(beyond, |forbidding| beyond.min(forbidding))),
        }
      }
    }
  }

  /// The bit of the payload at `index`, which the payload holds.
  fn bit_at(&self, index: u64) -> u64 {
    let byte_index = index.checked_div(u64::from(u8::BITS)).unwrap_or_default();
    let byte = usize::try_from(byte_index)
      .ok()
      .and_then(|byte_index| self.payload.get(byte_index));
    let shift = match self.order {
      BitOrder::MostSignificantFirst => u8::BITS.saturating_sub(1).saturating_sub(bit_in_byte(index)),
      BitOrder::LeastSignificantFirst => bit_in_byte(index),
    };
    u64::from(byte.copied().unwrap_or_default().wrapping_shr(shift) & 1)
  }
}

/// The payload of `bytes`, a NAL unit's payload after its header: the bytes without each emulation prevention byte,
/// up to the first byte sequence that a NAL unit may not hold, and no more than `reach` bytes, with why it ends. A
/// payload cut at its reach ends at no read of the script, so its end is that of the bytes.
fn unescape(bytes: &[u8], reach: usize) -> (Vec<u8>, End) {
  let mut payload = Vec::with_capacity(reach.min(bytes.len()));
  let mut index = 0_usize;
  while payload.len() < reach
    && let Some(&byte) = bytes.get(index)
  {
    let after_zeros = index
      .checked_sub(ZERO_PAIR.len())
      .and_then(|start| bytes.get(start..index));
    if after_zeros == Some(&ZERO_PAIR) && byte <= EMULATION_PREVENTION {
      let next = bytes.get(index.saturating_add(1));
      if byte < EMULATION_PREVENTION || next.is_some_and(|next| *next > EMULATION_PREVENTION) {
        return (payload, End::Forbidden);
      }
      // The emulation prevention byte, which gives no payload byte.
      index = index.saturating_add(1);
      continue;
    }
    payload.push(byte);
    index = index.saturating_add(1);
  }
  let forbidding = forbidding(bytes);
  (
    payload,
    End::Bytes {
      forbidding: Some(forbidding),
    },
  )
}

/// The bytes after `bytes`, a NAL unit's payload, that would complete a byte sequence that it may not hold: after an
/// emulation prevention byte at their end, the byte after it; otherwise the rest of a zero pair after the zero bytes
/// that end them, and a byte of 0x00 to 0x02 after the pair.
fn forbidding(bytes: &[u8]) -> usize {
  if let Some((last, rest)) = bytes.split_last()
    && *last == EMULATION_PREVENTION
    && rest.ends_with(&ZERO_PAIR)
  {
    return 1;
  }
  let zeros = bytes.iter().rev().take_while(|byte| **byte == 0).count();
  ZERO_PAIR.len().saturating_sub(zeros).saturating_add(1)
}

/// The offset of bit `index` within its byte, 0 to 7.
fn bit_in_byte(index: u64) -> u32 {
  u32::try_from(index.checked_rem(u64::from(u8::BITS)).unwrap_or_default()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
  use std::borrow::Cow;

  use super::BitModel;
  use crate::utilities::BitOrder;

  #[test]
  fn copies_no_more_of_the_input_than_the_reads_reach() {
    // A script of one bit over 1 MiB, which the second review of plan Phase 3, task 9, found copied whole: the bytes
    // are borrowed, and a NAL unit's payload unescaped as far as the reach.
    let input = vec![0xa5_u8; 1 << 20];
    let model = BitModel::new(&input, BitOrder::MostSignificantFirst);
    assert!(matches!(model.payload, Cow::Borrowed(_)));
    let Cow::Owned(payload) = BitModel::unescaped(&input, 32).payload else {
      panic!("an unescaped payload");
    };
    assert_eq!((payload.len(), payload.capacity()), (32, 32));
    // No further than the bytes give.
    let model = BitModel::unescaped(&[0x00, 0x00, 0x03, 0x01], 32);
    assert_eq!(model.payload.into_owned(), [0x00, 0x00, 0x01]);
  }
}
