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

//! The header of each version by its pattern, and the bytes that can begin one (section 3.1 of each version).

use super::support::header;
use crate::utilities::id3v2_skip::header::Id3v2Header;

/// The length of the tag that `bytes` holds, where they hold a header.
fn length_of(bytes: [u8; 10]) -> Option<u64> {
  Id3v2Header::read(&bytes).map(Id3v2Header::tag_length)
}

#[test]
fn reads_the_header_of_each_version_by_its_pattern() {
  // "a 257 bytes long tag is represented as $00 00 02 01" (id3-v2-3 section 3.1)
  let size = [0, 0, 2, 1];
  assert_eq!(length_of(header(2, 0, size)), Some(267));
  assert_eq!(length_of(header(3, 0, size)), Some(267));
  assert_eq!(length_of(header(4, 0, size)), Some(267));
  // the footer of version 4 alone: "('total size' - 20) bytes"
  assert_eq!(length_of(header(4, 0x10, size)), Some(277));
  assert_eq!(length_of(header(3, 0x10, size)), Some(267));
  assert_eq!(length_of(header(5, 0x10, size)), Some(267));
  assert_eq!(length_of(header(3, 0xff, size)), Some(267));
  // the largest size, 28 bits
  assert_eq!(length_of(header(4, 0x10, [0x7f; 4])), Some((1 << 28) - 1 + 20));
  let read = Id3v2Header::read(&[0x49, 0x44, 0x33, 4, 0xfe, 0, 0, 0, 0, 0]).unwrap();
  assert_eq!(
    (read.major_version(), read.revision(), read.tag_length()),
    (4, 0xfe, 10)
  );
}

#[test]
fn refuses_bytes_that_break_the_pattern() {
  let size = [0, 0, 2, 1];
  let mut broken = Vec::new();
  for (place, byte) in [(0, b'i'), (1, b'd'), (2, b'4'), (3, 0xff), (4, 0xff)] {
    let mut bytes = header(3, 0, size);
    bytes[place] = byte;
    broken.push(bytes);
  }
  for place in 6..10 {
    let mut bytes = header(3, 0, size);
    bytes[place] = 0x80;
    broken.push(bytes);
  }
  for bytes in broken {
    assert_eq!(Id3v2Header::read(&bytes), None, "{bytes:02x?}");
  }
}

#[test]
fn tells_the_bytes_that_can_begin_a_header() {
  let whole = header(4, 0xff, [0x7f, 0, 0, 0]);
  for length in 0..=10 {
    assert!(Id3v2Header::can_begin(&whole[..length]), "{length}");
  }
  for bytes in [
    &b"X"[..],
    b"IE",
    b"ID4",
    b"ID3\xff",
    b"ID3\x04\xff",
    b"ID3\x04\x00\x00\x80",
  ] {
    assert!(!Id3v2Header::can_begin(bytes), "{bytes:02x?}");
  }
  let mut longer = whole.to_vec();
  longer.push(0);
  assert!(!Id3v2Header::can_begin(&longer));
}
