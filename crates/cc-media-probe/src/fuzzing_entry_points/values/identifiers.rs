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

//! The identifiers of the values' target, each against its text read back: a GUID's registry form, whose fields give
//! the stored bytes again, and a four-character code's hexadecimal, whose digit pairs give its bytes again.

use super::checked::outcome;
use super::constants::{BYTE_DIGITS, GUID_FIELD_DIGITS, GUID_SEPARATOR, GUID_STORED_BYTES, HEXADECIMAL_RADIX};
use crate::model::{Guid, stored_guid};
use crate::utilities::{ByteReader, FourCharacterCode};

/// The bytes that the lowercase hexadecimal `digits` spell, two digits a byte, or `None` where they spell none.
pub(super) fn bytes_of(digits: &str) -> Option<Vec<u8>> {
  let lowercase = digits
    .bytes()
    .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase());
  if !lowercase || digits.len().checked_rem(BYTE_DIGITS)? != 0 {
    return None;
  }
  digits
    .as_bytes()
    .chunks(BYTE_DIGITS)
    .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, HEXADECIMAL_RADIX).ok())
    .collect()
}

/// The number that the lowercase hexadecimal `digits` of a field spell, most significant first.
fn number(digits: &str) -> Option<u32> {
  let bytes = bytes_of(digits)?;
  Some(
    bytes
      .iter()
      .fold(0_u32, |value, byte| value.wrapping_shl(u8::BITS) | u32::from(*byte)),
  )
}

/// Whether the registry form `text` has five fields of the digits that each takes, which give `bytes` again.
fn spells(text: &str, bytes: [u8; GUID_STORED_BYTES]) -> Option<bool> {
  let fields: Vec<&str> = text.split(GUID_SEPARATOR).collect();
  let [time_low, time_middle, time_high, clock, node] = fields.as_slice() else {
    return Some(false);
  };
  let widths = fields.iter().map(|field| field.len()).eq(GUID_FIELD_DIGITS);
  let rest = [bytes_of(clock)?, bytes_of(node)?].concat().try_into().ok()?;
  let rebuilt = stored_guid(
    number(time_low)?,
    u16::try_from(number(time_middle)?).ok()?,
    u16::try_from(number(time_high)?).ok()?,
    rest,
  );
  Some(widths && rebuilt == bytes)
}

/// The outcome of `data`, 16 bytes of a GUID as stored, or `None` for too few bytes: its registry form is the
/// lowercase hexadecimal of its five fields, the first three of them little-endian, and those fields give the bytes
/// again.
pub(super) fn guid(data: &[u8]) -> Option<&'static str> {
  let bytes = ByteReader::new(data).array().ok()?;
  let held = spells(&Guid::from_bytes(bytes).to_string(), bytes).unwrap_or(false);
  Some(outcome(true, held))
}

/// The outcome of `data`, the four bytes of a code, or `None` for too few bytes: their hexadecimal gives them again.
pub(super) fn four_character_code(data: &[u8]) -> Option<&'static str> {
  let code = FourCharacterCode::new(ByteReader::new(data).array().ok()?);
  let held = bytes_of(&code.hexadecimal()).as_deref() == Some(code.bytes().as_slice());
  Some(outcome(true, held))
}
