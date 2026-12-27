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

//! `ByteReader`, which reads fields of whole bytes from bytes in memory, each at the reader's position, which then
//! moves past it: runs of bytes, integers of either byte order, the 24-bit integers of formats such as ISO/IEC
//! 14496-12:2015, whose full box carries 24 bits of flags (clause 4.2), fixed-point numbers and four-character codes.
//! A field that runs past the bytes is short and leaves the position where it was.

use super::constants::FOUR_CHARACTER_CODE_LENGTH;
use super::error::ReadError;
use super::fixed_point::FixedPoint;
use super::integers::Integer;

/// A reader of whole-byte fields from bytes in memory, from their start.
#[derive(Clone, Debug)]
pub(crate) struct ByteReader<'bytes> {
  /// The bytes.
  bytes: &'bytes [u8],
  /// The index of the next byte to read.
  position: usize,
}

impl<'bytes> ByteReader<'bytes> {
  /// The offset of the next field, relative to the beginning of the supplied record.
  pub(crate) fn position(&self) -> usize {
    self.position
  }

  /// A reader at the start of `bytes`.
  pub(crate) fn new(bytes: &'bytes [u8]) -> ByteReader<'bytes> {
    ByteReader { bytes, position: 0 }
  }

  /// The next `count` bytes.
  pub(crate) fn take(&mut self, count: usize) -> Result<&'bytes [u8], ReadError> {
    let (bytes, start) = (self.bytes, self.position);
    let field = start.checked_add(count).and_then(|end| bytes.get(start..end));
    let field = field.ok_or_else(|| self.short(count))?;
    self.position = start.saturating_add(count);
    Ok(field)
  }

  /// Passes over the next `count` bytes.
  pub(crate) fn skip(&mut self, count: usize) -> Result<(), ReadError> {
    self.take(count).map(|_| ())
  }

  /// The bytes from the position to the end, which the reader has then read.
  pub(crate) fn rest(&mut self) -> &'bytes [u8] {
    let rest = self.bytes.get(self.position..).unwrap_or_default();
    self.position = self.bytes.len();
    rest
  }

  /// The next `LENGTH` bytes as an array.
  pub(crate) fn array<const LENGTH: usize>(&mut self) -> Result<[u8; LENGTH], ReadError> {
    let bytes = self.bytes;
    let rest = bytes.get(self.position..).unwrap_or_default();
    let field = rest.first_chunk::<LENGTH>().ok_or_else(|| self.short(LENGTH))?;
    self.position = self.position.saturating_add(LENGTH);
    Ok(*field)
  }

  /// The next byte.
  pub(crate) fn byte(&mut self) -> Result<u8, ReadError> {
    self.array().map(|[byte]| byte)
  }

  /// The integer of the next bytes, the most significant first.
  pub(crate) fn big_endian<Value: Integer>(&mut self) -> Result<Value, ReadError> {
    Value::big_endian(self)
  }

  /// The integer of the next bytes, the least significant first.
  pub(crate) fn little_endian<Value: Integer>(&mut self) -> Result<Value, ReadError> {
    Value::little_endian(self)
  }

  /// The unsigned 24-bit integer of the next three bytes, the most significant first.
  pub(crate) fn big_endian_24(&mut self) -> Result<u32, ReadError> {
    let [high, middle, low] = self.array()?;
    Ok(u32::from_be_bytes([0, high, middle, low]))
  }

  /// The unsigned 24-bit integer of the next three bytes, the least significant first.
  pub(crate) fn little_endian_24(&mut self) -> Result<u32, ReadError> {
    let [low, middle, high] = self.array()?;
    Ok(u32::from_be_bytes([0, high, middle, low]))
  }

  /// The fixed-point number of the next bytes, an integer of the width of `Value` stored most significant byte first,
  /// of which `fraction_bits` lie below the binary point: `fixed_point::<i32>(16)` reads a signed 16.16 number.
  pub(crate) fn fixed_point<Value: Integer + Into<i64>>(
    &mut self,
    fraction_bits: u32,
  ) -> Result<FixedPoint, ReadError> {
    self
      .big_endian::<Value>()
      .map(|integer| FixedPoint::new(integer.into(), fraction_bits))
  }

  /// The four-character code of the next four bytes.
  pub(crate) fn four_character_code(&mut self) -> Result<[u8; FOUR_CHARACTER_CODE_LENGTH], ReadError> {
    self.array()
  }

  /// The short read of `count` bytes at the position.
  fn short(&self, count: usize) -> ReadError {
    let needed = self.position.saturating_add(count);
    ReadError::Short { needed }
  }
}

