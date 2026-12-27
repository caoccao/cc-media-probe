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

//! `Blocks`, the bookkeeping of the block cache: which aligned blocks it holds, what a read must fill, and the end
//! that a read observed, with whether it is the input's length. It issues no read itself, so that the reads stay in
//! the cache's one async function. Each block's storage is zeroed once, when its slot first takes a read, and keeps
//! a count of the bytes read into it, so a source that delivers one byte a call never makes the cache zero the rest
//! of the block again, as the review of plan Phase 3, task 6, found. The end of the furthest delivery is kept apart
//! from the blocks, so that the evidence of the byte before an end outlives the block that held it, as the second
//! review of that task found, which read byte 71, then eight earlier blocks, and then nothing at 72.
//!
//! Each block is charged to the working memory before it is reserved (plan section 7.5); the list of blocks is a
//! fixed array inside the cache, at most `CACHED_BLOCKS` slots, so a larger cache charges no more for it, which a
//! list reserved at the cache's capacity would. The first block is required, so one that does not fit names the
//! working memory; every further block is optional, so one that does not fit marks nothing and the block used least
//! recently is reused instead, and a buffer that the walk requires takes them back ("Optional memory gives way").
//! So a larger cache never reads less than a smaller one under the same limit.

use super::constants::CACHED_BLOCKS;
use super::{Budget, Refusal};
use crate::utilities::{narrow, widen};

/// The blocks of a seekable input that the cache holds, each aligned to the block size.
#[derive(Debug)]
pub(crate) struct Blocks {
  block_size: usize,
  capacity: usize,
  /// The blocks held, each in a slot of its own; a slot without one is free.
  held: [Option<Block>; CACHED_BLOCKS],
  /// A count of the steps, which tells which block was used least recently.
  clock: u64,
  /// The position at which a read that delivered nothing observed the end, or the length that the input states.
  end: Option<u64>,
  /// Whether `end` is the input's length: the byte before it was delivered, or the input states it.
  exact_end: bool,
  delivered: u64,
  /// The position just after the furthest byte delivered, which no block's reuse forgets.
  furthest: u64,
}

/// One block: its start, its storage, the bytes read into it so far, and when it was last used.
#[derive(Debug)]
struct Block {
  start: u64,
  /// The block's storage, zeroed once up to the bytes that a read was given room for.
  data: Vec<u8>,
  /// The bytes of `data` that reads delivered, from its start.
  filled: usize,
  last_use: u64,
}

impl Block {
  /// The position just after the bytes read of the block.
  fn filled_end(&self) -> u64 {
    self.start.saturating_add(widen(self.filled))
  }

  /// Whether the block holds the byte at `position`.
  fn holds(&self, position: u64) -> bool {
    self.start <= position && position < self.filled_end()
  }

  /// Whether the block holds any of the bytes from `from` to `to`.
  fn holds_any(&self, from: u64, to: u64) -> bool {
    self.start < to && from < self.filled_end()
  }
}

/// What a request needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
  /// This many bytes were copied from a block.
  Served(usize),
  /// No block holds the block that starts at `start`, which a slot must take first.
  Missing {
    /// The start of the block, aligned to the block size.
    start: u64,
  },
  /// The input has ended at or before the position.
  End,
  /// Read `length` bytes at `position` into the spare part of block `index`, then ask again.
  Read {
    /// The block that the read fills.
    index: usize,
    /// Where the read starts: the end of what the block holds.
    position: u64,
    /// How many bytes the read asks for: the rest of the block.
    length: usize,
  },
}

impl Blocks {
  /// A cache of `capacity` blocks of `block_size` bytes, from 1 to `CACHED_BLOCKS`, none of them held yet.
  pub(crate) fn new(block_size: usize, capacity: usize) -> Blocks {
    Blocks {
      block_size,
      capacity: capacity.clamp(1, CACHED_BLOCKS),
      held: [const { None }; CACHED_BLOCKS],
      clock: 0,
      end: None,
      exact_end: false,
      delivered: 0,
      furthest: 0,
    }
  }

