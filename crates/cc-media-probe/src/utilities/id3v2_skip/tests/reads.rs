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

//! The reads of a header: no tag, a header cut short, a failure, and no byte read past the one that decides, as the
//! maintainer chose at the review of plan revision 115.

use std::io;

use super::support::{extent_of, header, leading, tagged};
use crate::Limits;
use crate::input::tests::{Scripted, run};
use crate::input::{Budget, Filled, Memory, NoOptionalMemory, Refusal, Refused, fill};
use crate::utilities::id3v2_skip::{LeadingId3v2, id3v2_ending, leading_id3v2};

#[test]
fn finds_no_tag_or_a_short_header() {
  let mut budget = Budget::new(&Limits::new());
  let found = |bytes: &[u8], budget: &mut Budget| leading(&mut Memory::new(bytes), budget);
  assert_eq!(found(b"fLaC\0\0\0\x22\0\0\0", &mut budget), LeadingId3v2::Absent);
  assert_eq!(found(b"IDX", &mut budget), LeadingId3v2::Absent);
  assert_eq!(found(b"ID3\x04", &mut budget), LeadingId3v2::Short(Filled::End(4)));
  assert_eq!(found(b"", &mut budget), LeadingId3v2::Short(Filled::End(0)));
  let whole = header(4, 0, [0; 4]);
  let mut limited = Budget::new(&Limits::new().with_bytes_read(4));
  let refused = Refused::at(Refusal::BytesRead, 4);
  assert_eq!(
    found(&whole, &mut limited),
    LeadingId3v2::Short(Filled::Limited(4, refused))
  );
  let mut unavailable = Scripted::unavailable_from(&whole, 6);
  let short = leading(&mut unavailable, &mut budget);
  assert_eq!(short, LeadingId3v2::Short(Filled::Unavailable(6)));
}

/// The review of plan revision 115 read the check of bytes in memory that begin with `fLaC` use the five bytes that a
/// read limit allowed, which left none for the format's signature of four: the check reads one byte, which decides,
/// and the signature fits. Each byte that breaks the pattern is the last that the check reads.
#[test]
fn reads_no_byte_past_the_one_that_breaks_the_pattern() {
  let flac = b"fLaC\0\0\0\x22";
  let mut source = Memory::new(flac);
  let mut budget = Budget::new(&Limits::new().with_bytes_read(5));
  assert_eq!(leading(&mut source, &mut budget), LeadingId3v2::Absent);
  assert_eq!(budget.usage().bytes_read(), 1);
  let mut signature = [0_u8; 4];
  let filled = run(async { fill!(&mut source, &mut budget, &mut NoOptionalMemory, 0, &mut signature) })
    .0
    .unwrap();
  assert_eq!((filled, signature), (Filled::Complete, *b"fLaC"));
  let whole = header(4, 0, [0; 4]);
  for (place, byte, read) in [
    (0, b'i', 1),
    (1, b'd', 2),
    (2, b'4', 3),
    (3, 0xff, 4),
    (4, 0xff, 5),
    (6, 0x80, 7),
    (9, 0x80, 10),
  ] {
    let mut bytes = whole;
    bytes[place] = byte;
    let mut budget = Budget::new(&Limits::new());
    assert_eq!(leading(&mut Memory::new(&bytes), &mut budget), LeadingId3v2::Absent);
    assert_eq!(budget.usage().bytes_read(), read, "{place}");
  }
}

/// The review of plan revision 115 read a source that fails past the byte that decides end the check that this byte
/// had already decided: no read is made past it. A failure before the byte that decides fails the check.
#[test]
fn makes_no_read_past_the_byte_that_decides_that_could_fail() {
  let mut budget = Budget::new(&Limits::new());
  let mut failing = Scripted::failing(b"fLaC\0\0\0\x22\0\0", 2, io::ErrorKind::BrokenPipe);
  assert_eq!(leading(&mut failing, &mut budget), LeadingId3v2::Absent);
  let whole = header(4, 0, [0; 4]);
  let mut failing = Scripted::failing(&whole, 2, io::ErrorKind::BrokenPipe);
  let failed = run(leading_id3v2(&mut failing, &mut budget, &mut NoOptionalMemory, 0)).0;
  assert_eq!(failed.unwrap_err().position, Some(2));
}

#[test]
fn gives_the_failure_of_a_read() {
  let bytes = tagged(3, 1000, &[]);
  let mut budget = Budget::new(&Limits::new());
  let mut failing = Scripted::failing(&bytes[..30], 0, io::ErrorKind::BrokenPipe);
  assert!(
    run(leading_id3v2(&mut failing, &mut budget, &mut NoOptionalMemory, 0))
      .0
      .is_err()
  );
  let mut failing = Scripted::failing(&bytes[..30], 20, io::ErrorKind::BrokenPipe);
  let extent = extent_of(&mut failing, &mut budget);
  let failed = run(id3v2_ending(&mut failing, &mut budget, &mut NoOptionalMemory, &extent)).0;
  assert!(failed.is_err());
}
