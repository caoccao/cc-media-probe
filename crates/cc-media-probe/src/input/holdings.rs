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
//! `Holdings`, the internal source that gives only what another holds already, without asking its input: the bytes
//! in memory, the blocks that a cache filled and the pinned prefix that a forward-only input's window read. A probe
//! asks a source nothing more once a read of it failed, as the maintainer chose at the review of G3.6's items on
//! 2026-12-09 (`api.md` section 4.4), and reads its holdings instead:
//!
//! - **Detection's rules.** Once a read of detection's failed, detection judges its rules again over the holdings,
//!   since a read can leave bytes there that the store of the bytes held never took: that review read a forward-only
//!   source and a positional one fail at byte 266, in the header of the box after a `free` box of 262 bytes, whose
//!   read failed before H.264, which waited for bytes 8 to 16 that both sources held, had its turn
//!   (`docs/design/detection.md` section 5.1). A read that needs the input gives `Delivery::Unavailable` there, so
//!   that each rule has its turn.
//! - **The checks.** Where the bytes that a source delivered before the failure decide every rule, so that
//!   detection's outcome stands, the candidates' checks read the holdings too, and a read that needs the input gives
//!   the failure, which ends the probe with its original cause (R19). A walk reads them so, from plan Phase 5 on
//!   (plan section 7.6).
//! - **The working memory.** A buffer of the probe that does not fit beside the cache's blocks takes back a block
//!   for a read that names its range, one at a time, the one that holds the fewest bytes first and never one that
//!   holds a byte of that range, since once a read failed the blocks hold the only copy of their bytes that the probe
//!   can have, as the maintainer chose at the second review of G3.6's items: it read a working memory of 131,240
//!   bytes keep detection's store from the bytes 8 to 16 that H.264 waited for, beside two blocks that the holdings
//!   never gave back, and the cache's own rule, which keeps the block used last, give back at 131,230 bytes the
//!   block that held them and keep one of 4 bytes that the store held already.

use std::future::{Future, ready};
use std::io;

use super::{Budget, Delivery, Failure, InternalSource};

/// What `Source` holds already, read without asking its input. A read that needs the input gives the failure that
/// the holdings keep, or else `Delivery::Unavailable`, as a range beyond the pinned prefix does, so that a fill keeps
/// the bytes before it; and a block of the source's cache is given back only for a buffer of a read that names its
/// range, one at a time and never one that holds a byte of it, since once a read failed the blocks hold the only copy
/// of their bytes that the probe can have.
#[derive(Debug)]
pub(crate) struct Holdings<'source, Source> {
  source: &'source mut Source,
  failure: Option<Failure>,
}

impl<'source, Source> Holdings<'source, Source> {
  /// Returns an earlier failure if no check has needed the source since.
  pub(crate) fn take_failure(&mut self) -> Option<Failure> {
    self.failure.take()
  }

  /// What `source` holds, of which a read that needs the input gives `Unavailable`.
  pub(crate) fn new(source: &'source mut Source) -> Holdings<'source, Source> {
    Holdings { source, failure: None }
  }

  /// What `source` holds after `failure`, which a read that needs the input gives, once.
  pub(crate) fn failed(source: &'source mut Source, failure: Failure) -> Holdings<'source, Source> {
    let failure = Some(failure);
    Holdings { source, failure }
  }
}

impl<Source: InternalSource> InternalSource for Holdings<'_, Source> {
  fn read_at(
    &mut self,
    budget: &mut Budget,
    position: u64,
    buffer: &mut [u8],
  ) -> impl Future<Output = Result<Delivery, Failure>> {
    let read = match self.read_now(budget, position, buffer) {
      Some(delivery) => Ok(delivery),
      None => self.failure.take().map_or(Ok(Delivery::Unavailable), Err),
    };
    ready(read)
  }

  fn read_now(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    self.source.read_now(budget, position, buffer)
  }

  /// One block of the source's cache that holds none of the bytes from `from` to `to`, the one that holds the fewest
  /// bytes first (`InternalSource::give_back_sparing`); a buffer that names no read takes back none.
  fn reclaim_for(&mut self, budget: &mut Budget, from: u64, to: u64) -> bool {
    self.source.give_back_sparing(budget, from, to)
  }

  fn delivered_before(&self, position: u64) -> bool {
    self.source.delivered_before(position)
  }

  /// The length that the source knows already, since the input is not asked.
  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    ready(Ok(self.source.known_length()))
  }

  fn observed_length(&self) -> Option<u64> {
    self.source.observed_length()
  }

  fn known_length(&self) -> Option<u64> {
    self.source.known_length()
  }

  fn end_bound(&self) -> Option<u64> {
    self.source.end_bound()
  }

  fn detection_reach(&self) -> Option<u64> {
    self.source.detection_reach()
  }