#[cfg(test)]
mod tests {
  use super::ByteReader;
  use crate::utilities::readers::ReadError;
  use crate::utilities::readers::fixed_point::FixedPoint;

  #[test]
  fn reads_integers_in_either_byte_order() {
    let bytes = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
    let mut reader = ByteReader::new(&bytes);
    assert_eq!(reader.big_endian::<u16>(), Ok(0x0102));
    assert_eq!(reader.little_endian::<u16>(), Ok(0x0403));
    assert_eq!(reader.big_endian::<u32>(), Ok(0x0506_0708));
    let mut reader = ByteReader::new(&bytes);
    assert_eq!(reader.big_endian::<u64>(), Ok(0x0102_0304_0506_0708));
    let mut reader = ByteReader::new(&bytes);
    assert_eq!(reader.little_endian::<u64>(), Ok(0x0807_0605_0403_0201));
    let negative = [0xff, 0xfe, 0x80];
    let mut reader = ByteReader::new(&negative);
    assert_eq!(reader.big_endian::<i16>(), Ok(-2));
    assert_eq!(reader.big_endian::<i8>(), Ok(-128));
    let mut reader = ByteReader::new(&negative);
    assert_eq!(reader.little_endian::<i16>(), Ok(-257));
    assert_eq!(reader.byte(), Ok(0x80));
  }

  #[test]
  fn reads_24_bit_integers_fixed_point_numbers_and_four_character_codes() {
    // A full box's version and flags (ISO/IEC 14496-12:2015, clause 4.2): version 1, flags 0x000007.
    let mut reader = ByteReader::new(&[0x01, 0x00, 0x00, 0x07, 0x07, 0x00, 0x00]);
    assert_eq!(reader.byte(), Ok(1));
    assert_eq!(reader.big_endian_24(), Ok(7));
    assert_eq!(reader.little_endian_24(), Ok(7));
    // The rate 1.0 of a movie header, 0x00010000 as a 16.16 number, and the volume 1.0, 0x0100 as an 8.8 number
    // (clause 8.2.2.3), and −1.0 as a signed 16.16 number.
    let mut reader = ByteReader::new(&[0x00, 0x01, 0x00, 0x00, 0x01, 0x00, 0xff, 0xff, 0x00, 0x00]);
    assert_eq!(reader.fixed_point::<u32>(16), Ok(FixedPoint::new(0x0001_0000, 16)));
    assert_eq!(reader.fixed_point::<i16>(8), Ok(FixedPoint::new(0x0100, 8)));
    assert_eq!(reader.fixed_point::<i32>(16), Ok(FixedPoint::new(-0x0001_0000, 16)));
    let mut reader = ByteReader::new(b"ftypisom");
    assert_eq!(reader.four_character_code(), Ok(*b"ftyp"));
    assert_eq!(reader.array::<4>(), Ok(*b"isom"));
  }

  #[test]
  fn takes_skips_and_gives_the_rest() {
    let mut reader = ByteReader::new(b"abcdef");
    assert_eq!(reader.take(2), Ok(&b"ab"[..]));
    assert_eq!(reader.skip(1), Ok(()));
    assert_eq!(reader.take(0), Ok(&b""[..]));
    assert_eq!(reader.rest(), b"def");
    assert_eq!(reader.rest(), b"");
    assert_eq!(reader.byte(), Err(ReadError::Short { needed: 7 }));
  }

  #[test]
  fn says_how_many_bytes_a_short_read_needed_and_stays_where_it_was() {
    let mut reader = ByteReader::new(&[0x00, 0x01, 0x02]);
    assert_eq!(reader.byte(), Ok(0));
    assert_eq!(reader.big_endian::<u32>(), Err(ReadError::Short { needed: 5 }));
    assert_eq!(reader.big_endian_24(), Err(ReadError::Short { needed: 4 }));
    assert_eq!(reader.take(3), Err(ReadError::Short { needed: 4 }));
    assert_eq!(reader.skip(usize::MAX), Err(ReadError::Short { needed: usize::MAX }));
    assert_eq!(reader.big_endian::<u16>(), Ok(0x0102));
  }
}
