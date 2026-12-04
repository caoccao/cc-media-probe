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

//! A model of the readers that detection asks for bytes, as the maintainer chose at the second review of the proposal:
//! the readers as they are (`limits.md` sections 4 and 5; plan section 8.7). Each read is clamped to the read allowance
//! before it is issued, and every range asked for and delivered is recorded. The rules keep what they learned between
//! passes, so detection asks only for bytes that no rule has read yet; the reader serves them from what it holds.
//!
//! - Bytes in memory copy the bytes asked for, each charged once; their length is known, and they take no buffer.
//! - A seekable source reads through the block cache: at most eight blocks of 64 KiB, the first of which it reserves
//!   before it first reads, and each further one where the working memory holds it; otherwise it gives up the block
//!   used least recently, whose bytes a later request reads again from that block's start, each charged again, as the
//!   library's cache does and the fourth review of the proposal asked, which read three bytes charged where the cache
//!   needs four. A block fills from its start, as much as each read delivers, until it holds the bytes asked: a reader
//!   that delivers whole blocks fills it in one read, and one that delivers less stops sooner. A source that states its
//!   length knows it; one that states none learns from a read that gives nothing that it ends there or before, which
//!   needs a byte of allowance, and knows its length only where the byte before was delivered (`api.md` section 4.4),
//!   as the fourth review asked, which read an empty read at 65,536 past a 110-byte input wait for a limit.
//! - A forward-only source reads through the window's pinned prefix of 64 KiB, which it reserves before it first reads,
//!   filled from the input's start up to the byte asked, as much as each read delivers; its end is observed only by a
//!   read that gives nothing.
//!
//! A buffer that the working memory cannot hold refuses the read, with that counter named, as the third review asked.

use std::rc::Rc;

use crate::constants::common::{BLOCK_LENGTH, CACHED_BLOCKS, PINNED_PREFIX_LENGTH};
use crate::input::{Counter, Input, end_held};
use crate::progress::Progress;

/// The kind of a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
  /// Bytes in memory.
  Memory,
  /// A seekable or positional source, through the block cache.
  Seekable {
    /// Whether the source states its length, as a file does; a caller's positional source may state none.
    length_stated: bool,
  },
  /// A forward-only source, through the window.
  ForwardOnly,
}

/// One read: the range that detection asked for, and the range that the source delivered, empty where the allowance,
/// the working memory or the source's reach refused it, or where it observed the input's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Read {
  /// The range asked for.
  pub asked: (usize, usize),
  /// The range delivered.
  pub delivered: (usize, usize),
}

/// A block of the cache: its start, the bytes read into it from there, and when it was last used.
#[derive(Clone, Copy, Debug)]
struct Block {
  start: usize,
  filled: usize,
  used: usize,
}

/// A source of an input's bytes, with a read allowance and a working memory.
pub struct Source<'bytes> {
  bytes: &'bytes [u8],
  kind: Kind,
  allowance: usize,
  memory: usize,
  delivery: usize,
  reserved: usize,
  limit: Counter,
  held: Vec<(usize, usize)>,
  spent: usize,
  blocks: Vec<Block>,
  clock: usize,
  furthest: usize,
  bound: Option<usize>,
  reads: Vec<Read>,
  progress: Rc<Progress>,
}

impl<'bytes> Source<'bytes> {
  /// A source of `kind` over `bytes`, the whole input, with `allowance` bytes to read, a working memory without a
  /// limit, and a reader that delivers as much as it is asked for.
  #[must_use]
  pub fn new(bytes: &'bytes [u8], kind: Kind, allowance: usize) -> Self {
    Self {
      bytes,
      kind,
      allowance,
      memory: usize::MAX,
      delivery: usize::MAX,
      reserved: 0,
      limit: Counter::BytesRead,
      held: Vec::new(),
      spent: 0,
      blocks: Vec::new(),
      clock: 0,
      furthest: 0,
      bound: None,
      reads: Vec::new(),
      progress: Rc::default(),
    }
  }

  /// The same source with a working memory of `limit` bytes.
  #[must_use]
  pub fn with_working_memory(mut self, limit: usize) -> Self {
    self.memory = limit;
    self
  }

  /// The same source, whose reader delivers at most `largest` bytes a read.
  #[must_use]
  pub fn delivering(mut self, largest: usize) -> Self {
    self.delivery = largest.max(1);
    self
  }

