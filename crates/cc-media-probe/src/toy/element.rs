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

//! `Element`, an element header of the toy format read at a position: its code and the range of its body
//! (`docs/design/toy-format.md` section 2.2).

use super::constants::{CODE_LENGTH, ELEMENT_HEADER_LENGTH};
use crate::utilities::ByteReader;

/// An element: where it starts, its code, and the range of its body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Element {
  /// The position of the element header.
  pub(crate) position: u64,
  /// The four-character code, `code` of section 2.2.
  pub(crate) code: [u8; CODE_LENGTH],
  /// The position of the body.
  pub(crate) body_start: u64,
  /// The position after the body.
  pub(crate) body_end: u64,
}

impl Element {
  /// Reads an element header at `position`, or `None` when its body would end beyond the largest offset.
  pub(crate) fn parse(position: u64, header: [u8; ELEMENT_HEADER_LENGTH]) -> Option<Element> {
    let mut reader = ByteReader::new(&header);
    // code (section 2.2)
    let code = reader.four_character_code().ok()?;
    // length of the body (section 2.2)
    let length = reader.big_endian::<u32>().ok()?;
    let body_start = position.checked_add(u64::try_from(ELEMENT_HEADER_LENGTH).ok()?)?;
    let body_end = body_start.checked_add(u64::from(length))?;
    Some(Element {
      position,
      code,
      body_start,
      body_end,
    })
  }

  /// The length of the body.
  pub(crate) fn body_length(&self) -> u64 {
    self.body_end.saturating_sub(self.body_start)
  }
}

#[cfg(test)]
mod tests {
  use super::Element;

  #[test]
  fn reads_the_code_and_the_range_of_the_body() {
    let element = Element::parse(12, *b"STRM\x00\x00\x00\x07").unwrap();
    assert_eq!(element.code, *b"STRM");
    assert_eq!((element.position, element.body_start, element.body_end), (12, 20, 27));
    assert_eq!(element.body_length(), 7);
  }

  #[test]
  fn refuses_a_body_that_would_end_beyond_the_largest_offset() {
    assert_eq!(Element::parse(u64::MAX - 8, *b"LIST\x00\x00\x00\x01"), None);
    assert_eq!(Element::parse(u64::MAX, *b"LIST\x00\x00\x00\x00"), None);
    assert!(Element::parse(u64::MAX - 8, *b"LIST\x00\x00\x00\x00").is_some());
  }
}
