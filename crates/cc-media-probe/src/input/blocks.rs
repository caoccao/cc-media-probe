/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! review of that task found, which read byte 71, then eight earlier blocks, and then nothing at 72. Plan Phase 3,
//! task 7, charges each block to the working memory, the first required and the rest optional (plan section 7.5,
//! "Optional memory gives way").

use crate::utilities::{narrow, widen};

/// The blocks of a seekable input that the cache holds, each aligned to the block size.
#[derive(Debug)]
pub(crate) struct Blocks {
  block_size: usize,
  capacity: usize,
  held: Vec<Block>,
  /// A count of the steps, which tells which block was used least recently.
  clock: u64,
  /// The position at which a read that delivered nothing observed the end.
  end: Option<u64>,
  /// Whether the byte before `end` was delivered, so that the end is the input's length.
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
}

/// What a request needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
  /// This many bytes were copied from a block.
  Served(usize),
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
  /// A cache of `capacity` blocks of `block_size` bytes, none of them held yet.
  pub(crate) fn new(block_size: usize, capacity: usize) -> Blocks {
    Blocks {
      block_size,
      capacity,
      held: Vec::new(),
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
    let index = match self.held.iter().position(|block| block.start == start) {
      Some(index) => index,
      None => self.slot(start),
    };
    let Some(block) = self.held.get_mut(index) else {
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
    let block = self.held.get_mut(index)?;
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
    if let Some(block) = self.held.get_mut(index) {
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
  pub(crate) fn delivered(&self) -> u64 {
    self.delivered
  }

  /// The input's length that a read observed: the position at which a read gave nothing, once the byte before it was
  /// delivered (`api.md` section 4.4). A read that gave nothing beyond a gap establishes none.
  pub(crate) fn observed_length(&self) -> Option<u64> {
    self.end.filter(|_| self.exact_end)
  }

  /// Whether the byte just before `position` was delivered, so that a read at `position` that gave nothing found
  /// the end exactly there: the furthest delivery ended at `position`, or a held block has the byte. An input that
  /// keeps its length has delivered nothing beyond a position at which a read gives nothing, so there the furthest
  /// delivery alone tells, whichever blocks the cache still holds.
  pub(crate) fn delivered_before(&self, position: u64) -> bool {
    let Some(last) = position.checked_sub(1) else {
      return true;
    };
    self.furthest == position || self.held.iter().any(|block| block.holds(last))
  }

  /// A block for `start`: a new one while the cache has room, or else the one used least recently, emptied.
  fn slot(&mut self, start: u64) -> usize {
    if self.held.len() < self.capacity {
      self.held.push(Block {
        start,
        data: Vec::with_capacity(self.block_size),
        filled: 0,
        last_use: self.clock,
      });
      return self.held.len().saturating_sub(1);
    }
    let index = self
      .held
      .iter()
      .enumerate()
      .min_by_key(|(_, block)| block.last_use)
      .map_or(0, |(index, _)| index);
    if let Some(block) = self.held.get_mut(index) {
      block.start = start;
      block.filled = 0;
    }
    index
  }
}

#[cfg(test)]
mod tests {
  use super::{Blocks, Step};

  /// Fills what `step` asks to read from `bytes`, and gives the step that serves the request then.
  fn serve(blocks: &mut Blocks, bytes: &[u8], position: u64, buffer: &mut [u8]) -> Step {
    loop {
      match blocks.step(position, buffer) {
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
    assert!(blocks.held.iter().all(|block| block.start < 64));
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
    assert_eq!((blocks.held[0].data.len(), blocks.held[0].filled), (8, 1));
    let Step::Read { length, .. } = blocks.step(1, &mut buffer) else {
      panic!("a read was expected");
    };
    assert_eq!(blocks.target(index, length).map(|spare| spare.len()), Some(7));
    assert_eq!(blocks.step(0, &mut buffer), Step::Served(1));
    assert_eq!(buffer[0], 5);
  }
}
