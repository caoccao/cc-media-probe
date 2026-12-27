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

//! `ByteModel`, the model of the byte reader in the readers' target: a field is the bytes from a position up to its
//! end, which a field past the bytes needs, and an integer is built from them one byte after another, shifted in
//! from the end that its byte order names, a signed one extended from its highest bit.

use super::compared::Position;
use super::constants::TWENTY_FOUR_BIT_LENGTH;
use crate::utilities::{FOUR_CHARACTER_CODE_LENGTH, FixedPoint, ReadError};

/// The order of an integer's bytes.
#[derive(Clone, Copy, Debug)]
pub(super) enum ByteOrder {
  /// The most significant byte first.
  BigEndian,
  /// The least significant byte first.
  LittleEndian,
}

/// The model of a byte reader.
#[derive(Debug)]
pub(super) struct ByteModel<'bytes> {
  /// The bytes.
  bytes: &'bytes [u8],
  /// The index of the next byte.
  position: usize,
}

impl Position for ByteModel<'_> {
  fn has_moved(&self) -> bool {
    self.position > 0
  }
}

impl<'bytes> ByteModel<'bytes> {
  /// The model of a byte reader of `bytes`.
  pub(super) fn new(bytes: &'bytes [u8]) -> ByteModel<'bytes> {
    ByteModel { bytes, position: 0 }
  }

  /// The next `count` bytes.
  pub(super) fn field(&mut self, count: usize) -> Result<&'bytes [u8], ReadError> {
    let end = self.position.saturating_add(count);
    let field = self
      .bytes
      .get(self.position..end)
      .ok_or(ReadError::Short { needed: end })?;
    self.position = end;
    Ok(field)
  }

  /// The bytes from the position to the end.
  pub(super) fn rest(&mut self) -> &'bytes [u8] {
    self
      .field(self.bytes.len().saturating_sub(self.position))
      .unwrap_or_default()
  }

  /// Passes over the next `count` bytes.
  pub(super) fn skip(&mut self, count: u8) -> Result<(), ReadError> {
    self.field(usize::from(count)).map(|_| ())
  }

  /// The four-character code of the next bytes.
  pub(super) fn four_character_code(&mut self) -> Result<[u8; FOUR_CHARACTER_CODE_LENGTH], ReadError> {
    let field = self.field(FOUR_CHARACTER_CODE_LENGTH)?;
    Ok(field.try_into().unwrap_or_default())
  }

  /// The unsigned integer of `Value`'s width in `order`.
  pub(super) fn unsigned<Value: TryFrom<u64>>(&mut self, order: ByteOrder) -> Result<Value, ReadError> {
    let integer = self.integer(size_of::<Value>(), order)?;
    Value::try_from(integer).map_err(|_| ReadError::Invalid)
  }

  /// The signed integer of `Value`'s width in `order`, of which the highest bit is the sign.
  pub(super) fn signed<Value: TryFrom<i64>>(&mut self, order: ByteOrder) -> Result<Value, ReadError> {
    let width = size_of::<Value>();
    let unused = u64::BITS.saturating_sub(u32::try_from(width).unwrap_or(u32::MAX).saturating_mul(u8::BITS));
    let integer = self.integer(width, order)?;
    Value::try_from(integer.wrapping_shl(unused).cast_signed().wrapping_shr(unused)).map_err(|_| ReadError::Invalid)
  }

  /// The unsigned 24-bit integer of the next three bytes in `order`.
  pub(super) fn twenty_four_bits(&mut self, order: ByteOrder) -> Result<u32, ReadError> {
    let integer = self.integer(TWENTY_FOUR_BIT_LENGTH, order)?;
    u32::try_from(integer).map_err(|_| ReadError::Invalid)
  }

  /// The fixed-point number of `fraction_bits` of the next unsigned 32-bit integer, most significant byte first.
  pub(super) fn unsigned_fixed_point(&mut self, fraction_bits: u8) -> Result<FixedPoint, ReadError> {
    let integer: u32 = self.unsigned(ByteOrder::BigEndian)?;
    Ok(FixedPoint::new(i64::from(integer), u32::from(fraction_bits)))
  }

  /// The fixed-point number of `fraction_bits` of the next signed 32-bit integer, most significant byte first.
  pub(super) fn signed_fixed_point(&mut self, fraction_bits: u8) -> Result<FixedPoint, ReadError> {
    let integer: i32 = self.signed(ByteOrder::BigEndian)?;
    Ok(FixedPoint::new(i64::from(integer), u32::from(fraction_bits)))
  }

  /// The bits of the integer of the next `width` bytes in `order`, each byte shifted in after the bytes before it.
  fn integer(&mut self, width: usize, order: ByteOrder) -> Result<u64, ReadError> {
    let field = self.field(width)?;
    let shifted_in = |value: u64, byte: &u8| value.wrapping_shl(u8::BITS) | u64::from(*byte);
    Ok(match order {
      ByteOrder::BigEndian => field.iter().fold(0, shifted_in),
      ByteOrder::LittleEndian => field.iter().rev().fold(0, shifted_in),
    })
  }
}
