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

//! The bytes that a rule reads, from where its format starts: the input's first byte, or the byte after a leading
//! ID3v2 tag for an entry that allows one (`docs/design/detection.md` section 5.4). Each read that detection cannot
//! serve is kept as a miss, the range that the rule lacked, so that detection can ask the source for it (section 5.1)
//! and say why the rule waits. The misses are kept in a fixed number of slots, so a judgment needs no buffer: one
//! past them still counts toward the reason, and the next pass asks for its bytes once the earlier ones are held.

use std::cell::Cell;

use super::constants::common::MISS_SLOTS;
use super::evaluation::Evaluation;
use super::held::{Cut, Held};
use super::progress::Progress;

/// A range that a rule read and detection lacked: from its first byte that detection lacks to the end that the rule
/// asked for, unknown where the rule read on until it could decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Miss {
  /// The first byte lacked, from the input's start.
  pub(crate) from: usize,
  /// The end of the range asked for, from the input's start.
  pub(crate) to: Option<usize>,
}

/// The misses of one judgment: the first `MISS_SLOTS` of them, their count, and the reason of those past the slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Misses {
  kept: [Option<(Miss, Cut)>; MISS_SLOTS],
  count: usize,
  beyond: Option<Cut>,
}

impl Misses {
  /// The misses of a judgment that read only `miss`, which lacks its first byte for `reason`.
  pub(crate) fn of(miss: Miss, reason: Cut) -> Misses {
    let mut misses = Misses::default();
    misses.push(miss, reason);
    misses
  }

  /// Keeps `miss`, which lacks its first byte for `reason`.
  fn push(&mut self, miss: Miss, reason: Cut) {
    match self.kept.get_mut(self.count) {
      Some(slot) => *slot = Some((miss, reason)),
      None => self.beyond = Some(Cut::join(self.beyond, reason)),
    }
    self.count = self.count.saturating_add(1);
  }

  /// Keeps the misses of `other` after these, with the reason of those past its slots.
  pub(crate) fn extend(&mut self, other: &Misses) {
    for (miss, reason) in other.kept.iter().flatten() {
      self.push(*miss, *reason);
    }
    if let Some(reason) = other.beyond {
      self.beyond = Some(Cut::join(self.beyond, reason));
      let past = other.count.saturating_sub(other.kept.len());
      self.count = self.count.saturating_add(past);
    }
  }

  /// The misses kept in the slots.
  pub(crate) fn iter(&self) -> impl Iterator<Item = Miss> + '_ {
    self.kept.iter().flatten().map(|(miss, _)| *miss)
  }

  /// Whether no read lacked a byte.
  pub(crate) fn is_empty(&self) -> bool {
    self.count == 0
  }

  /// The strongest reason of the misses from the one numbered `mark` on, none where no read after it lacked a byte;
  /// those past the slots count whatever the mark, which only a rule of more reads than slots can tell.
  fn reason_since(&self, mark: usize) -> Option<Cut> {
    let kept = self.kept.iter().skip(mark).flatten().map(|(_, reason)| *reason);
    let beyond = self.beyond.filter(|_| self.count > mark);
    kept
      .chain(beyond)
      .fold(None, |found, reason| Some(Cut::join(found, reason)))
  }
}

/// The bytes held, seen from where a rule's format starts, with the end of the furthest bytes that the rule read, and
/// the reason that a run waits for, where one did.
pub(crate) struct View<'held> {
  held: &'held Held,
  start: usize,
  misses: Cell<Misses>,
  furthest: Cell<usize>,
  waiting: Cell<Option<Cut>>,
}

impl<'held> View<'held> {
  /// The view of `held` from `start`.
  pub(crate) fn new(held: &'held Held, start: usize) -> Self {
    Self {
      held,
      start,
      misses: Cell::new(Misses::default()),
      furthest: Cell::new(start),
      waiting: Cell::new(None),
    }
  }

  /// Why detection lacks the first byte after the bytes held from the view's start.
  pub(crate) fn cut(&self) -> Cut {
    self.cut_at(self.end())
  }