  /// Serves what a block holds at `position`, or says which read fills it.
  pub(crate) fn step(&mut self, position: u64, buffer: &mut [u8]) -> Step {
    if buffer.is_empty() || self.end.is_some_and(|end| position >= end) {
      return Step::End;
    }
    self.clock = self.clock.wrapping_add(1);
    let start = position.saturating_sub(position.checked_rem(widen(self.block_size)).unwrap_or(0));
    let found = |slot: &Option<Block>| slot.as_ref().is_some_and(|block| block.start == start);
    let Some(index) = self.held.iter().position(found) else {
      return Step::Missing { start };
    };
    let Some(block) = self.held.get_mut(index).and_then(Option::as_mut) else {
      return Step::End;
    };
    block.last_use = self.clock;
    let filled_end = block.filled_end();
    if position < filled_end {
      let held = block
        .data
        .get(narrow(position.saturating_sub(block.start))..block.filled)
        .unwrap_or_default();
      let count = held.len().min(buffer.len());
      if let (Some(target), Some(origin)) = (buffer.get_mut(..count), held.get(..count)) {
        target.copy_from_slice(origin);
      }
      return Step::Served(count);
    }
    if self.end.is_some_and(|end| filled_end >= end) {
      return Step::End;
    }
    Step::Read {
      index,
      position: filled_end,
      length: self.block_size.saturating_sub(block.filled),
    }
  }

  /// The spare part of block `index` that a read of `length` bytes fills, from the end of what it holds. Storage
  /// that an earlier read was given room for is not zeroed again.
  pub(crate) fn target(&mut self, index: usize, length: usize) -> Option<&mut [u8]> {
    let block = self.held.get_mut(index).and_then(Option::as_mut)?;
    let end = block.filled.saturating_add(length);
    if block.data.len() < end {
      block.data.resize(end, 0);
    }
    block.data.get_mut(block.filled..end)
  }

  /// Keeps the `count` bytes that a read of `length` bytes at `position` delivered into block `index`. A read that
  /// delivered none observed the end at or before `position`, which is the input's length once the byte before it
  /// was delivered (plan section 7.5, "The end of the input is observed").
  pub(crate) fn complete(&mut self, index: usize, position: u64, length: usize, count: usize) {
    let count = count.min(length);
    if let Some(block) = self.held.get_mut(index).and_then(Option::as_mut) {
      block.filled = block.filled.saturating_add(count);
    }
    self.delivered = self.delivered.saturating_add(widen(count));
    if count > 0 {
      self.furthest = self.furthest.max(position.saturating_add(widen(count)));
    }
    if count == 0 {
      self.end = Some(position);
      self.exact_end = false;
    }
    self.exact_end = self.exact_end || self.end.is_some_and(|end| self.delivered_before(end));
  }

