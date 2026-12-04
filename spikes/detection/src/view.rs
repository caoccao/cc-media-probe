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

//! The bytes that a rule reads, from where its format starts: the input's first byte, or the byte after a leading
//! ID3v2 tag for an entry that allows one. Each read that detection cannot serve is kept as a miss, the range that the
//! rule lacked, so that detection can ask a source for it (section 5.1 of the proposal) and say why the rule waits.

use std::cell::RefCell;

use crate::evaluation::Evaluation;
use crate::input::{Cut, Input};
use crate::progress::Progress;

/// A range that a rule read and detection lacked: from its first byte that detection lacks to the end that the rule
/// asked for, unknown where the rule read on until it could decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Miss {
  /// The first byte lacked, from the input's start.
  pub from: usize,
  /// The end of the range asked for, from the input's start.
  pub to: Option<usize>,
}

/// The bytes held, seen from where a rule's format starts.
pub struct View<'bytes> {
  input: &'bytes Input<'bytes>,
  start: usize,
  misses: RefCell<Vec<Miss>>,
}

impl<'bytes> View<'bytes> {
  /// The view of `input` from `start`.
  pub fn new(input: &'bytes Input<'bytes>, start: usize) -> Self {
    Self {
      input,
      start,
      misses: RefCell::new(Vec::new()),
    }
  }

  /// Why detection lacks the first byte after the bytes held from the view's start.
  pub fn cut(&self) -> Cut {
    self.cut_at(self.end())
  }

  /// Why detection lacks the byte at `at`.
  pub fn cut_at(&self, at: usize) -> Cut {
    self.input.reason(self.absolute(at))
  }

  /// The input's length from the view's start, where detection knows it.
  pub fn length(&self) -> Option<usize> {
    self.input.length().map(|length| length.saturating_sub(self.start))
  }

  /// `length` bytes from `at`, counted from the view's start, or the evaluation that waits for them.
  pub fn bytes(&self, at: usize, length: usize) -> Result<&'bytes [u8], Evaluation> {
    let from = self.start.checked_add(at).ok_or(Evaluation::NoMatch)?;
    let to = from.checked_add(length).ok_or(Evaluation::NoMatch)?;
    self.input.range(from, to).ok_or_else(|| {
      self.miss(from.saturating_add(self.input.run(from).len()), Some(to));
      Evaluation::pending(to)
    })
  }

  /// The byte at `at`, or the evaluation that waits for it.
  pub fn byte(&self, at: usize) -> Result<u8, Evaluation> {
    self
      .bytes(at, 1)
      .map(|bytes| bytes.first().copied().unwrap_or_default())
  }

  /// Whether the bytes at `at` are `magic`: no match where a byte held differs, and a wait where the bytes held agree
  /// and are too few.
  pub fn expect(&self, at: usize, magic: &[u8]) -> Result<(), Evaluation> {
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
  pub fn expect_all(&self, parts: &[(usize, &[u8])]) -> Result<(), Evaluation> {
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
  pub fn available(&self, at: usize, length: usize) -> &'bytes [u8] {
    let rest = self.held(at);
    if let Some(bytes) = rest.get(..length) {
      return bytes;
    }
    let from = self.absolute(at);
    self.miss(from.saturating_add(rest.len()), Some(from.saturating_add(length)));
    rest
  }

  /// The number of bytes held from the view's start, up to the first byte lacked.
  pub fn end(&self) -> usize {
    self.held(0).len()
  }

  /// The bytes held from `at` to the first byte lacked, which a rule reads on from until it decides: a miss of the
  /// bytes after them.
  pub fn rest(&self, at: usize) -> &'bytes [u8] {
    let rest = self.held(at);
    self.miss(self.absolute(at).saturating_add(rest.len()), None);
    rest
  }

  /// The bytes held from `at`, at most `length` of them, without a miss of the rest: a look at bytes that decide
  /// nothing by their absence.
  pub fn peek(&self, at: usize, length: usize) -> &'bytes [u8] {
    let rest = self.held(at);
    rest.get(..length).unwrap_or(rest)
  }

  /// Where the bytes held from `at` end: the first byte lacked from there, from the view's start.
  pub fn reached(&self, at: usize) -> usize {
    at.saturating_add(self.held(at).len())
  }

  /// The bytes held from `at` to the first byte lacked.
  fn held(&self, at: usize) -> &'bytes [u8] {
    self.start.checked_add(at).map_or(&[], |from| self.input.run(from))
  }

  /// The length of the input, from its start, that holds `at` bytes past the view's start.
  pub fn absolute(&self, at: usize) -> usize {
    self.start.saturating_add(at)
  }

  /// Keeps a miss from `from` to `to`.
  fn miss(&self, from: usize, to: Option<usize>) {
    self.misses.borrow_mut().push(Miss { from, to });
  }

  /// The ranges that the rule read and detection lacked.
  pub fn misses(&self) -> Vec<Miss> {
    self.misses.borrow().clone()
  }

  /// Why the rule waits: a limit where it kept any byte that the rule lacked, else the input's end where the rule
  /// read past it, else the pinned prefix; the byte after those held where the rule kept no miss.
  pub fn reason(&self) -> Cut {
    self.reason_since(0).unwrap_or_else(|| self.cut())
  }

  /// The number of misses kept so far, which marks where a later read's misses start.
  pub fn marked(&self) -> usize {
    self.misses.borrow().len()
  }

  /// Why detection lacks the bytes that the misses kept after `mark` lacked, as `reason` combines them; none where
  /// no read after it lacked a byte.
  pub fn reason_since(&self, mark: usize) -> Option<Cut> {
    let reasons: Vec<Cut> = self
      .misses
      .borrow()
      .iter()
      .skip(mark)
      .map(|miss| self.input.reason(miss.from))
      .collect();
    Cut::strongest(&reasons)
  }

  /// What the rules keep between the passes of detection.
  pub fn progress(&self) -> &Progress {
    self.input.progress()
  }
}

/// `first` plus `second`, or no match where the sum overflows: a size that no input holds.
pub fn sum(first: usize, second: usize) -> Result<usize, Evaluation> {
  first.checked_add(second).ok_or(Evaluation::NoMatch)
}

/// A number of a field, as an index, or no match where it does not fit.
pub fn index(value: u32) -> Result<usize, Evaluation> {
  usize::try_from(value).map_err(|_| Evaluation::NoMatch)
}