  /// The bytes that detection holds, with what it knows of the input's length and end and the pinned prefix, the
  /// counter whose limit kept the bytes that it lacks, and what the rules kept in earlier passes.
  #[must_use]
  pub fn input(&self) -> Input<'bytes> {
    let known = match self.kind {
      Kind::Memory | Kind::Seekable { length_stated: true } => Some(self.bytes.len()),
      Kind::Seekable { length_stated: false } | Kind::ForwardOnly => self.observed_length(),
    };
    let reach = (self.kind == Kind::ForwardOnly).then_some(PINNED_PREFIX_LENGTH);
    Input::sparse(self.bytes, self.held.clone(), known, reach)
      .bounded(self.bound)
      .limited_by(self.limit)
      .resuming(Rc::clone(&self.progress))
  }

  /// The input's length, where a read that gave nothing found the end just after the furthest byte delivered: a read
  /// at a position says only that the input ends there or before, unless the byte before it was delivered (`api.md`
  /// section 4.4), which for a source whose bytes do not change is the furthest one.
  fn observed_length(&self) -> Option<usize> {
    self.bound.filter(|bound| *bound == 0 || *bound == self.furthest)
  }

  /// The reads made, in their order.
  #[must_use]
  pub fn reads(&self) -> &[Read] {
    &self.reads
  }

  /// What the rules kept between passes.
  #[must_use]
  pub fn progress(&self) -> &Progress {
    &self.progress
  }

  /// The bytes delivered, which the allowance counts, those read again included.
  #[must_use]
  pub fn spent(&self) -> usize {
    self.spent
  }

  /// Reserves the buffer of `size` bytes that a read needs, once: false where the working memory cannot hold it, which
  /// refuses the read asked for with that counter named.
  fn reserve(&mut self, size: usize, asked: (usize, usize)) -> bool {
    if self.reserved >= size {
      return true;
    }
    if size > self.memory {
      self.limit = Counter::WorkingMemory;
      self.refuse(asked, asked.0);
      return false;
    }
    self.reserved = size;
    true
  }

  /// Records a read asked for that delivered nothing at `at`.
  fn refuse(&mut self, asked: (usize, usize), at: usize) {
    self.reads.push(Read {
      asked,
      delivered: (at, at),
    });
  }

  /// One read at `from` of at most `length` bytes, as the allowance and the reader's delivery allow; the end of what
  /// came, which is `from` where the allowance refused the read or the input ended. Whether detection learned of a byte
  /// that it lacked is kept in `learned`.
  fn deliver(&mut self, asked: (usize, usize), from: usize, length: usize, learned: &mut bool) -> usize {
    let room = self.allowance.saturating_sub(self.spent);
    let end = from
      .saturating_add(length.min(self.delivery).min(room))
      .min(self.bytes.len())
      .max(from);
    self.reads.push(Read {
      asked,
      delivered: (from, end),
    });
    if end > from {
      self.spent = self.spent.saturating_add(end.saturating_sub(from));
      self.furthest = self.furthest.max(end);
      let before = self.held_bytes();
      self.held.push((from, end));
      self.held.sort_unstable();
      let mut merged: Vec<(usize, usize)> = Vec::new();
      for (start, stop) in self.held.drain(..) {
        match merged.last_mut() {
          Some(last) if start <= last.1 => last.1 = last.1.max(stop),
          _ => merged.push((start, stop)),
        }
      }
      self.held = merged;
      *learned |= self.held_bytes() > before;
    }
    end
  }

  /// The number of bytes that detection holds.
  fn held_bytes(&self) -> usize {
    self.held.iter().map(|(start, end)| end.saturating_sub(*start)).sum()
  }

  /// A read at `at` that gives nothing, the input having ended at or before it, which needs a byte of allowance: it
  /// keeps that bound; whether it could be made.
  fn observe(&mut self, asked: (usize, usize), at: usize) -> bool {
    let room = self.allowance.saturating_sub(self.spent);
    self.refuse(asked, at);
    if room == 0 {
      return false;
    }
    self.bound = Some(self.bound.map_or(at, |bound| bound.min(at)));
    true
  }

  /// Asks for the bytes from `from` to `to`; whether detection learned anything: a byte, or where the input ends.
  pub fn read(&mut self, from: usize, to: usize) -> bool {
    match self.kind {
      Kind::Memory => self.copy(from, to),
      Kind::Seekable { length_stated } => self.fill_blocks(from, to, length_stated),
      Kind::ForwardOnly => self.fill_prefix(from, to),
    }
  }

  /// Copies the bytes that detection lacks from `from` to `to`.
  fn copy(&mut self, from: usize, to: usize) -> bool {
    let end = to.min(self.bytes.len());
    let mut learned = false;
    let mut at = end_held(&self.held, from);
    while at < end {
      let gap = self
        .held
        .iter()
        .map(|(start, _)| *start)
        .find(|start| *start > at)
        .map_or(end, |start| start.min(end));
      let delivered = self.deliver((from, to), at, gap.saturating_sub(at), &mut learned);
      if delivered < gap {
        break;
      }
      at = end_held(&self.held, delivered);
    }
    learned
  }

  /// The index of the block that starts at `start`, taken where the cache does not hold it: a new one while the cache
  /// has room and the working memory holds it, or else the one used least recently, emptied.
  fn slot(&mut self, start: usize) -> Option<usize> {
    self.clock = self.clock.saturating_add(1);
    let clock = self.clock;
    if let Some(index) = self.blocks.iter().position(|block| block.start == start) {
      if let Some(block) = self.blocks.get_mut(index) {
        block.used = clock;
      }
      return Some(index);
    }
    let count = self.blocks.len();
    let fits = count
      .saturating_add(1)
      .checked_mul(BLOCK_LENGTH)
      .is_some_and(|size| size <= self.memory);
    if count < CACHED_BLOCKS && fits {
      self.blocks.push(Block {
        start,
        filled: 0,
        used: clock,
      });
      return Some(count);
    }
    let oldest = (0..count).min_by_key(|index| self.blocks.get(*index).map_or(usize::MAX, |block| block.used))?;
    let block = self.blocks.get_mut(oldest)?;
    *block = Block {
      start,
      filled: 0,
      used: clock,
    };
    Some(oldest)
  }

  /// Fills each block that `from` to `to` touches, from its start, a read's delivery at a time, until it holds the
  /// bytes asked; a position at or past where the input is known to end is not read, and a read at the input's end
  /// gives nothing, which bounds it where the source states no length.
  fn fill_blocks(&mut self, from: usize, to: usize, length_stated: bool) -> bool {
    if !self.reserve(BLOCK_LENGTH, (from, to)) {
      return false;
    }
    let mut learned = false;
    let mut block_start = from.saturating_sub(from.checked_rem(BLOCK_LENGTH).unwrap_or(0));
    while block_start < to {
      let known_end = self.bound.or(length_stated.then_some(self.bytes.len()));
      if known_end.is_some_and(|end| from.max(block_start) >= end) {
        return learned;
      }
      let Some(index) = self.slot(block_start) else {
        return learned;
      };
      let block_end = block_start.saturating_add(BLOCK_LENGTH);
      let target = to.min(block_end);
      loop {
        let filled = self
          .blocks
          .get(index)
          .map_or(target, |block| block.start.saturating_add(block.filled));
        let ended = self.bound.is_some_and(|bound| filled >= bound) || (length_stated && filled >= self.bytes.len());
        if filled >= target || ended {
          break;
        }
        if filled >= self.bytes.len() {
          return self.observe((from, to), filled) || learned;
        }
        let delivered = self.deliver((from, to), filled, block_end.saturating_sub(filled), &mut learned);
        if delivered == filled {
          return learned;
        }
        if let Some(block) = self.blocks.get_mut(index) {
          block.filled = delivered.saturating_sub(block.start);
        }
      }
      block_start = block_end;
    }
    learned
  }

  /// Fills the pinned prefix up to `to`, a read's delivery at a time, and observes the input's end where a read past
  /// it gives nothing; a range past the prefix is unavailable.
  fn fill_prefix(&mut self, from: usize, to: usize) -> bool {
    if from >= PINNED_PREFIX_LENGTH {
      self.refuse((from, to), from);
      return false;
    }
    if !self.reserve(PINNED_PREFIX_LENGTH, (from, to)) {
      return false;
    }
    let end = to.min(PINNED_PREFIX_LENGTH);
    let mut learned = false;
    loop {
      let pinned = end_held(&self.held, 0);
      if pinned >= end || self.bound.is_some_and(|bound| pinned >= bound) {
        return learned;
      }
      if pinned >= self.bytes.len() {
        return self.observe((from, to), pinned) || learned;
      }
      if self.deliver((from, to), pinned, end.saturating_sub(pinned), &mut learned) == pinned {
        return learned;
      }
    }
  }
}
