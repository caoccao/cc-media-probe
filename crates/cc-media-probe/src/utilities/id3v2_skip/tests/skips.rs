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

//! The skip over every internal source, with the tags that plan Phase 3 names, one larger than the remaining input and
//! one larger than the read limit, and the largest tag that a header can state.

use std::io;

use super::support::{Skipped, header, over_each_source, skipped, tagged};
use crate::Limits;
use crate::input::{BlockCache, Filled, RawPositional, Refusal, Refused};
use crate::utilities::id3v2_skip::Id3v2Ending;

#[test]
fn skips_a_tag_from_its_header_alone_over_every_source() {
  let bytes = tagged(4, 20, b"next");
  let found = over_each_source(&bytes, &Limits::new());
  for (skipped, bytes_read) in found.iter().zip([14, 34, 34, 14, 34]) {
    let next = (Filled::Complete, *b"next");
    assert_eq!(
      skipped,
      &Skipped {
        end: 30,
        next,
        ending: None,
        bytes_read
      }
    );
  }
}

/// Plan Phase 3 names a tag larger than the remaining input: the skip reads its header alone, and where nothing
/// follows, the tag's last byte, which is not there, says that the input cut the tag short; an input that ends with
/// the tag ends exactly at its end, which a cache over an input that does not know its length learns from the tag's
/// last byte, in a block of its own.
#[test]
fn cuts_short_a_tag_larger_than_the_remaining_input() {
  let bytes = tagged(3, 1000, &[]);
  for skipped in over_each_source(&bytes[..30], &Limits::new()) {
    assert_eq!((skipped.end, skipped.next.0), (1010, Filled::End(0)));
    assert_eq!(skipped.ending, Some(Id3v2Ending::Inside));
  }
  for size in [20, 118] {
    for skipped in over_each_source(&tagged(3, size, &[]), &Limits::new()) {
      let end = 10 + u64::from(size);
      assert_eq!((skipped.end, skipped.ending), (end, Some(Id3v2Ending::Exactly)));
    }
  }
}

/// Plan Phase 3 names a tag larger than the budget: a positional input moves past it within a read limit of 1,000
/// bytes, reading the header and the bytes after the tag alone, while a forward-only input reads through it, which the
/// limit cuts short with all its bytes read (plan section 7.5).
#[test]
fn skips_a_tag_larger_than_the_read_limit_on_a_positional_input_alone() {
  let bytes = tagged(4, 2000, b"next");
  let limits = Limits::new().with_bytes_read(1000);
  let [memory, cached, windowed, scripted, unmeasured] = over_each_source(&bytes, &limits);
  for (skipped, bytes_read) in [(memory, 14), (cached, 64 + 30), (scripted, 14), (unmeasured, 64 + 30)] {
    assert_eq!((skipped.end, skipped.next), (2010, (Filled::Complete, *b"next")));
    assert_eq!(skipped.bytes_read, bytes_read);
  }
  let refused = Refused::at(Refusal::BytesRead, 2010);
  let (filled, _) = windowed.next;
  assert!(
    matches!(
      filled,
      Filled::Limited(
        0,
        Refused {
          refusal: Refusal::BytesRead,
          ..
        }
      )
    ),
    "{filled:?} {refused:?}"
  );
  assert_eq!((windowed.ending, windowed.bytes_read), (None, 1000));
}

/// An input of the largest tag, 256 MiB, generated as it is read.
struct Largest;

impl Largest {
  /// The tag's length, and the input's: the header, the largest size and the footer, then "next".
  const TAG: u64 = 10 + 0x0fff_ffff + 10;
  const LENGTH: u64 = Largest::TAG + 4;
}

impl Largest {
  /// The byte at `position`: the header's, a byte of "next" after the tag, and 0 inside the tag.
  fn byte_at(position: u64) -> u8 {
    let head = header(4, 0x10, [0x7f; 4]);
    let index = |from: u64| usize::try_from(position.checked_sub(from).unwrap()).unwrap();
    match position {
      0..10 => head[index(0)],
      _ if position >= Largest::TAG => b"next"[index(Largest::TAG)],
      _ => 0,
    }
  }
}

impl RawPositional for Largest {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    let mut count = 0_usize;
    for (at, byte) in (position..Largest::LENGTH).zip(buffer.iter_mut()) {
      *byte = Largest::byte_at(at);
      count = count.checked_add(1).unwrap();
    }
    std::future::ready(Ok(count))
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    std::future::ready(Ok(Some(Largest::LENGTH)))
  }
}

/// The largest tag, of 256 MiB, four times the default read limit, is skipped over a positional input with two blocks
/// read.
#[test]
fn skips_the_largest_tag_beyond_the_default_read_limit_over_a_positional_input() {
  let skipped = skipped(BlockCache::new(Largest), &Limits::new());
  assert_eq!(
    (skipped.end, skipped.next),
    (Largest::TAG, (Filled::Complete, *b"next"))
  );
  assert!(skipped.bytes_read < 1 << 20, "{}", skipped.bytes_read);
}
