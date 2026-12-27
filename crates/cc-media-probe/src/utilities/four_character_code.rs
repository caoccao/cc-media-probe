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

//! `FourCharacterCode`, the four bytes that name a box, a chunk, a sample entry or a handler, such as the box type of
//! ISO/IEC 14496-12:2015, clause 4.2, or a RIFF chunk's identifier, which the byte reader reads. A code names what it
//! names by its bytes, so it compares, orders and hashes by them, and the report writes it as those bytes in lowercase
//! hexadecimal, two digits a byte, as a raw codec identifier of bytes is written (`api.md` section 6.4;
//! `json-output.md` section 7.3), so `avc1` is `61766331` whatever bytes a code holds.

use super::encode_bytes;
use super::readers::FOUR_CHARACTER_CODE_LENGTH;

/// A four-character code, as stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct FourCharacterCode([u8; FOUR_CHARACTER_CODE_LENGTH]);

impl FourCharacterCode {
  /// The code of these bytes as stored, which a table of known codes can name as a constant.
  pub(crate) const fn new(bytes: [u8; FOUR_CHARACTER_CODE_LENGTH]) -> FourCharacterCode {
    FourCharacterCode(bytes)
  }

  /// The bytes as stored.
  pub(crate) fn bytes(self) -> [u8; FOUR_CHARACTER_CODE_LENGTH] {
    self.0
  }

  /// The bytes in lowercase hexadecimal, the value of a raw identifier of bytes.
  pub(crate) fn hexadecimal(self) -> String {
    encode_bytes(&self.0)
  }
}

#[cfg(test)]
mod tests {
  use super::FourCharacterCode;

  #[test]
  fn writes_its_bytes_in_lowercase_hexadecimal() {
    assert_eq!(FourCharacterCode::new(*b"avc1").hexadecimal(), "61766331");
    assert_eq!(
      FourCharacterCode::new([0x00, 0xff, 0x0a, 0x20]).hexadecimal(),
      "00ff0a20"
    );
    assert_eq!(FourCharacterCode::new(*b"TCOD").bytes(), *b"TCOD");
    assert!(FourCharacterCode::new(*b"abcd") < FourCharacterCode::new(*b"abce"));
  }
}
