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

//! The bytes that detection holds, why it lacks each other byte, and the hints beside them. Detection may hold
//! ranges apart, as a seekable source gives them where a rule names its bytes (section 5.1 of the proposal), so each
//! byte that it lacks has its own reason: past the input's end, where detection knows the end or that the input ends
//! before the byte; past the pinned prefix of a forward-only source; or kept by a limit, which names its counter. The
//! input also carries what the rules keep between the passes of detection (`Progress`).
//!
//! A read that gives nothing at a position says only that the input ends there or before (`api.md` section 4.4), so
//! detection keeps that bound apart from the input's length, which it knows only where the byte before was read, as
//! the fourth review of the proposal asked: a byte at or past the bound is past the input's end, whatever the length.

use std::rc::Rc;

use crate::outcome::Format;
use crate::progress::Progress;

/// A counter of the budget whose limit kept detection from a byte (`limits.md` section 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
  /// The read allowance, which refused a read.
  BytesRead,
  /// The working memory, which refused a buffer that a read needs, such as the pinned prefix of a forward-only
  /// source or the cache's first block (`limits.md` section 4).
  WorkingMemory,
}

/// Why detection lacks a byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
  /// The byte is past the input's end, which detection observed or the source stated, or which a read that gave
  /// nothing at or before the byte showed to come no later.
  InputEnd,
  /// The limit of a counter kept detection from reading it. Whether the byte exists is not known: on a stream of
  /// unknown length, using up the allowance does not establish that the input goes on.
  Limit(Counter),
  /// The byte is past the pinned prefix of a forward-only source, which shows neither that it exists nor that the
  /// input ends before it; no longer input or larger limit can show it to detection.
  PinnedPrefix,
}

impl Cut {
  /// The reason among `reasons` that a larger limit or a longer input could overcome first: a limit, then the input's
  /// end, then the pinned prefix.
  #[must_use]
  pub fn strongest(reasons: &[Cut]) -> Option<Cut> {
    let limit = reasons.iter().find(|reason| matches!(reason, Cut::Limit(_)));
    limit
      .or_else(|| reasons.iter().find(|reason| **reason == Cut::InputEnd))
      .or_else(|| reasons.iter().find(|reason| **reason == Cut::PinnedPrefix))
      .copied()
  }
}

/// The bytes that detection holds: ranges of the input, the input's length where detection knows it, a position at
/// or before which a read showed the input to end, the end of a forward-only source's pinned prefix, the counter whose
/// limit kept the other bytes, and what the rules keep between passes.
pub struct Input<'bytes> {
  bytes: &'bytes [u8],
  held: Vec<(usize, usize)>,
  length: Option<usize>,
  bound: Option<usize>,
  reach: Option<usize>,
  limit: Counter,
  progress: Rc<Progress>,
}

impl<'bytes> Input<'bytes> {
  /// The input whose first bytes are `bytes`, which `cut` ended: an input of that length, a limit, or the pinned
  /// prefix.
  #[must_use]
  pub fn new(bytes: &'bytes [u8], cut: Cut) -> Self {
    let length = bytes.len();
    Self {
      bytes,
      held: vec![(0, length)],
      length: (cut == Cut::InputEnd).then_some(length),
      bound: None,
      reach: (cut == Cut::PinnedPrefix).then_some(length),
      limit: match cut {
        Cut::Limit(counter) => counter,
        Cut::InputEnd | Cut::PinnedPrefix => Counter::BytesRead,
      },
      progress: Rc::default(),
    }
  }

  /// The input whose bytes `bytes` gives at the offsets of `held`, sorted ranges apart from each other, with the
  /// input's `length` where detection knows it and the end of the pinned prefix where the source is forward-only.
  #[must_use]
  pub fn sparse(bytes: &'bytes [u8], held: Vec<(usize, usize)>, length: Option<usize>, reach: Option<usize>) -> Self {
    Self {
      bytes,
      held,
      length,
      bound: None,
      reach,
      limit: Counter::BytesRead,
      progress: Rc::default(),
    }
  }

  /// The same input, whose bytes lacked below its length and its pinned prefix the limit of `counter` kept.
  #[must_use]
  pub fn limited_by(mut self, counter: Counter) -> Self {
    self.limit = counter;
    self
  }

  /// The same input, which a read that gave nothing showed to end at `bound` or before, where it did.
  #[must_use]
  pub fn bounded(mut self, bound: Option<usize>) -> Self {
    self.bound = bound;
    self
  }

  /// The same input, with what the rules kept in earlier passes.
  #[must_use]
  pub fn resuming(mut self, progress: Rc<Progress>) -> Self {
    self.progress = progress;
    self
  }

  /// The bytes held from `from` up to the first byte that detection lacks.
  #[must_use]
  pub fn run(&self, from: usize) -> &'bytes [u8] {
    let end = end_held(&self.held, from);
    self.bytes.get(from..end).unwrap_or_default()
  }

  /// The bytes from `from` to `to`, where detection holds them all.
  #[must_use]
  pub fn range(&self, from: usize, to: usize) -> Option<&'bytes [u8]> {
    let run = self.run(from);
    run.get(..to.checked_sub(from)?)
  }

  /// Why detection lacks the byte at `offset`.
  #[must_use]
  pub fn reason(&self, offset: usize) -> Cut {
    if self.length.or(self.bound).is_some_and(|end| offset >= end) {
      Cut::InputEnd
    } else if self.reach.is_some_and(|reach| offset >= reach) {
      Cut::PinnedPrefix
    } else {
      Cut::Limit(self.limit)
    }
  }

  /// The input's length, where detection knows it.
  #[must_use]
  pub fn length(&self) -> Option<usize> {
    self.length
  }

  /// What the rules keep between passes.
  #[must_use]
  pub fn progress(&self) -> &Progress {
    &self.progress
  }
}

/// The end of the range of `held`, sorted ranges apart from each other, that holds `from`, or `from` itself where none
/// does.
#[must_use]
pub fn end_held(held: &[(usize, usize)], from: usize) -> usize {
  let after = held.partition_point(|(start, _)| *start <= from);
  after
    .checked_sub(1)
    .and_then(|index| held.get(index))
    .filter(|(_, end)| from < *end)
    .map_or(from, |(_, end)| *end)
}

/// The hints of a probe: the format option, which names any format, a family included, and the file name, either
/// absent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hints<'name> {
  format: Option<Format>,
  file_name: Option<&'name str>,
}

impl<'name> Hints<'name> {
  /// Hints with the format option naming `format`, and the file name `file_name`.
  #[must_use]
  pub fn new(format: Option<Format>, file_name: Option<&'name str>) -> Self {
    Self { format, file_name }
  }

  /// The format that the format option names.
  #[must_use]
  pub fn format(&self) -> Option<Format> {
    self.format
  }

  /// The file name.
  #[must_use]
  pub fn file_name(&self) -> Option<&'name str> {
    self.file_name
  }
}
