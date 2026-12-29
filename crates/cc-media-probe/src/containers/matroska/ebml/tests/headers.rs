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
    assert!(ElementHeader::is_identifier(identifier), "{identifier:x}");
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
    let number = bytes.iter().fold(0, |value, byte| value << 8 | u32::from(*byte));
    assert!(!ElementHeader::is_identifier(number), "{number:x}");
  }
  // A number of one byte whose marker asks for more, and one with bytes behind the ID.
  for number in [0x40, 0x1F43, 0xEC00_0000] {
    assert!(!ElementHeader::is_identifier(number), "{number:x}");
  }
}

/// What the first bytes of an element tell before the rest of its header is there.
#[test]
fn the_first_bytes_say_which_element_it_is_and_how_long_its_header_is() {
  let cluster = [0x1F, 0x43, 0xB6, 0x75, 0x40, 0x02, 0xA3];
  for (read, begun) in [
    (0, None),
    (3, None),
    // A size stands behind every ID, and its first byte says how long it is.
    (4, Some((0x1F43_B675, 5))),
    (5, Some((0x1F43_B675, 6))),
    (6, Some((0x1F43_B675, 6))),
    (7, Some((0x1F43_B675, 6))),
  ] {
    assert_eq!(ElementHeader::begin(&cluster[..read]), begun, "{read}");
    assert!(ElementHeader::can_start(0x1F43_B675, &cluster[..read]));
    assert_eq!(
      ElementHeader::can_start(0x1C53_BB6B, &cluster[..read]),
      read < 2,
      "{read}"
    );
    assert_eq!(ElementHeader::can_start(0xEC, &cluster[..read]), read == 0, "{read}");
  }
  // The byte that is no size belongs to the header, and what is no ID begins nothing.
  assert_eq!(ElementHeader::begin(&[0xEC, 0x00, 0xEC]), Some((0xEC, 2)));
  assert_eq!(ElementHeader::begin(&[0xFF, 0x81]), None);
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
  // The ID is asked for by itself, since it alone ends what stands ahead of it.
  assert_eq!(read(&[0x1A, 0x45]), Err(HeaderStop::Short(4)));
  assert_eq!(read(&[0x1A, 0x45, 0xDF, 0xA3]), Err(HeaderStop::Short(5)));
}
