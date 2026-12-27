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

//! The ID3v2 skip's target: the outcome of each kind of input, the bytes that the check of a header reads, a read
//! that stops as bytes in memory under the default limits never make one stop, and many inputs that start as a
//! header does without a `mismatch`.

use super::entry::skip;
use super::id3v2_skip;
use super::model::{Seen, modeled};
use crate::Limits;
use crate::fuzzing_entry_points::Parser;
use crate::input::tests::{LastBytes, Scripted, Unmeasured, run};
use crate::input::{BlockCache, Budget, InternalSource, Memory};

/// The outcome of `input`.
fn outcome(input: &[u8]) -> String {
  let reached = id3v2_skip(input);
  assert_eq!(reached.parser(), Some(Parser::Id3v2Skip));
  reached.outcome().to_owned()
}

#[test]
fn names_the_outcome_of_each_kind_of_input() {
  assert_eq!(outcome(b"fLaC\0\0\0\x22"), "no_tag");
  assert_eq!(outcome(b"ID3\x03\x00"), "short");
  assert_eq!(outcome(b""), "short");
  // a tag of 2 bytes followed by none, then by one
  assert_eq!(outcome(b"ID3\x03\x00\x00\x00\x00\x00\x02ab"), "tag");
  assert_eq!(outcome(b"ID3\x03\x00\x00\x00\x00\x00\x02abc"), "tag");
  assert_eq!(outcome(b"ID3\x03\x00\x00\x00\x00\x00\x02a"), "cut_short");
  // the footer of version 4 alone
  assert_eq!(outcome(b"ID3\x04\x00\x10\x00\x00\x00\x02ab"), "cut_short");
  assert_eq!(outcome(b"ID3\x03\x00\x10\x00\x00\x00\x02ab"), "tag");
}

#[test]
fn models_the_end_and_the_version_of_a_tag_and_the_bytes_that_its_check_reads() {
  let seen = modeled(b"ID3\x04\x01\x10\x00\x00\x02\x01");
  let expected = Seen::Tag {
    end: 10 + 257 + 10,
    version: (4, 1),
    cut_short: true,
  };
  assert_eq!(seen, (expected, 10));
  assert_eq!(modeled(b"ID3\x04\x01\x10\x00\x00\x82\x01"), (Seen::NoTag, 9));
  assert_eq!(modeled(b"fLaC"), (Seen::NoTag, 1));
  assert_eq!(modeled(b"ID3\x04"), (Seen::Short, 4));
}

/// What the skip sees at `position` of `source`, under `limits`.
fn seen<Source: InternalSource>(mut source: Source, limits: &Limits, position: u64) -> Option<(Seen, u64)> {
  run(skip(&mut source, &mut Budget::new(limits), position)).0.unwrap()
}

/// A read that stops as bytes in memory under the default limits never make one stop gives nothing to compare, which
/// the target names a mismatch, as the review of plan revision 115 asked, which read a limit's refusal of the tag's
/// last byte taken for a whole tag: a limit or a range that cannot be read in the header, at the tag's end and at its
/// last byte, and a tag that ends past the last position.
#[test]
fn sees_nothing_where_a_read_stops_as_bytes_in_memory_never_make_one_stop() {
  let tag = b"ID3\x03\x00\x00\x00\x00\x00\x02abnext";
  let whole = Some((
    Seen::Tag {
      end: 12,
      version: (3, 0),
      cut_short: false,
    },
    10,
  ));
  assert_eq!(seen(Memory::new(tag), &Limits::new(), 0), whole);
  let limited = Limits::new().with_bytes_read(5);
  assert_eq!(seen(Memory::new(tag), &limited, 0), None);
  assert_eq!(seen(Scripted::unavailable_from(tag, 5), &Limits::new(), 0), None);
  assert_eq!(seen(Memory::new(tag), &Limits::new().with_bytes_read(10), 0), None);
  assert_eq!(seen(Scripted::unavailable_from(tag, 12), &Limits::new(), 0), None);
  let mut cut = b"ID3\x03\x00\x00\x00\x00\x01\x36".to_vec();
  cut.resize(192, 0);
  let cache = BlockCache::sized(Unmeasured::new(&cut, None), 64, 2);
  assert_eq!(seen(cache, &Limits::new().with_bytes_read(65), 0), None);
  let unavailable = Scripted::unavailable_within(&cut[..30], 191..192);
  assert_eq!(seen(unavailable, &Limits::new(), 0), None);
  let far = b"ID3\x03\x00\x00\x00\x00\x00\x01";
  assert_eq!(seen(LastBytes(far), &Limits::new(), u64::MAX - 10), None);
}

/// Inputs that start with a header's identifier most of the time, with a size small enough to end inside the input
/// or just past it, give every outcome and never a `mismatch`.
#[test]
fn breaks_no_check_on_any_of_many_inputs() {
  let mut state = 0x9e37_79b9_7f4a_7c15_u64;
  let mut next = move || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
  };
  let mut seen = Vec::new();
  for _ in 0..3_000 {
    let random = next().to_le_bytes();
    let length = usize::from(random[0] % 40);
    let mut input: Vec<u8> = (0..length).map(|_| next().to_le_bytes()[0]).collect();
    if random[1] % 4 != 0 {
      for (byte, identifier) in input.iter_mut().zip(b"ID3") {
        *byte = *identifier;
      }
      // the version and the size below the pattern's bounds but now and then, and the size's three high bytes 0
      // most of the time
      let bound = if random[2] % 8 == 0 { 0xff } else { 0x7f };
      for (place, byte) in input.iter_mut().enumerate().skip(3) {
        let high_size = (6..9).contains(&place) && random[3] % 4 != 0;
        *byte = if high_size { 0 } else { *byte & bound };
      }
      if let Some(size) = input.get_mut(9) {
        *size %= 40;
      }
    }
    let outcome = outcome(&input);
    assert_ne!(outcome, "mismatch", "{input:02x?}");
    if !seen.contains(&outcome) {
      seen.push(outcome);
    }
  }
  seen.sort_unstable();
  assert_eq!(seen, ["cut_short", "no_tag", "short", "tag"]);
}
