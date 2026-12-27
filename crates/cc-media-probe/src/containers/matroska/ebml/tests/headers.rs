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

//! An element's header against RFC 8794's tables 2, 3, 4, 6 and 7, with erratum 7191.

use crate::containers::matroska::ebml::header::{Damage, ElementHeader, HeaderStop};

/// The ID, the size and the length of the header that `bytes` begin with.
fn read(bytes: &[u8]) -> Result<(u32, Option<u64>, usize), HeaderStop> {
  ElementHeader::read(bytes).map(|header| (header.identifier, header.size, header.length))
}

#[test]
fn takes_the_identifiers_that_the_specification_allows() {
  // The least and the most of each length (table 4), and those that table 3 calls valid.
  for bytes in [
    &[0x80][..],
    &[0x81],
    &[0xBF],
    &[0xFE],
    &[0x40, 0x7F],
    &[0x7F, 0xFE],
    &[0x20, 0x3F, 0xFF],
    &[0x3F, 0xFF, 0xFE],
    &[0x10, 0x1F, 0xFF, 0xFF],
    &[0x1F, 0xFF, 0xFF, 0xFE],
  ] {
    let identifier = bytes.iter().fold(0, |value, byte| value << 8 | u32::from(*byte));
    let header = [bytes, &[0x81]].concat();
    assert_eq!(read(&header), Ok((identifier, Some(1), header.len())), "{bytes:x?}");
  }
  // All bits set, a shorter form, and more than 4 bytes.
  for bytes in [
    &[0xFF][..],
    &[0x40, 0x00],
    &[0x40, 0x01],
    &[0x40, 0x3F],
    &[0x40, 0x7E],
    &[0x7F, 0xFF],
    &[0x20, 0x3F, 0xFE],
    &[0x3F, 0xFF, 0xFF],
    &[0x10, 0x1F, 0xFF, 0xFE],
    &[0x1F, 0xFF, 0xFF, 0xFF],
    &[0x0F, 0xFF, 0xFF, 0xFF],
    &[0x00, 0x00, 0x00, 0x00],
  ] {
    let header = [bytes, &[0x81]].concat();
    assert_eq!(
      read(&header),
      Err(HeaderStop::Damaged(Damage::Identifier)),
      "{bytes:x?}"
    );
  }
}

#[test]
fn takes_a_size_of_every_length_and_the_unknown_one() {
  for length in 1..=8_usize {
    let form = |value: u64| {
      let marked = 1_u64 << (7 * length) | value;
      [&[0xEC][..], &marked.to_be_bytes()[8 - length..]].concat()
    };
    let every_bit = (1_u64 << (7 * length)) - 1;
    for (value, size) in [
      (0, Some(0)),
      (2, Some(2)),
      (every_bit - 1, Some(every_bit - 1)),
      (every_bit, None),
    ] {
      assert_eq!(read(&form(value)), Ok((0xEC, size, length + 1)), "{length} {value}");
    }
    // The bytes of the header alone say how long it is, once its size begins.
    let whole = form(2);
    for cut in 0..whole.len() {
      let least = match cut {
        0 => 1,
        1 => 2,
        _ => length + 1,
      };
      assert_eq!(read(&whole[..cut]), Err(HeaderStop::Short(least)), "{length} {cut}");
    }
  }
  assert_eq!(read(&[0xEC, 0x00]), Err(HeaderStop::Damaged(Damage::Size)));
  assert_eq!(read(&[0x1A, 0x45]), Err(HeaderStop::Short(5)));
}