  fn bytes_read(&self) -> u64 {
    self.source.bytes_read()
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;

  use super::Holdings;
  use crate::input::tests::{Interrupting, run};
  use crate::input::{BlockCache, Budget, Delivery, Filled, InternalSource, Memory, Window, WindowSizes, fill};
  use crate::input::{NoOptionalMemory, Room, Seekable, Sparing, poll_once};
  use crate::{Limit, Limits};

  /// What a fill of `length` bytes at `position` gives through what `source` holds.
  fn filled<Source: InternalSource>(source: &mut Source, position: u64, length: usize) -> (Filled, Vec<u8>) {
    let mut budget = Budget::new(&Limits::new());
    let mut buffer = vec![0; length];
    let mut holdings = Holdings::new(source);
    let filled = poll_once(async { fill!(&mut holdings, &mut budget, &mut NoOptionalMemory, position, &mut buffer) })
      .unwrap()
      .unwrap();
    (filled, buffer)
  }

  #[test]
  fn gives_the_blocks_that_a_cache_filled_before_a_read_failed_and_nothing_past_them() {
    let mut cache = BlockCache::sized(Interrupting::new(b"abcdefgh", Some(6)), 8, 2);
    let mut budget = Budget::new(&Limits::new());
    assert_eq!(
      run(cache.read_at(&mut budget, 0, &mut [0; 2])).0.unwrap(),
      Delivery::Bytes(2)
    );
    let failed = run(cache.read_at(&mut budget, 6, &mut [0; 2])).0.unwrap_err();
    assert_eq!(failed.position, Some(6));
    // Bytes 2 to 6 were delivered into the block and never asked for; the input is not asked again for 6.
    assert_eq!(filled(&mut cache, 2, 6), (Filled::Unavailable(4), b"cdef\0\0".to_vec()));
    assert_eq!(cache.bytes_read(), 6);
    let holdings = Holdings::new(&mut cache);
    assert_eq!((holdings.bytes_read(), holdings.delivered_before(6)), (6, true));
    assert_eq!(holdings.detection_reach(), None);
    cache.release(&mut budget);
  }

  #[test]
  fn gives_a_forward_only_input_s_pinned_prefix_while_detection_reads() {
    let sizes = WindowSizes {
      prefix: 16,
      window: 4,
      chunk: 4,
    };
    let mut window = Window::sized(Interrupting::new(b"abcdefgh", Some(6)), sizes);
    let mut budget = Budget::new(&Limits::new());
    // A read at 4 pins the bytes before it; the next fails at 6.
    let first = run(window.read_at(&mut budget, 4, &mut [0; 4])).0.unwrap();
    assert_eq!(first, Delivery::Bytes(2));
    assert!(run(window.read_at(&mut budget, 6, &mut [0; 2])).0.is_err());
    assert_eq!(filled(&mut window, 1, 4), (Filled::Complete, b"bcde".to_vec()));
    assert_eq!(filled(&mut window, 4, 4), (Filled::Unavailable(2), b"ef\0\0".to_vec()));
    let mut holdings = Holdings::new(&mut window);
    assert_eq!(holdings.detection_reach(), Some(16));
    assert_eq!(poll_once(holdings.length()).unwrap().unwrap(), None);
    assert_eq!((holdings.known_length(), holdings.end_bound()), (None, None));
    assert_eq!(window.bytes_read(), 6);
    window.release(&mut budget);
  }

  #[test]
  fn knows_the_length_that_the_source_knows_and_gives_back_a_block_only_for_a_read_that_spares_it() {
    let mut cache = BlockCache::sized(Seekable(Cursor::new(vec![1; 12])), 4, 2);
    let mut budget = Budget::new(&Limits::new().with_working_memory(8));
    assert_eq!(
      poll_once(cache.read_at(&mut budget, 0, &mut [0; 1])).unwrap().unwrap(),
      Delivery::Bytes(1)
    );
    assert_eq!(
      poll_once(cache.read_at(&mut budget, 8, &mut [0; 4])).unwrap().unwrap(),
      Delivery::Bytes(4)
    );
    assert_eq!(poll_once(cache.length()).unwrap().unwrap(), Some(12));
    let mut holdings = Holdings::new(&mut cache);
    assert_eq!(poll_once(holdings.length()).unwrap().unwrap(), Some(12));
    assert_eq!(
      (
        holdings.known_length(),
        holdings.observed_length(),
        holdings.end_bound()
      ),
      (Some(12), None, Some(12))
    );
    // Neither block is given back for a buffer that names no read; one of the read of bytes 9 to 11 gets block 0's
    // room, and block 8, which holds them, stays.
    assert!(!holdings.make_room(&mut budget));
    assert_eq!(budget.try_charge_memory(1), Err(Limit::WorkingMemory));
    let mut room = Sparing::new(&mut holdings, 9, 11);
    assert_eq!(
      budget.require(Some(&mut room), |budget| budget.try_charge_memory(4)),
      Ok(())
    );
    assert!(!Sparing::new(&mut holdings, 9, 11).make_room(&mut budget));
    let mut buffer = [0; 2];
    assert_eq!(holdings.read_now(&mut budget, 9, &mut buffer), Some(Delivery::Bytes(2)));
    assert_eq!(holdings.read_now(&mut budget, 0, &mut buffer), None);
    budget.release_memory(4);
    cache.release(&mut budget);
    let bytes = [1, 2, 3];
    let mut memory = Memory::new(&bytes);
    assert_eq!(filled(&mut memory, 1, 4), (Filled::End(2), vec![2, 3, 0, 0]));
    assert_eq!(Holdings::new(&mut memory).observed_length(), Some(3));
  }

  #[test]
  fn reads_nothing_of_an_input_that_was_never_asked() {
    let mut cache = BlockCache::sized(Interrupting::new(b"abcd", None), 4, 1);
    assert_eq!(filled(&mut cache, 0, 2), (Filled::Unavailable(0), vec![0, 0]));
    assert_eq!(cache.bytes_read(), 0);
  }
}