  /// Why detection lacks the byte at `at`.
  pub(crate) fn cut_at(&self, at: usize) -> Cut {
    self.held.reason(self.absolute(at))
  }

  /// The input's length from the view's start, where detection knows it.
  pub(crate) fn length(&self) -> Option<usize> {
    self.held.length().map(|length| length.saturating_sub(self.start))
  }

  /// `length` bytes from `at`, counted from the view's start, or the evaluation that waits for them.
  pub(crate) fn bytes(&self, at: usize, length: usize) -> Result<&'held [u8], Evaluation> {
    let from = self.start.checked_add(at).ok_or(Evaluation::NoMatch)?;
    let to = from.checked_add(length).ok_or(Evaluation::NoMatch)?;
    let bytes = self.held.range(from, to).ok_or_else(|| {
      self.miss(self.held.end_held(from), Some(to));
      Evaluation::pending(to)
    })?;
    self.read_to(to);
    Ok(bytes)
  }

  /// The byte at `at`, or the evaluation that waits for it.
  pub(crate) fn byte(&self, at: usize) -> Result<u8, Evaluation> {
    self
      .bytes(at, 1)
      .map(|bytes| bytes.first().copied().unwrap_or_default())
  }

  /// Whether the bytes at `at` are `magic`: no match where a byte held differs, and a wait where the bytes held agree
  /// and are too few.
  pub(crate) fn expect(&self, at: usize, magic: &[u8]) -> Result<(), Evaluation> {
    let from = self.start.checked_add(at).ok_or(Evaluation::NoMatch)?;
    let available = self.available(at, magic.len());
    if !magic.starts_with(available) {
      return Err(Evaluation::NoMatch);
    }
    if available.len() < magic.len() {
      return Err(Evaluation::pending(from.saturating_add(magic.len())));
    }
    Ok(())
  }

  /// Whether the bytes at each offset are the magic beside it, all judged together: no match where a byte held
  /// differs from any of them, and otherwise a wait for the end of the last one where the bytes held end before it,
  /// so that a signature of several fixed parts waits for all of it at once.
  pub(crate) fn expect_all(&self, parts: &[(usize, &[u8])]) -> Result<(), Evaluation> {
    let mut needed = None;
    for (at, magic) in parts {
      match self.expect(*at, magic) {
        Ok(()) => {}
        Err(Evaluation::Pending(length)) => needed = needed.max(Some(length)),
        Err(evaluation) => return Err(evaluation),
      }
    }
    needed.map_or(Ok(()), |length| Err(Evaluation::Pending(length)))
  }

  /// The bytes held from `at`, at most `length` of them; a shorter run is a miss of the rest.
  pub(crate) fn available(&self, at: usize, length: usize) -> &'held [u8] {
    let rest = self.held(at);
    let from = self.absolute(at);
    if let Some(bytes) = rest.get(..length) {
      self.read_to(from.saturating_add(length));
      return bytes;
    }
    self.read_to(from.saturating_add(rest.len()));
    self.miss(from.saturating_add(rest.len()), Some(from.saturating_add(length)));
    rest
  }

  /// The bytes held from `at` to the first byte lacked, which the rule reads on from until it decides: a miss of the
  /// bytes after them, to the length that the rule waits for.
  pub(crate) fn rest(&self, at: usize) -> &'held [u8] {
    let rest = self.held(at);
    let end = self.absolute(at).saturating_add(rest.len());
    self.read_to(end);
    self.miss(end, None);
    rest
  }

  /// The bytes held from `at`, at most `length` of them, without a miss of the rest: a look at bytes that decide
  /// nothing by their absence.
  pub(crate) fn peek(&self, at: usize, length: usize) -> &'held [u8] {
    let rest = self.held(at);
    rest.get(..length).unwrap_or(rest)
  }

  /// Whether the input is known to hold the first `at` bytes from the view's start: by its length, where detection
  /// knows it, and otherwise by the byte before them, which a read asks for where detection lacks it, since a read
  /// that gives nothing bounds the input's end and leaves it exact only with that byte (`api.md` section 4.4).
  pub(crate) fn input_holds(&self, at: usize) -> bool {
    match self.length() {
      Some(length) => at <= length,
      None => at.checked_sub(1).is_none_or(|last| !self.available(last, 1).is_empty()),
    }
  }

  /// The number of bytes held from the view's start, up to the first byte lacked.
  pub(crate) fn end(&self) -> usize {
    self.held(0).len()
  }

  /// Where the bytes held from `at` end: the first byte lacked from there, from the view's start.
  pub(crate) fn reached(&self, at: usize) -> usize {
    at.saturating_add(self.held(at).len())
  }

  /// The bytes held from `at` to the first byte lacked.
  fn held(&self, at: usize) -> &'held [u8] {
    self.start.checked_add(at).map_or(&[], |from| self.held.run(from))
  }

  /// The length of the input, from its start, that holds `at` bytes past the view's start.
  pub(crate) fn absolute(&self, at: usize) -> usize {
    self.start.saturating_add(at)
  }

  /// Keeps that the rule read the bytes before `end`, from the input's start.
  fn read_to(&self, end: usize) {
    self.furthest.set(self.furthest.get().max(end));
  }

  /// The end of the furthest bytes that the rule read, from the input's start, or the view's start where it read
  /// none.
  pub(crate) fn furthest(&self) -> usize {
    self.furthest.get()
  }

  /// Keeps a miss from `from` to `to`.
  fn miss(&self, from: usize, to: Option<usize>) {
    let mut misses = self.misses.get();
    misses.push(Miss { from, to }, self.held.reason(from));
    self.misses.set(misses);
  }

  /// The ranges that the rule read and detection lacked.
  pub(crate) fn misses(&self) -> Misses {
    self.misses.get()
  }

  /// Why the rule waits: the reason of the bytes that a run's decision lacks, where a run waits (`wait_for`); else a
  /// limit where it kept any byte that the rule lacked, else the input's end where the rule read past it, else the
  /// pinned prefix; the byte after those held where the rule kept no miss.
  pub(crate) fn reason(&self) -> Cut {
    self
      .waiting
      .get()
      .unwrap_or_else(|| self.reason_since(0).unwrap_or_else(|| self.cut()))
  }

  /// Keeps that a run waits for `reason`, the reason of the bytes that its decision lacks, with that of any run of
  /// the rule before it: a run reads units of either of two syntaxes, or headers of several forms, whose misses need
  /// not keep it waiting, as the second part of plan Phase 3, task 18, found, which read DTS under a working memory of
  /// 160 bytes and an allowance of 18 name the working memory, which refused the bytes of an extension substream's
  /// header where a whole core frame stood, and not the allowance, which refused the third frame's header.
  pub(crate) fn wait_for(&self, reason: Cut) {
    self.waiting.set(Some(Cut::join(self.waiting.get(), reason)));
  }

  /// The number of misses kept so far, from which `reason_since` reads those kept after.
  pub(crate) fn marked(&self) -> usize {
    self.misses.get().count
  }

  /// Why detection lacks the bytes that the misses kept after `mark` lacked, as `reason` combines them; none where
  /// no read after it lacked a byte.
  pub(crate) fn reason_since(&self, mark: usize) -> Option<Cut> {
    self.misses.get().reason_since(mark)
  }

  /// What the rules keep between the passes of detection.
  pub(crate) fn progress(&self) -> &Progress {
    self.held.progress()
  }
}

/// `first` plus `second`, or no match where the sum overflows: a size that no input holds.
pub(crate) fn sum(first: usize, second: usize) -> Result<usize, Evaluation> {
  first.checked_add(second).ok_or(Evaluation::NoMatch)
}

/// A number of a field, as an index, or no match where it does not fit.
pub(crate) fn index(value: u32) -> Result<usize, Evaluation> {
  usize::try_from(value).map_err(|_| Evaluation::NoMatch)
}
