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

//! `leb128()` (AV1 Bitstream & Decoding Process Specification, section 4.10.5), a byte at a time: each byte adds its
//! low seven bits above those before it, and its high bit says whether another follows. A value above
//! `(1 << 32) - 1`, or an eighth byte that says another follows, contradicts the syntax as soon as the byte that shows
//! it is read, since the value only grows and no ninth byte is read (the second review of the proposal of plan Phase
//! 3, task 18, which read a size of `1 << 32` identified).

use super::constants::{LARGEST_SIZE_BYTES, LARGEST_SIZE_VALUE, SIZE_CONTINUES, SIZE_VALUE_BITS};

/// What a byte of `leb128()` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SizeStep {
  /// Another byte follows; the value of the bytes read.
  More(u64),
  /// The value, which this byte ends.
  Whole(u64),
  /// The bytes read contradict the syntax.
  Invalid,
}

/// The step of `leb128()` at `byte`, its byte of index `count` from 0, after the bytes before it gave `value`.
pub(crate) fn size_step(value: u64, byte: u8, count: usize) -> SizeStep {
  let shift = SIZE_VALUE_BITS.saturating_mul(u32::try_from(count).unwrap_or(u32::MAX));
  let value = value | u64::from(byte & !SIZE_CONTINUES).checked_shl(shift).unwrap_or_default();
  if value > LARGEST_SIZE_VALUE {
    SizeStep::Invalid
  } else if byte & SIZE_CONTINUES == 0 {
    SizeStep::Whole(value)
  } else if count.saturating_add(1) >= LARGEST_SIZE_BYTES {
    SizeStep::Invalid
  } else {
    SizeStep::More(value)
  }
}

#[cfg(test)]
mod tests {
  use super::{SizeStep, size_step};

  /// The steps of `bytes`, from a value of 0.
  fn steps(bytes: &[u8]) -> Vec<SizeStep> {
    let mut value = 0;
    let mut steps = Vec::new();
    for (count, &byte) in bytes.iter().enumerate() {
      let step = size_step(value, byte, count);
      if let SizeStep::More(more) = step {
        value = more;
      }
      steps.push(step);
    }
    steps
  }

  #[test]
  fn adds_seven_bits_a_byte_least_significant_first() {
    assert_eq!(steps(&[0x05]), [SizeStep::Whole(5)]);
    assert_eq!(steps(&[0x80, 0x01]), [SizeStep::More(0), SizeStep::Whole(128)]);
    // A longer encoding than the value needs is allowed (section 4.10.5).
    assert_eq!(
      steps(&[0x85, 0x80, 0x00]),
      [SizeStep::More(5), SizeStep::More(5), SizeStep::Whole(5)]
    );
  }

  #[test]
  fn a_value_beyond_thirty_two_bits_or_a_ninth_byte_is_invalid_where_it_shows() {
    assert_eq!(
      steps(&[0xff, 0xff, 0xff, 0xff, 0x0f]),
      [
        SizeStep::More(0x7f),
        SizeStep::More(0x3fff),
        SizeStep::More(0x1f_ffff),
        SizeStep::More(0x0fff_ffff),
        SizeStep::Whole(0xffff_ffff)
      ]
    );
    assert_eq!(steps(&[0x80, 0x80, 0x80, 0x80, 0x90])[4], SizeStep::Invalid);
    assert_eq!(steps(&[0x80; 8])[7], SizeStep::Invalid);
    assert_eq!(
      steps(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00])[7],
      SizeStep::Whole(0)
    );
  }
}
