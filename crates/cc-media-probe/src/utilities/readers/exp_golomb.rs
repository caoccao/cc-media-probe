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

//! The Exp-Golomb codes that the bit reader reads, most significant bit first: `ue(v)`, the parsing process of ITU-T
//! H.264 clause 9.1 and ITU-T H.265 clause 9.2.1, and `se(v)`, the mapping of ITU-T H.264 clause 9.1.1 and ITU-T
//! H.265 clause 9.2.2. No specification codes them least significant bit first, so a reader of that order has none,
//! as the maintainer chose on 2026-11-30. A code of more leading zero bits than any syntax element takes is invalid
//! as soon as its 32nd zero bit is read, before the bytes of its suffix are needed (plan section 7.4, "Malformed").
//! A code that runs past the bytes before its 1 needs the fewest bits with which it could end: that bit and a suffix
//! of as many bits as the zeros read, or the zero bits that would make 32, whichever are fewer, as the second review
//! of plan Phase 3, task 9, found a code after 24 zero bits needing 7 bytes, where a fourth zero byte ends it.

use super::bits::{BitReader, MostSignificantFirst};
use super::constants::MAXIMUM_LEADING_ZERO_BITS;
use super::error::ReadError;

impl BitReader<'_, MostSignificantFirst> {
  /// An unsigned Exp-Golomb code, `ue(v)`: the codeNum of ITU-T H.264 equations 9-1 and 9-2.
  pub(crate) fn unsigned_exp_golomb(&mut self) -> Result<u32, ReadError> {
    // leadingZeroBits (9-1)
    let mut leading_zero_bits = 0_u32;
    while self.field(1, u64::from(deciding(leading_zero_bits)))? == 0 {
      leading_zero_bits = leading_zero_bits.saturating_add(1);
      if leading_zero_bits > MAXIMUM_LEADING_ZERO_BITS {
        return Err(ReadError::Invalid);
      }
    }
    // codeNum = 2^leadingZeroBits − 1 + read_bits( leadingZeroBits ) (9-2), at most 2^32 − 2 with 31 leading zeros
    let suffix = self.bits(leading_zero_bits)?;
    let prefix = 1_u64.wrapping_shl(leading_zero_bits).wrapping_sub(1);
    u32::try_from(prefix.saturating_add(suffix)).map_err(|_| ReadError::Invalid)
  }

  /// A signed Exp-Golomb code, `se(v)`: the value that ITU-T H.264 Table 9-3 assigns to codeNum k, (−1)^(k+1)
  /// Ceil( k ÷ 2 ).
  pub(crate) fn signed_exp_golomb(&mut self) -> Result<i32, ReadError> {
    let code_number = self.unsigned_exp_golomb()?;
    let odd = code_number & 1;
    let magnitude = i64::from(code_number.wrapping_shr(1).saturating_add(odd));
    let value = if odd == 1 { magnitude } else { magnitude.wrapping_neg() };
    i32::try_from(value).map_err(|_| ReadError::Invalid)
  }
}

/// The bits after the next bit of a code of `leading_zero_bits` zero bits so far, at most 31, with which the code
/// could end: a suffix of as many bits where the next bit is its 1, or the zero bits after it that would make the
/// code invalid, whichever are fewer.
fn deciding(leading_zero_bits: u32) -> u32 {
  leading_zero_bits.min(MAXIMUM_LEADING_ZERO_BITS.saturating_sub(leading_zero_bits))
}

#[cfg(test)]
mod tests {
  use crate::utilities::readers::{BitReader, ReadError};

  /// The bit strings of codeNum 0 to 9 in ITU-T H.264 Table 9-2, one after another: 1, 010, 011, 00100, 00101,
  /// 00110, 00111, 0001000, 0001001 and 0001010.
  const TABLE: [u8; 6] = [0xa6, 0x42, 0x98, 0xe2, 0x04, 0x8a];

  #[test]
  fn reads_the_unsigned_codes_of_table_9_2() {
    let mut reader = BitReader::most_significant_first(&TABLE);
    for code_number in 0..=9 {
      assert_eq!(reader.unsigned_exp_golomb(), Ok(code_number));
    }
    assert_eq!(reader.unsigned_exp_golomb(), Err(ReadError::Short { needed: 7 }));
  }

  #[test]
  fn maps_the_signed_codes_of_table_9_3() {
    let mut reader = BitReader::most_significant_first(&TABLE);
    for value in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5] {
      assert_eq!(reader.signed_exp_golomb(), Ok(value));
    }
  }

  #[test]
  fn reads_the_largest_code_and_refuses_one_of_32_leading_zero_bits() {
    // 31 zero bits, the 1, and a suffix of 31 one bits: 2^31 − 1 + 2^31 − 1.
    let largest = [0x00, 0x00, 0x00, 0x01, 0xff, 0xff, 0xff, 0xfe];
    let mut reader = BitReader::most_significant_first(&largest);
    assert_eq!(reader.unsigned_exp_golomb(), Ok(u32::MAX - 1));
    let mut reader = BitReader::most_significant_first(&largest);
    assert_eq!(reader.signed_exp_golomb(), Ok(i32::MIN + 1));
    // 32 zero bits are invalid before any byte of the suffix is needed.
    let mut reader = BitReader::most_significant_first(&[0x00, 0x00, 0x00, 0x00]);
    assert_eq!(reader.unsigned_exp_golomb(), Err(ReadError::Invalid));
    // A code whose suffix of 15 bits runs past the bytes needs all of them, and one whose 1 does needs it and a
    // suffix of the 8 zeros read.
    let mut reader = BitReader::most_significant_first(&[0x00, 0x01]);
    assert_eq!(reader.unsigned_exp_golomb(), Err(ReadError::Short { needed: 4 }));
    let mut reader = BitReader::most_significant_first(&[0x00]);
    assert_eq!(reader.unsigned_exp_golomb(), Err(ReadError::Short { needed: 3 }));
  }

  #[test]
  fn needs_no_more_bytes_than_the_zero_bits_that_would_make_a_code_invalid() {
    // After 16 zero bits, the 16 more that make 32 are fewer than the 1 and a suffix of 16; after 24, a fourth zero
    // byte ends the code, as the second review of plan Phase 3, task 9, found the reader needing 7 bytes.
    for (bytes, needed) in [(&[0x00, 0x00][..], 4), (&[0x00, 0x00, 0x00], 4)] {
      let mut reader = BitReader::most_significant_first(bytes);
      assert_eq!(
        reader.unsigned_exp_golomb(),
        Err(ReadError::Short { needed }),
        "{bytes:02x?}"
      );
    }
    // With the fourth byte the code ends, invalid or needing its suffix.
    let mut reader = BitReader::most_significant_first(&[0x00, 0x00, 0x00, 0x80]);
    assert_eq!(reader.unsigned_exp_golomb(), Err(ReadError::Short { needed: 7 }));
    // In a NAL unit's payload, the third byte after two zero bytes decides first.
    let mut reader = BitReader::unescaping(&[0x00, 0x00]);
    assert_eq!(reader.signed_exp_golomb(), Err(ReadError::Short { needed: 3 }));
  }
}