  /// The bytes that the input delivered.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn delivered(&self) -> u64 {
    self.delivered
  }

  /// Keeps `length`, the length that the input states, which is exact without a read (`api.md` section 4.4), so a
  /// read at or past it gives the end without asking the input, whatever the read allowance.
  pub(crate) fn state_length(&mut self, length: u64) {
    self.end = Some(length);
    self.exact_end = true;
  }

  /// The input's length that a read observed, or that the input states: the position at which a read gave nothing,
  /// once the byte before it was delivered (`api.md` section 4.4). A read that gave nothing beyond a gap
  /// establishes none.
  pub(crate) fn observed_length(&self) -> Option<u64> {
    self.end.filter(|_| self.exact_end)
  }

  /// The position at or before which the input ends, as a read that gave nothing showed it or the input stated it,
  /// whether or not it is the length.
  pub(crate) fn end_bound(&self) -> Option<u64> {
    self.end
  }

  /// Whether the byte just before `position` was delivered, so that a read at `position` that gave nothing found
  /// the end exactly there: the furthest delivery ended at `position`, or a held block has the byte. An input that
  /// keeps its length has delivered nothing beyond a position at which a read gives nothing, so there the furthest
  /// delivery alone tells, whichever blocks the cache still holds.
  pub(crate) fn delivered_before(&self, position: u64) -> bool {
    let Some(last) = position.checked_sub(1) else {
      return true;
    };
    self.furthest == position
      || self.held.iter().flatten().any(|block| block.holds(last))
      || (self.exact_end && self.end == Some(position))
  }

  /// The number of blocks held.
  fn count(&self) -> usize {
    self.held.iter().flatten().count()
  }

  /// Takes a block for `start`: a new one while the cache has room and the working memory holds it, or else the one
  /// used least recently, emptied. The first block is required, so one that does not fit names the working memory;
  /// a further block is optional, and one that does not fit marks nothing.
  pub(crate) fn slot(&mut self, budget: &mut Budget, start: u64) -> Result<(), Refusal> {
    let count = self.count();
    let free = self
      .held
      .iter()
      .position(Option::is_none)
      .filter(|_| count < self.capacity);
    if let Some(index) = free {
      let size = self.block_size;
      let data = if count == 0 {
        budget.require(None, |budget| budget.try_allocate(size))
      } else {
        budget.try_allocate(size)
      };
      match data {
        Ok(data) => {
          if let Some(slot) = self.held.get_mut(index) {
            *slot = Some(Block {
              start,
              data,
              filled: 0,
              last_use: self.clock,
            });
          }
          return Ok(());
        }
        Err(_) if count == 0 => return Err(Refusal::WorkingMemory),
        Err(_) => {}
      }
    }
    let oldest = self.held.iter_mut().flatten().min_by_key(|block| block.last_use);
    if let Some(block) = oldest {
      block.start = start;
      block.filled = 0;
    }
    Ok(())
  }

  /// Gives back every block but the one used last, which is all that a cache of one block holds, and says whether
  /// it gave any back.
  pub(crate) fn reclaim(&mut self, budget: &mut Budget) -> bool {
    let newest = self
      .held
      .iter()
      .enumerate()
      .filter_map(|(index, slot)| Some((index, slot.as_ref()?.last_use)))
      .max_by_key(|(_, last_use)| *last_use)
      .map(|(index, _)| index);
    let mut given = false;
    for (index, slot) in self.held.iter_mut().enumerate() {
      if Some(index) != newest
        && let Some(block) = slot.take()
      {
        budget.free(block.data);
        given = true;
      }
    }
    given
  }

  /// Gives back one block that holds none of the bytes from `from` to `to`, the one that holds the fewest bytes
  /// first, then the one used least recently, and says whether it gave one back. Once a read of the input failed, the
  /// blocks hold the only copy of their bytes that the probe can have, since it asks the input nothing more, so they
  /// go one at a time and never the one that holds a byte that the read needs (`Holdings`), as the maintainer chose at
  /// the second review of G3.6's items, which read a working memory of 131,230 bytes give back the block that H.264
  /// needed and keep one of 4 bytes that detection held already.
  pub(crate) fn give_back_sparing(&mut self, budget: &mut Budget, from: u64, to: u64) -> bool {
    let fewest = self
      .held
      .iter_mut()
      .filter(|slot| slot.as_ref().is_some_and(|block| !block.holds_any(from, to)))
      .min_by_key(|slot| slot.as_ref().map(|block| (block.filled, block.last_use)));
    let Some(block) = fewest.and_then(Option::take) else {
      return false;
    };
    budget.free(block.data);
    true
  }

  /// Releases every block and returns its charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    for block in self.held.iter_mut().filter_map(Option::take) {
      budget.free(block.data);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{Blocks, Step};
  use crate::input::{Budget, Refusal};
  use crate::{Limit, Limits};

  /// Fills what `step` asks to read from `bytes`, and gives the step that serves the request then, with blocks
  /// taken under an unbounded budget.
  fn serve(blocks: &mut Blocks, bytes: &[u8], position: u64, buffer: &mut [u8]) -> Step {
    served(blocks, &mut Budget::new(&Limits::new()), bytes, position, buffer)
  }

  /// Fills what `step` asks to read from `bytes`, taking blocks under `budget`, and gives the step that serves the
  /// request then, or a slot's refusal as `Step::Missing`.
  fn served(blocks: &mut Blocks, budget: &mut Budget, bytes: &[u8], position: u64, buffer: &mut [u8]) -> Step {
    loop {
      match blocks.step(position, buffer) {
        Step::Missing { start } => {
          if blocks.slot(budget, start).is_err() {
            return Step::Missing { start };
          }
        }
        Step::Read {
          index,
          position: at,
          length,
        } => {
          let start = usize::try_from(at).unwrap().min(bytes.len());
          let available = &bytes[start..];
          let count = available.len().min(length);
          blocks.target(index, length).unwrap()[..count].copy_from_slice(&available[..count]);
          blocks.complete(index, at, length, count);
        }
        served => return served,
      }
    }
  }

  #[test]
  fn reads_each_aligned_block_once_and_reuses_the_one_used_least_recently() {
    let bytes: Vec<u8> = (0..40).collect();
    let mut blocks = Blocks::new(8, 2);
    let mut buffer = [0; 4];
    assert_eq!(serve(&mut blocks, &bytes, 10, &mut buffer), Step::Served(4));
    assert_eq!(buffer, [10, 11, 12, 13]);
    assert_eq!(serve(&mut blocks, &bytes, 14, &mut buffer), Step::Served(2));
    assert_eq!(blocks.delivered(), 8);
    assert_eq!(serve(&mut blocks, &bytes, 0, &mut buffer), Step::Served(4));
    assert_eq!(serve(&mut blocks, &bytes, 9, &mut buffer), Step::Served(4));
    assert_eq!(serve(&mut blocks, &bytes, 24, &mut buffer), Step::Served(4));
    assert_eq!(blocks.delivered(), 24);
    assert!(blocks.delivered_before(10) && !blocks.delivered_before(1));
    assert_eq!(serve(&mut blocks, &bytes, 2, &mut buffer), Step::Served(4));
    assert_eq!(blocks.delivered(), 32);
    assert!(blocks.delivered_before(0));
  }

  #[test]
  fn observes_the_end_with_a_read_that_delivers_nothing() {
    let bytes = [1, 2, 3];
    let mut blocks = Blocks::new(8, 1);
    let mut buffer = [0; 4];
    assert_eq!(serve(&mut blocks, &bytes, 0, &mut buffer), Step::Served(3));
    assert_eq!(serve(&mut blocks, &bytes, 3, &mut buffer), Step::End);
    assert_eq!(blocks.step(5, &mut buffer), Step::End);
    assert_eq!(blocks.step(0, &mut []), Step::End);
    assert!(blocks.delivered_before(3) && !blocks.delivered_before(4));
    assert_eq!(blocks.observed_length(), Some(3));
    assert_eq!(blocks.target(9, 1), None);
  }

  #[test]
  fn establishes_no_length_from_an_end_beyond_a_gap() {
    let bytes = [1; 20];
    let mut blocks = Blocks::new(8, 2);
    let mut buffer = [0; 4];
    assert_eq!(serve(&mut blocks, &bytes, 0, &mut buffer), Step::Served(4));
    assert_eq!(serve(&mut blocks, &bytes, 24, &mut buffer), Step::End);
    assert_eq!(blocks.observed_length(), None);
    assert_eq!(serve(&mut blocks, &bytes, 16, &mut buffer), Step::Served(4));
    assert_eq!(serve(&mut blocks, &bytes, 20, &mut buffer), Step::End);
    assert_eq!(blocks.observed_length(), Some(20));
  }

  #[test]
  fn keeps_the_evidence_of_the_byte_before_the_end_once_its_block_is_reused() {
    let bytes = [7; 72];
    let mut blocks = Blocks::new(8, 8);
    let mut buffer = [0; 1];
    assert_eq!(serve(&mut blocks, &bytes, 71, &mut buffer), Step::Served(1));
    for start in (0..64).step_by(8) {
      assert_eq!(serve(&mut blocks, &bytes, start, &mut buffer), Step::Served(1));
    }
    // The block of byte 71 now holds byte 0, and the furthest delivery still ends at 72.
    assert!(blocks.held.iter().flatten().all(|block| block.start < 64));
    // The read at 72 takes the slot of block 0, which leaves byte 7 unknown but the end exact.
    assert_eq!(serve(&mut blocks, &bytes, 72, &mut buffer), Step::End);
    assert_eq!(blocks.observed_length(), Some(72));
    assert!(blocks.delivered_before(72) && blocks.delivered_before(16));
    assert!(!blocks.delivered_before(8) && !blocks.delivered_before(65));
  }

  #[test]
  fn zeroes_a_block_once_whatever_the_size_of_its_reads() {
    let mut blocks = Blocks::new(8, 1);
    let mut buffer = [0; 8];
    assert_eq!(blocks.step(0, &mut buffer), Step::Missing { start: 0 });
    blocks.slot(&mut Budget::new(&Limits::new()), 0).unwrap();
    let Step::Read {
      index,
      position,
      length,
    } = blocks.step(0, &mut buffer)
    else {
      panic!("a read was expected");
    };
    blocks.target(index, length).unwrap()[0] = 5;
    blocks.complete(index, position, length, 1);
    // The storage keeps the room of the first read, so the read of the rest zeroes nothing again.
    let first = blocks.held[0].as_ref().unwrap();
    assert_eq!((first.data.len(), first.filled), (8, 1));
    let Step::Read { length, .. } = blocks.step(1, &mut buffer) else {
      panic!("a read was expected");
    };
    assert_eq!(blocks.target(index, length).map(|spare| spare.len()), Some(7));
    assert_eq!(blocks.step(0, &mut buffer), Step::Served(1));
    assert_eq!(buffer[0], 5);
  }

  /// The working memory of `blocks` blocks of 8 bytes.
  fn charged(blocks: u64) -> u64 {
    blocks.saturating_mul(8)
  }

  #[test]
  fn charges_its_first_block_as_required_and_every_further_block_as_optional() {
    let bytes: Vec<u8> = (0..40).collect();
    let mut buffer = [0; 4];
    let mut none = Budget::new(&Limits::new().with_working_memory(0));
    let mut blocks = Blocks::new(8, 2);
    assert_eq!(blocks.slot(&mut none, 0), Err(Refusal::WorkingMemory));
    assert_eq!(none.exhausted(), [Limit::WorkingMemory]);
    // Room for one block: the second is optional, so the cache reuses the first and marks nothing.
    let mut one = Budget::new(&Limits::new().with_working_memory(charged(1)));
    let mut blocks = Blocks::new(8, 2);
    assert_eq!(served(&mut blocks, &mut one, &bytes, 0, &mut buffer), Step::Served(4));
    assert_eq!(served(&mut blocks, &mut one, &bytes, 9, &mut buffer), Step::Served(4));
    assert_eq!((blocks.count(), one.working_memory()), (1, charged(1)));
    assert_eq!(one.exhausted(), []);
    assert_eq!(buffer, [9, 10, 11, 12]);
    blocks.release(&mut one);
    assert_eq!(one.working_memory(), 0);
  }

  #[test]
  fn gives_back_every_block_but_the_one_used_last() {
    let bytes: Vec<u8> = (0..40).collect();
    let mut buffer = [0; 2];
    let mut budget = Budget::new(&Limits::new());
    let mut blocks = Blocks::new(8, 4);
    assert!(!blocks.reclaim(&mut budget));
    for position in [17, 1, 9] {
      assert_eq!(
        served(&mut blocks, &mut budget, &bytes, position, &mut buffer),
        Step::Served(2)
      );
    }
    assert_eq!(budget.working_memory(), charged(3));
    assert!(blocks.reclaim(&mut budget));
    assert_eq!(budget.working_memory(), charged(1));
    assert_eq!(blocks.step(9, &mut buffer), Step::Served(2));
    assert!(!blocks.reclaim(&mut budget));
    blocks.release(&mut budget);
    assert_eq!((budget.working_memory(), blocks.count()), (0, 0));
  }

  #[test]
  fn gives_back_one_block_at_a_time_the_fewest_bytes_first_and_never_one_that_a_read_needs() {
    let bytes: Vec<u8> = (0..30).collect();
    let mut budget = Budget::new(&Limits::new());
    let mut blocks = Blocks::new(8, 4);
    // Blocks 0, 8 and 16 hold 8 bytes each, and block 24 the input's last 6.
    for (position, length) in [(0, 8), (24, 6), (8, 8), (16, 2)] {
      let mut buffer = vec![0; length];
      assert!(matches!(
        served(&mut blocks, &mut budget, &bytes, position, &mut buffer),
        Step::Served(_)
      ));
    }
    assert_eq!(budget.working_memory(), charged(4));
    // The read of bytes 20 to 26 spares blocks 16 and 24; blocks 0 and 8 hold as many bytes, and block 0 was used
    // first.
    let starts = |blocks: &Blocks| {
      blocks
        .held
        .iter()
        .flatten()
        .map(|block| block.start)
        .collect::<Vec<_>>()
    };
    assert!(blocks.give_back_sparing(&mut budget, 20, 26));
    assert_eq!(
      (starts(&blocks), budget.working_memory()),
      (vec![24, 8, 16], charged(3))
    );
    assert!(blocks.give_back_sparing(&mut budget, 20, 26));
    assert_eq!(starts(&blocks), vec![24, 16]);
    assert!(!blocks.give_back_sparing(&mut budget, 20, 26));
    // A range that no block holds spares none: the block of the fewest bytes goes first, though it was used last.
    assert_eq!(blocks.step(24, &mut [0; 2]), Step::Served(2));
    assert!(blocks.give_back_sparing(&mut budget, 30, 40));
    assert_eq!(starts(&blocks), vec![16]);
    assert_eq!(blocks.step(16, &mut [0; 8]), Step::Served(8));
    assert!(blocks.give_back_sparing(&mut budget, 0, 16));
    assert_eq!((blocks.count(), budget.working_memory()), (0, 0));
    assert!(!blocks.give_back_sparing(&mut budget, 0, 0));
  }

  #[test]
  fn gives_the_end_at_a_length_that_the_input_states_without_a_read() {
    let mut blocks = Blocks::new(8, 1);
    let mut buffer = [0; 4];
    blocks.state_length(12);
    assert_eq!(blocks.step(12, &mut buffer), Step::End);
    assert_eq!(blocks.step(20, &mut buffer), Step::End);
    assert_eq!(blocks.observed_length(), Some(12));
    assert!(blocks.delivered_before(12) && !blocks.delivered_before(11));
  }
}
