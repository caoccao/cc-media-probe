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

//! The variable-size integer of EBML (RFC 8794, section 4): zero bits that count the bytes after the first, a marker
//! bit, and the value in the bits that remain.

/// The length in bytes of the variable-size integer whose first byte is `first`: one more than the zero bits ahead of
/// its marker (sections 4.1 and 4.2), and 9, a length that no integer of Matroska has, for a byte without a marker.
pub(crate) fn integer_length(first: u8) -> usize {
  usize::try_from(first.leading_zeros())
    .unwrap_or(usize::MAX)
    .saturating_add(1)
}

/// The bits of the value of a variable-size integer of `length` bytes, seven for each byte (section 4.3), all of them
/// set.
pub(crate) fn value_bits(length: usize) -> u64 {
  let width = u32::try_from(length)
    .unwrap_or(u32::MAX)
    .saturating_mul(u8::BITS.saturating_sub(1));
  1_u64.checked_shl(width).unwrap_or_default().saturating_sub(1)
}

#[cfg(test)]
mod tests {
  use super::{integer_length, value_bits};

  /// The table of section 4.4, its lengths from 1 to 5 bytes, and the lengths past it.
  #[test]
  fn counts_the_bytes_by_the_place_of_the_marker() {
    for (first, length) in [
      (0b1000_0000, 1),
      (0b1111_1111, 1),
      (0b0111_1111, 2),
      (0b0010_0000, 3),
      (0b0001_0101, 4),
      (0b0000_1000, 5),
      (0b0000_0001, 8),
      (0, 9),
    ] {
      assert_eq!(integer_length(first), length, "{first:#010b}");
    }
  }

  #[test]
  fn gives_seven_bits_of_value_to_each_byte() {
    let bits: Vec<u64> = (0..=8).map(value_bits).collect();
    let usable = [0, 7, 14, 21, 28, 35, 42, 49, 56].map(|width| (1_u64 << width) - 1);
    assert_eq!(bits, usable);
  }
}
