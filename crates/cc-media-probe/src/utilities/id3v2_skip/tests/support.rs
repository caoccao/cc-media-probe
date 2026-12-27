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

//! What the skip's tests share: headers and tags written to order, the skip over one source and over each, and the
//! sources that it reads.

use std::io::Cursor;

use crate::Limits;
use crate::input::tests::{Scripted, Unmeasured, run};
use crate::input::{
  BlockCache, Budget, Filled, Forward, InternalSource, Memory, NoOptionalMemory, Seekable, Window, fill,
};
use crate::utilities::id3v2_skip::skip::Id3v2Extent;
use crate::utilities::id3v2_skip::{Id3v2Ending, LeadingId3v2, id3v2_ending, leading_id3v2};

/// The header of a tag of `major` version with `flags` and the synchsafe size `size`.
pub(super) fn header(major: u8, flags: u8, size: [u8; 4]) -> [u8; 10] {
  let [first, second, third, fourth] = size;
  [0x49, 0x44, 0x33, major, 0, flags, first, second, third, fourth]
}

/// The tag of `major` version and the size `size`, followed by `size` bytes of its body and `after`.
pub(super) fn tagged(major: u8, size: u16, after: &[u8]) -> Vec<u8> {
  let [high, low] = size.to_be_bytes();
  let synchsafe = [0, (high << 1) | (low >> 7), low & 0x7f];
  let mut bytes = header(major, 0, [0, synchsafe[0], synchsafe[1], synchsafe[2]]).to_vec();
  bytes.extend(std::iter::repeat_n(0, usize::from(size)));
  bytes.extend_from_slice(after);
  bytes
}

/// What the skip finds at `position` of `source`, under `budget`.
pub(super) fn leading_at<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  position: u64,
) -> LeadingId3v2 {
  run(leading_id3v2(source, budget, &mut NoOptionalMemory, position))
    .0
    .unwrap()
}

/// What the skip finds at the start of `source`, under `budget`.
pub(super) fn leading<Source: InternalSource>(source: &mut Source, budget: &mut Budget) -> LeadingId3v2 {
  leading_at(source, budget, 0)
}

/// The extent of the tag at the start of `source`, under `budget`.
pub(super) fn extent_of<Source: InternalSource>(source: &mut Source, budget: &mut Budget) -> Id3v2Extent {
  match leading(source, budget) {
    LeadingId3v2::Present(extent) => extent,
    other => panic!("no tag: {other:?}"),
  }
}

/// The extent of the tag at the start of `bytes`.
pub(super) fn extent_in(bytes: &[u8]) -> Id3v2Extent {
  extent_of(&mut Memory::new(bytes), &mut Budget::new(&Limits::new()))
}

/// Where the input of `source` ended past the tag of `extent`, under `budget`.
pub(super) fn ending<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  extent: &Id3v2Extent,
) -> Id3v2Ending {
  run(id3v2_ending(source, budget, &mut NoOptionalMemory, extent))
    .0
    .unwrap()
}

/// A seekable reader of `bytes` under a block cache of two blocks of 64 bytes.
pub(super) fn cache(bytes: &[u8]) -> BlockCache<Seekable<Cursor<Vec<u8>>>> {
  BlockCache::sized(Seekable(Cursor::new(bytes.to_vec())), 64, 2)
}

/// A forward-only reader of `bytes` under a window whose detection is over, as a walk reads it.
pub(super) fn window(bytes: &[u8]) -> Window<Forward<Cursor<Vec<u8>>>> {
  let mut window = Window::new(Forward(Cursor::new(bytes.to_vec())));
  window.end_detection();
  window
}

/// What a skip over one source found past the tag: the tag's end, the read of 4 bytes there with what it filled, where
/// the input ended where that read gave nothing, and the bytes read.
#[derive(Debug, PartialEq)]
pub(super) struct Skipped {
  pub(super) end: u64,
  pub(super) next: (Filled, [u8; 4]),
  pub(super) ending: Option<Id3v2Ending>,
  pub(super) bytes_read: u64,
}

/// The skip over the tag at the start of `source`, under `limits`, and the read of 4 bytes past it.
pub(super) fn skipped<Source: InternalSource>(mut source: Source, limits: &Limits) -> Skipped {
  let mut budget = Budget::new(limits);
  let extent = extent_of(&mut source, &mut budget);
  let end = extent.end().unwrap();
  let mut next = [0_u8; 4];
  let filled = run(async { fill!(&mut source, &mut budget, &mut NoOptionalMemory, end, &mut next) })
    .0
    .unwrap();
  let ending = (filled == Filled::End(0)).then(|| ending(&mut source, &mut budget, &extent));
  Skipped {
    end,
    next: (filled, next),
    ending,
    bytes_read: budget.usage().bytes_read(),
  }
}

/// The skip over `bytes` under `limits` over bytes in memory, a block cache, a forward-only window, a source of
/// unknown length that serves nothing at once, and a block cache of blocks of 64 bytes over an input that does not
/// know its length.
pub(super) fn over_each_source(bytes: &[u8], limits: &Limits) -> [Skipped; 5] {
  [
    skipped(Memory::new(bytes), limits),
    skipped(cache(bytes), limits),
    skipped(window(bytes), limits),
    skipped(Scripted::waiting(bytes), limits),
    skipped(BlockCache::sized(Unmeasured::new(bytes, None), 64, 2), limits),
  ]
}

/// What the read of the byte at `position` of `source`, under `budget`, filled.
pub(super) fn next_byte<Source: InternalSource>(source: &mut Source, budget: &mut Budget, position: u64) -> Filled {
  let mut byte = [0_u8; 1];
  run(async { fill!(source, budget, &mut NoOptionalMemory, position, &mut byte) })
    .0
    .unwrap()
}
