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

//! `BlockCache`, the seekable path: positional reads of a raw input through a cache of aligned blocks (plan section
//! 8.7), so that a walk that reads a file's end, or reads a range twice, is served from the cache while the block that
//! holds the range stays there: the cache holds at most `CACHED_BLOCKS` blocks, reuses the one used least recently, and
//! gives back its optional blocks to a buffer that the probe requires, after which a range of a block that left is
//! read and charged again, as the review of G3.6's items asked of the guide that said otherwise. A pending read is
//! asked again with the same range, since the future holds it until it is ready (`api.md` section 9.3, "Repeated
//! requests").
//!
//! Each read of the input is clamped to the read allowance before it is issued (plan section 7.5, "Limits are
//! exact"). Once the allowance is used up, the input's stated length, which is exact without a read (`api.md`
//! section 4.4), tells a read at or past the end, which gives the end, from one that the limit keeps from being
//! issued; the length is asked once, then or at the end of the probe. A query that fails then fails the read, with
//! the input's error and no position, since `api.md` section 4.4 makes a failed query of the length the error of
//! kind `SourceFailed` without a byte offset: detection or a walk that stops on it ends with that error, as the
//! review of plan Phase 3, task 7, asked.

use std::io;

use super::blocks::{Blocks, Step};
use super::constants::{BLOCK_SIZE, CACHED_BLOCKS};
use super::raw::retried;
use super::{Budget, Delivery, Failure, InternalSource, RawPositional, Refusal, Refused};

/// What the input answered when its length was asked, which it is once.
#[derive(Debug)]
enum LengthAnswer {
  /// The length was not asked yet.
  Unasked,
  /// The length, where the input states one.
  Stated(Option<u64>),
}

/// A positional or seekable input read through a block cache.
#[derive(Debug)]
pub(crate) struct BlockCache<Raw> {
  raw: Raw,
  blocks: Blocks,
  length: LengthAnswer,
}

impl<Raw> BlockCache<Raw> {
  /// The cache over `raw`, with the library's block size and number of blocks.
  pub(crate) fn new(raw: Raw) -> BlockCache<Raw> {
    BlockCache::sized(raw, BLOCK_SIZE, CACHED_BLOCKS)
  }

  /// The cache over `raw`, with `capacity` blocks of `block_size` bytes.
  pub(crate) fn sized(raw: Raw, block_size: usize, capacity: usize) -> BlockCache<Raw> {
    BlockCache {
      raw,
      blocks: Blocks::new(block_size, capacity),
      length: LengthAnswer::Unasked,
    }
  }
}

impl<Raw: RawPositional> BlockCache<Raw> {
  /// The length that the input states, asked once, or the failure of its query, which has no position.
  async fn stated_length(&mut self) -> Result<Option<u64>, Failure> {
    if let LengthAnswer::Stated(length) = self.length {
      return Ok(length);
    }
    let length = retried!(self.raw.length().await).map_err(|cause| Failure::new(None, cause))?;
    self.length = LengthAnswer::Stated(length);
    Ok(length)
  }
}

