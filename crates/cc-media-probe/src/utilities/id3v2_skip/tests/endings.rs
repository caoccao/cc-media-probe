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

//! Where the input ended past a tag, as the review of plan revision 115 asked: a length that the input stated and a
//! read contradicted, a limit's refusal with its position, a last byte that cannot be read, and a tag that ends past
//! the last position.

use std::io;

use super::support::{ending, extent_in, extent_of, header, leading_at, next_byte, tagged};
use crate::input::tests::{LastBytes, Scripted, Unmeasured, run};
use crate::input::{BlockCache, Budget, Delivery, Failure, Filled, InternalSource, RawPositional, Refusal, Refused};
use crate::utilities::id3v2_skip::{Id3v2Ending, LeadingId3v2};
use crate::{Limit, Limits};

/// A positional input that states a length of 256 bytes and holds `.0`, as one that shrank once it stated it.
struct Shrunk(Vec<u8>);

impl RawPositional for Shrunk {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    let start = usize::try_from(position).unwrap().min(self.0.len());
    let available = &self.0[start..];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    std::future::ready(Ok(count))
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    std::future::ready(Ok(Some(256)))
  }
}

/// A length that the input stated, which a read at the tag's end that found nothing contradicts, settles nothing:
/// the tag's last byte tells, which is not there where the input shrank from 256 bytes to 70, where the review of
/// plan revision 115 read a block cache take a tag that ends at 192 for whole, and is there where it shrank to 192.
#[test]
fn reads_the_tag_s_last_byte_where_a_read_contradicts_the_length_that_the_input_stated() {
  for (held, expected) in [(70, Id3v2Ending::Inside), (192, Id3v2Ending::Exactly)] {
    let mut bytes = tagged(3, 182, &[]);
    bytes.truncate(held);
    let mut cache = BlockCache::sized(Shrunk(bytes), 64, 2);
    let mut budget = Budget::new(&Limits::new());
    assert_eq!(run(cache.length()).0.unwrap(), Some(256));
    let extent = extent_of(&mut cache, &mut budget);
    let filled = next_byte(&mut cache, &mut budget, 192);
    assert_eq!((extent.end(), filled), (Some(192), Filled::End(0)));
    assert_eq!(ending(&mut cache, &mut budget, &extent), expected, "{held}");
  }
}

/// A limit that refuses the read of the tag's last byte names where reading stopped, the position of the input's read
/// that it refused, as the review of plan revision 115 asked, which read the limit alone: with blocks of 64 bytes and
/// a read limit of 65, the read of the byte at 191 reads the byte at 128 and is refused at 129.
#[test]
fn names_where_the_limit_refused_the_read_of_the_tag_s_last_byte() {
  let bytes = tagged(3, 182, &[]);
  let mut cache = BlockCache::sized(Unmeasured::new(&bytes, None), 64, 2);
  let mut budget = Budget::new(&Limits::new().with_bytes_read(65));
  let extent = extent_of(&mut cache, &mut budget);
  assert_eq!(next_byte(&mut cache, &mut budget, 192), Filled::End(0));
  let refused = Refused::at(Refusal::BytesRead, 129);
  assert_eq!(ending(&mut cache, &mut budget, &extent), Id3v2Ending::Limited(refused));
  assert_eq!(budget.usage().bytes_read(), 65);
}

/// A source that has delivered nothing and whose every read the read limit refuses.
struct Refusing;

impl InternalSource for Refusing {
  fn read_at(
    &mut self,
    _budget: &mut Budget,
    position: u64,
    _buffer: &mut [u8],
  ) -> impl Future<Output = Result<Delivery, Failure>> {
    std::future::ready(Ok(Delivery::Limited(Refused::at(Refusal::BytesRead, position))))
  }

  fn read_now(&mut self, _budget: &mut Budget, _position: u64, _buffer: &mut [u8]) -> Option<Delivery> {
    None
  }

  fn delivered_before(&self, _position: u64) -> bool {
    false
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    std::future::ready(Ok(None))
  }

  fn bytes_read(&self) -> u64 {
    0
  }
}

/// Where the read limit refuses the read of the tag's last byte, the input's end is nowhere that the reads can tell.
#[test]
fn names_the_limit_that_refused_the_read_of_the_tag_s_last_byte() {
  let mut budget = Budget::new(&Limits::new());
  let extent = extent_in(&tagged(3, 1000, &[]));
  let refused = Refused::at(Refusal::BytesRead, 1009);
  assert_eq!(
    ending(&mut Refusing, &mut budget, &extent),
    Id3v2Ending::Limited(refused)
  );
  assert_eq!(budget.exhausted(), Vec::<Limit>::new());
}

/// A tag's last byte that can no longer be read leaves the input's end nowhere that the reads can tell, rather than
/// inside the tag, as the review of plan revision 115 asked: an input of unknown length gives nothing at the tag's end,
/// and the byte before it is unavailable, beside one where that byte is not there.
#[test]
fn tells_a_last_byte_that_cannot_be_read_from_one_that_is_not_there() {
  let bytes = tagged(3, 1000, &[]);
  let sources = [
    (
      Scripted::unavailable_within(&bytes[..30], 1009..1010),
      Id3v2Ending::Unavailable,
    ),
    (Scripted::waiting(&bytes[..30]), Id3v2Ending::Inside),
  ];
  for (mut source, expected) in sources {
    let mut budget = Budget::new(&Limits::new());
    let extent = extent_of(&mut source, &mut budget);
    assert_eq!(next_byte(&mut source, &mut budget, 1010), Filled::End(0));
    assert_eq!(ending(&mut source, &mut budget, &extent), expected);
  }
}

/// A tag that ends past the last position that an offset names is cut short, as no input holds it whole, where the
/// review of plan revision 115 read a header at `u64::MAX - 10` whose size counts a byte take the input of the greatest
/// length for one that ends with the tag; a tag that ends at that position ends with that input.
#[test]
fn cuts_short_a_tag_that_ends_past_the_last_position() {
  for (size, end, expected) in [
    (1, None, Id3v2Ending::Inside),
    (0, Some(u64::MAX), Id3v2Ending::Exactly),
  ] {
    let bytes = header(3, 0, [0, 0, 0, size]);
    let mut source = LastBytes(&bytes);
    let mut budget = Budget::new(&Limits::new());
    let LeadingId3v2::Present(extent) = leading_at(&mut source, &mut budget, u64::MAX - 10) else {
      panic!("no tag");
    };
    assert_eq!(extent.end(), end);
    assert_eq!(ending(&mut source, &mut budget, &extent), expected);
  }
}