impl<Raw: RawPositional> InternalSource for BlockCache<Raw> {
  async fn read_at(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure> {
    loop {
      let (index, at, length) = match self.blocks.step(position, buffer) {
        Step::Served(count) => return Ok(Delivery::Bytes(count)),
        Step::End => return Ok(Delivery::Bytes(0)),
        Step::Missing { start } => match self.blocks.slot(budget, start) {
          Ok(()) => continue,
          Err(refusal) => return Ok(Delivery::Limited(Refused::at(refusal, start))),
        },
        Step::Read {
          index,
          position: at,
          length,
        } => (index, at, length),
      };
      let allowed = budget.allowance(length);
      if allowed == 0 {
        match self.stated_length().await? {
          Some(stated) if position >= stated => {
            self.blocks.state_length(stated);
            continue;
          }
          _ => return Ok(Delivery::Limited(Refused::at(Refusal::BytesRead, at))),
        }
      }
      let Some(target) = self.blocks.target(index, allowed) else {
        return Ok(Delivery::Bytes(0));
      };
      let count = retried!(self.raw.read_at(at, target).await).map_err(|cause| Failure::new(Some(at), cause))?;
      budget.count_read(count.min(allowed));
      self.blocks.complete(index, at, allowed, count);
    }
  }

  fn read_now(&mut self, _budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    match self.blocks.step(position, buffer) {
      Step::Served(count) => Some(Delivery::Bytes(count)),
      Step::End => Some(Delivery::Bytes(0)),
      Step::Read { .. } | Step::Missing { .. } => None,
    }
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn delivered_before(&self, position: u64) -> bool {
    self.blocks.delivered_before(position)
  }

  /// The length that the input states, which is exact without a read, or else the one that a read observed.
  async fn length(&mut self) -> io::Result<Option<u64>> {
    let stated = self.stated_length().await.map_err(|failure| failure.cause)?;
    Ok(stated.or_else(|| self.blocks.observed_length()))
  }

  fn observed_length(&self) -> Option<u64> {
    self.blocks.observed_length()
  }

  fn known_length(&self) -> Option<u64> {
    match self.length {
      LengthAnswer::Stated(Some(length)) => Some(length),
      _ => self.blocks.observed_length(),
    }
  }

  fn end_bound(&self) -> Option<u64> {
    self.known_length().into_iter().chain(self.blocks.end_bound()).min()
  }

  fn reclaim(&mut self, budget: &mut Budget) -> bool {
    self.blocks.reclaim(budget)
  }

  fn give_back_sparing(&mut self, budget: &mut Budget, from: u64, to: u64) -> bool {
    self.blocks.give_back_sparing(budget, from, to)
  }

  fn release(&mut self, budget: &mut Budget) {
    self.blocks.release(budget);
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn bytes_read(&self) -> u64 {
    self.blocks.delivered()
  }
}

#[cfg(test)]
mod tests {
  use std::io::{self, Cursor};

  use super::BlockCache;
  use crate::input::tests::{Interrupting, Unmeasured, run};
  use crate::input::{Budget, Delivery, InternalSource, Refusal, Refused, Seekable, poll_once};
  use crate::{Limit, Limits};

  #[test]
  fn serves_a_range_read_once_from_its_block_and_asks_the_length_once() -> io::Result<()> {
    let mut cache = BlockCache::sized(Seekable(Cursor::new((0..20).collect::<Vec<u8>>())), 8, 2);
    let mut budget = Budget::new(&Limits::new());
    let mut buffer = [0; 4];
    assert_eq!(cache.read_now(&mut budget, 2, &mut buffer), None);
    assert_eq!(
      poll_once(cache.read_at(&mut budget, 2, &mut buffer)).unwrap().unwrap(),
      Delivery::Bytes(4)
    );
    assert_eq!(buffer, [2, 3, 4, 5]);
    assert_eq!(cache.read_now(&mut budget, 6, &mut buffer), Some(Delivery::Bytes(2)));
    assert_eq!((cache.bytes_read(), budget.usage().bytes_read()), (8, 8));
    assert_eq!(poll_once(cache.length()).unwrap()?, Some(20));
    assert_eq!(poll_once(cache.length()).unwrap()?, Some(20));
    assert_eq!(
      poll_once(cache.read_at(&mut budget, 20, &mut buffer)).unwrap().unwrap(),
      Delivery::Bytes(0)
    );
    assert_eq!(cache.read_now(&mut budget, 21, &mut buffer), Some(Delivery::Bytes(0)));
    assert!(cache.delivered_before(20) && cache.delivered_before(2) && !cache.delivered_before(21));
    cache.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
    Ok(())
  }

  #[test]
  fn retries_an_interrupted_read_and_keeps_what_arrived_before_a_failure() {
    let mut cache = BlockCache::sized(Interrupting::new(b"abcdefgh", Some(6)), 4, 2);
    let mut budget = Budget::new(&Limits::new());
    let mut buffer = [0; 8];
    let (first, _) = run(cache.read_at(&mut budget, 0, &mut buffer));
    assert_eq!(first.unwrap(), Delivery::Bytes(4));
    assert_eq!(&buffer[..4], b"abcd");
    let (served, _) = run(cache.read_at(&mut budget, 4, &mut buffer));
    assert_eq!(served.unwrap(), Delivery::Bytes(2));
    // The read of the block's rest at 6 fails, whatever position the walker wanted inside it.
    let failed = run(cache.read_at(&mut budget, 7, &mut buffer)).0.unwrap_err();
    assert_eq!(
      (failed.position, failed.cause.kind()),
      (Some(6), io::ErrorKind::BrokenPipe)
    );
    assert_eq!(cache.bytes_read(), 6);
    assert!(cache.delivered_before(6));
    let (length, _) = run(cache.length());
    assert_eq!(length.unwrap(), None);
  }

  #[test]
  fn clamps_each_read_to_the_allowance_and_takes_the_stated_length_for_the_end() {
    let bytes: Vec<u8> = (0..20).collect();
    let mut cache = BlockCache::sized(Seekable(Cursor::new(bytes.clone())), 8, 2);
    let mut budget = Budget::new(&Limits::new().with_bytes_read(5));
    let mut buffer = [0; 8];
    let read = poll_once(cache.read_at(&mut budget, 0, &mut buffer)).unwrap().unwrap();
    assert_eq!((read, budget.usage().bytes_read()), (Delivery::Bytes(5), 5));
    let limited = poll_once(cache.read_at(&mut budget, 5, &mut buffer)).unwrap().unwrap();
    assert_eq!(limited, Delivery::Limited(Refused::at(Refusal::BytesRead, 5)));
    // The input states 20 bytes, so a read at the end gives it without a read.
    let end = poll_once(cache.read_at(&mut budget, 20, &mut buffer)).unwrap().unwrap();
    assert_eq!((end, cache.delivered_before(20)), (Delivery::Bytes(0), true));
    assert_eq!((cache.bytes_read(), budget.exhausted()), (5, Vec::new()));
    assert_eq!(poll_once(cache.length()).unwrap().unwrap(), Some(20));
    // Exactly the input's bytes: the stated length ends it at once.
    let mut whole = BlockCache::sized(Seekable(Cursor::new(bytes)), 32, 1);
    let mut exact = Budget::new(&Limits::new().with_bytes_read(20));
    let read = poll_once(whole.read_at(&mut exact, 0, &mut buffer)).unwrap().unwrap();
    assert_eq!(read, Delivery::Bytes(8));
    let end = poll_once(whole.read_at(&mut exact, 20, &mut buffer)).unwrap().unwrap();
    assert_eq!((end, whole.bytes_read()), (Delivery::Bytes(0), 20));
  }

  #[test]
  fn leaves_a_read_limited_where_the_length_is_unknown_and_fails_it_where_its_query_fails() {
    let mut unknown = BlockCache::sized(Unmeasured::new(b"abcdef", None), 4, 1);
    let mut budget = Budget::new(&Limits::new().with_bytes_read(4));
    let mut buffer = [0; 4];
    assert_eq!(
      run(unknown.read_at(&mut budget, 0, &mut buffer)).0.unwrap(),
      Delivery::Bytes(4)
    );
    let limited = run(unknown.read_at(&mut budget, 4, &mut buffer)).0.unwrap();
    assert_eq!(limited, Delivery::Limited(Refused::at(Refusal::BytesRead, 4)));
    let failing = io::ErrorKind::TimedOut;
    let mut failed = BlockCache::sized(Unmeasured::new(b"abcdef", Some(failing)), 4, 1);
    let mut budget = Budget::new(&Limits::new().with_bytes_read(0));
    // The read fails with the query's error, at no position (`api.md` section 4.4), and the length is asked again
    // at the probe's own query.
    let failure = run(failed.read_at(&mut budget, 6, &mut buffer)).0.unwrap_err();
    assert_eq!((failure.position, failure.cause.kind()), (None, failing));
    assert_eq!(run(failed.length()).0.unwrap_err().kind(), failing);
  }

  #[test]
  fn names_the_working_memory_where_it_cannot_hold_the_first_block() {
    let mut cache = BlockCache::sized(Seekable(Cursor::new(vec![1; 8])), 8, 2);
    let mut budget = Budget::new(&Limits::new().with_working_memory(7));
    let mut buffer = [0; 2];
    let limited = poll_once(cache.read_at(&mut budget, 0, &mut buffer)).unwrap().unwrap();
    assert_eq!(limited, Delivery::Limited(Refused::at(Refusal::WorkingMemory, 0)));
    assert_eq!(
      (budget.exhausted(), cache.bytes_read()),
      (vec![Limit::WorkingMemory], 0)
    );
  }
}
