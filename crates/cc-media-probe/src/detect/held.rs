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

//! The bytes that detection holds (`docs/design/detection.md` section 5.1): the ranges that its reads delivered,
//! which may lie apart, as a seekable source gives them where a rule names its bytes, kept in a store of detection's
//! own whose every buffer is charged to the working memory before it is reserved (plan section 7.5); and why it lacks
//! each other byte: past the input's end, where detection knows the end or that the input ends before the byte; past
//! the pinned prefix of a forward-only source; or kept by a limit, which names its counter. The store also carries
//! what the rules keep between the passes of detection (`Progress`).
//!
//! A read that gives nothing at a position says only that the input ends there or before (`api.md` section 4.4), so
//! the store keeps that bound apart from the input's length, which it knows only where the source knows it: a byte at
//! or past the bound is past the input's end, whatever the length. The byte before the largest offset, once held,
//! shows the input to end there, since every input ends there or before, as the fifth review of plan Phase 3, task
//! 18's fourth part asked, which read a box at the input's last 4 bytes, whose end passed the largest offset, give
//! where reading stopped only where the source stated the input's length.
//!
//! Each buffer that the store requires first takes back the optional blocks of the source's cache, as plan section
//! 7.5 has a required buffer do ("Optional memory gives way"), and one that still does not fit leaves its bytes lacked
//! for the limit, marking nothing: the review of the task's first part read a working memory that held a second block
//! of the cache keep detection from the brands of an `ftyp` box that a smaller one identified. The store keeps where
//! reading stopped for each reason, which a probe's error gives (`api.md` section 10.1), as the toy format's detection
//! gives it, and the reads of the latest pass that a limit refused (`Refusals`), so that each byte lacked names the
//! limit that refused its own read.

use super::progress::Progress;
use super::refusals::Refusals;
use crate::Limit;
use crate::input::{Budget, Refusal, Refused, Room};
use crate::utilities::{narrow, widen};

/// Why detection lacks a byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
  /// The byte is past the input's end, which detection observed or the source stated, or which a read that gave
  /// nothing at or before the byte showed to come no later.
  InputEnd,
  /// The limit of a counter kept detection from reading it. Whether the byte exists is not known: on a stream of
  /// unknown length, using up the allowance does not establish that the input goes on.
  Limit(Refusal),
  /// The byte is past the pinned prefix of a forward-only source, which shows neither that it exists nor that the
  /// input ends before it; no longer input or larger limit can show it to detection.
  PinnedPrefix,
}

impl Cut {
  /// The stronger of `self` and `other`, the first where they are as strong: a limit, which a larger limit could
  /// overcome first, then the input's end, which a longer input could, then the pinned prefix, which nothing
  /// overcomes while detection reads.
  pub(crate) fn stronger(self, other: Cut) -> Cut {
    match (self, other) {
      (Cut::Limit(_), _) | (Cut::InputEnd, Cut::InputEnd) | (_, Cut::PinnedPrefix) => self,
      (_, Cut::Limit(_)) | (Cut::PinnedPrefix, Cut::InputEnd) => other,
    }
  }

  /// The stronger of a reason found so far, where there is one, and `other`.
  pub(crate) fn join(found: Option<Cut>, other: Cut) -> Cut {
    found.map_or(other, |found| found.stronger(other))
  }
}

/// A range of the input that detection holds: its first byte's offset and its bytes.
#[derive(Debug, Default)]
struct Segment {
  start: usize,
  bytes: Vec<u8>,
}

impl Segment {
  /// The offset just past the segment's last byte.
  fn end(&self) -> usize {
    self.start.saturating_add(self.bytes.len())
  }
}

/// The bytes that detection holds, in sorted segments that neither overlap nor touch, with the input's length where
/// detection knows it, a position at or before which a read showed the input to end, the end of a forward-only
/// source's pinned prefix, the reads of the latest pass that a limit refused, whose counters kept the other bytes,
/// and what the rules keep between passes.
#[derive(Debug)]
pub(crate) struct Held {
  segments: Vec<Segment>,
  length: Option<usize>,
  bound: Option<usize>,
  reach: Option<usize>,
  refusals: Refusals,
  progress: Progress,
}

impl Held {
  /// A store that holds nothing yet, of an input whose pinned prefix ends at `reach` where the source is forward-only.
  pub(crate) fn new(reach: Option<u64>) -> Held {
    Held {
      segments: Vec::new(),
      length: None,
      bound: None,
      reach: reach.map(narrow),
      refusals: Refusals::new(),
      progress: Progress::default(),
    }
  }

  /// The bytes held from `from` up to the first byte that detection lacks.
  pub(crate) fn run(&self, from: usize) -> &[u8] {
    let after = self.segments.partition_point(|segment| segment.start <= from);
    after
      .checked_sub(1)
      .and_then(|index| self.segments.get(index))
      .and_then(|segment| segment.bytes.get(from.saturating_sub(segment.start)..))
      .unwrap_or_default()
  }

  /// The bytes from `from` to `to`, where detection holds them all.
  pub(crate) fn range(&self, from: usize, to: usize) -> Option<&[u8]> {
    self.run(from).get(..to.checked_sub(from)?)
  }

  /// The offset of the first byte that detection lacks from `from` on.
  pub(crate) fn end_held(&self, from: usize) -> usize {
    from.saturating_add(self.run(from).len())
  }

  /// Where the read of a range whose first byte lacked is `offset` starts: at the end of the segment before it where
  /// fewer bytes lie between them than a segment's entry in the table holds, so that the read joins that segment and
  /// the store holds the gap's bytes rather than a segment more, and at `offset` otherwise. The second review of the
  /// task's first part read the store's table run out of room where the rules read a byte here and there, so that a
  /// working memory that held a stale read's bytes held no more segments. A byte that no read can give reads no gap
  /// before it, since its range reads nothing: the third review read an FLV of 20 bytes whose `DataOffset` is 20 read
  /// its bytes from 9, which a source that fails there turned into the source's failure.
  pub(crate) fn read_from(&self, offset: usize) -> usize {
    if offset >= self.readable_end() {
      return offset;
    }
    let after = self.segments.partition_point(|segment| segment.start < offset);
    let before = after.checked_sub(1).and_then(|index| self.segments.get(index));
    before
      .map(Segment::end)
      .filter(|end| *end <= offset && offset.saturating_sub(*end) < size_of::<Segment>())
      .unwrap_or(offset)
  }

  /// The first offset after `from` at which detection holds a byte again, where it does.
  pub(crate) fn next_held(&self, from: usize) -> Option<usize> {
    let after = self.segments.partition_point(|segment| segment.start <= from);
    self.segments.get(after).map(|segment| segment.start)
  }

  /// Why detection lacks the byte at `offset`.
  pub(crate) fn reason(&self, offset: usize) -> Cut {
    if self.end().is_some_and(|end| offset >= end) {
      Cut::InputEnd
    } else if self.reach.is_some_and(|reach| offset >= reach) {
      Cut::PinnedPrefix
    } else {
      Cut::Limit(self.refusals.refusal(offset))
    }
  }

  /// Where reading stopped for `cut`, where detection knows it (`api.md` section 10.1): the input's end, the least
  /// position of a read that the limit refused in the whole detection, or the end of the pinned prefix, as the toy
  /// format's detection gives it, which the review of the task's first part read absent from a probe's error of four
  /// bytes cut short.
  pub(crate) fn stop(&self, cut: Cut) -> Option<u64> {
    let stop = match cut {
      Cut::InputEnd => self.end(),
      Cut::Limit(refusal) => return self.refusals.stop(refusal),
      Cut::PinnedPrefix => self.reach,
    };
    stop.map(widen)
  }

  /// Where detection knows the input to end, or to end at the latest: at its length, where detection knows it; at or
  /// before a position at which a read gave nothing; and at the largest offset, where detection holds the byte before
  /// it, since every input ends there or before.
  fn end(&self) -> Option<usize> {
    let last = usize::MAX.saturating_sub(1);
    let ends = self.range(last, usize::MAX).is_some();
    self.length.or(self.bound).or(ends.then_some(usize::MAX))
  }

  /// The first offset that no read can give: the input's end, where detection knows it or a read bounded it, or the
  /// end of the pinned prefix, whichever comes first.
  pub(crate) fn readable_end(&self) -> usize {
    let end = self.end().unwrap_or(usize::MAX);
    self.reach.map_or(end, |reach| reach.min(end))
  }

  /// The input's length, where detection knows it.
  pub(crate) fn length(&self) -> Option<usize> {
    self.length
  }

  /// Whether detection knows that the input ends at or before `offset`.
  pub(crate) fn ended_by(&self, offset: usize) -> bool {
    self.end().is_some_and(|end| offset >= end)
  }

  /// Whether `offset` lies past a forward-only source's pinned prefix.
  pub(crate) fn beyond_reach(&self, offset: usize) -> bool {
    self.reach.is_some_and(|reach| offset >= reach)
  }

  /// What the rules keep between passes.
  pub(crate) fn progress(&self) -> &Progress {
    &self.progress
  }

  /// Keeps the input's length that the source knows, where it knows one.
  pub(crate) fn know_length(&mut self, length: Option<u64>) {
    if let Some(length) = length {
      self.length = Some(narrow(length));
    }
  }

  /// Keeps that a read that gave nothing showed the input to end at `at` or before.
  pub(crate) fn bound_at(&mut self, at: usize) {
    self.bound = Some(self.bound.map_or(at, |bound| bound.min(at)));
  }

  /// Keeps that a limit refused the read of `refused`, which left detection without the byte at `offset` and those
  /// after it.
  pub(crate) fn limited_by(&mut self, offset: usize, refused: Refused) {
    self.refusals.keep(offset, refused);
  }

  /// Forgets the reads that a limit refused in the last pass, as a new pass asks for every range that a rule still
  /// lacks.
  pub(crate) fn forget_refusals(&mut self) {
    self.refusals.clear();
  }

  /// Makes room for `count` bytes after the segment that ends at `at`, or for a new segment there, and gives the index
  /// of the segment that takes them, charging each buffer to the working memory before it is reserved, where `room`
  /// gives back optional memory for a buffer that does not fit. A new segment whose bytes do not fit leaves the table
  /// again, whose room stays for a later segment, as the second review of the task's first part asked, which read
  /// the empty segments of reads refused at one offset fill the table, so that a smaller read found no room in it.
  pub(crate) fn make_room(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    at: usize,
    count: usize,
  ) -> Result<usize, Limit> {
    let after = self.segments.partition_point(|segment| segment.start < at);
    let extended = after
      .checked_sub(1)
      .filter(|index| self.segments.get(*index).is_some_and(|segment| segment.end() == at));
    let index = if let Some(index) = extended {
      index
    } else {
      let segments = &mut self.segments;
      budget.giving_way(Some(&mut *room), |budget| budget.try_reserve_one(segments))?;
      self.segments.insert(
        after,
        Segment {
          start: at,
          bytes: Vec::new(),
        },
      );
      after
    };
    let Some(segment) = self.segments.get_mut(index) else {
      return Err(Limit::WorkingMemory);
    };
    let wanted = segment.bytes.len().saturating_add(count);
    let bytes = &mut segment.bytes;
    let grown = budget.giving_way(Some(room), |budget| budget.try_grow(bytes, wanted, usize::MAX));
    if grown.is_err() && extended.is_none() {
      budget.free(self.segments.remove(index).bytes);
    }
    grown.map(|()| index)
  }

  /// The free tail of `count` bytes of the segment at `index`, which `make_room` reserved, for a read to fill.
  pub(crate) fn tail(&mut self, index: usize, count: usize) -> &mut [u8] {
    let Some(segment) = self.segments.get_mut(index) else {
      return &mut [];
    };
    let filled = segment.bytes.len();
    segment.bytes.resize(filled.saturating_add(count), 0);
    segment.bytes.get_mut(filled..).unwrap_or_default()
  }

  /// Keeps `delivered` of the `count` bytes of the tail of the segment at `index`, and joins the segment to the next
  /// where they now touch (`join_next`); a segment that took nothing is removed.
  pub(crate) fn keep(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    index: usize,
    count: usize,
    delivered: usize,
  ) {
    let Some(segment) = self.segments.get_mut(index) else {
      return;
    };
    let filled = segment.bytes.len().saturating_sub(count);
    segment.bytes.truncate(filled.saturating_add(delivered));
    if segment.bytes.is_empty() {
      let removed = self.segments.remove(index);
      budget.free(removed.bytes);
      return;
    }
    self.join_next(budget, room, index);
  }

  /// Joins the segments that touch at `offset` (`join_next`): whether they were joined, none where no two touch there.
  /// A rule sees the bytes held from where its format starts up to the first byte that detection lacks, so it lacks
  /// those after such a boundary, which a read asks for: the second review of the task's first part read ADIF's
  /// magic in a segment that the working memory did not join to the byte after it, so that ADIF waited for bytes
  /// held, and named the read allowance, which no read had used up.
  pub(crate) fn join_at(&mut self, budget: &mut Budget, room: &mut dyn Room, offset: usize) -> Option<bool> {
    let after = self.segments.partition_point(|segment| segment.start < offset);
    let index = after.checked_sub(1)?;
    self.segments.get(index).filter(|segment| segment.end() == offset)?;
    self.join_next(budget, room, index)
  }

  /// Joins the segment at `index` to the next where they touch, moving the next one's bytes into it within the working
  /// memory, where `room` gives back optional memory for a buffer that does not fit: whether they were joined, none
  /// where they do not touch. A join that the working memory refuses leaves the segments apart.
  fn join_next(&mut self, budget: &mut Budget, room: &mut dyn Room, index: usize) -> Option<bool> {
    let end = self.segments.get(index)?.end();
    let next = index.saturating_add(1);
    let length = self
      .segments
      .get(next)
      .filter(|following| following.start == end)?
      .bytes
      .len();
    let segment = self.segments.get_mut(index)?;
    let wanted = segment.bytes.len().saturating_add(length);
    let bytes = &mut segment.bytes;
    if budget
      .giving_way(Some(room), |budget| budget.try_grow(bytes, wanted, usize::MAX))
      .is_err()
    {
      return Some(false);
    }
    let following = self.segments.remove(next);
    if let Some(segment) = self.segments.get_mut(index) {
      segment.bytes.extend_from_slice(&following.bytes);
    }
    budget.free(following.bytes);
    Some(true)
  }

  /// Returns the charge of every buffer of the store, at the end of detection.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    let mut segments = std::mem::take(&mut self.segments);
    for segment in segments.drain(..) {
      budget.free(segment.bytes);
    }
    budget.free(segments);
  }

  /// A store that holds `bytes` from the input's start, of an input of `length` bytes where detection knows it, whose
  /// pinned prefix ends at `reach` where the source is forward-only, and whose other bytes a limit kept: the three
  /// prefix classes of `docs/design/detection.md` section 5.1, as the spike holds them.
  #[cfg(test)]
  pub(crate) fn holding(bytes: &[u8], length: Option<usize>, reach: Option<usize>) -> Held {
    Held {
      segments: vec![Segment {
        start: 0,
        bytes: bytes.to_vec(),
      }],
      length,
      bound: None,
      reach,
      refusals: Refusals::new(),
      progress: Progress::default(),
    }
  }

  /// The number of bytes held, for the tests.
  #[cfg(test)]
  pub(crate) fn held_bytes(&self) -> u64 {
    self.segments.iter().map(|segment| widen(segment.bytes.len())).sum()
  }

  /// Holds `bytes` from `start` as a segment of their own, apart from those held, as a seekable source's reads can
  /// leave them, for the tests.
  #[cfg(test)]
  pub(crate) fn hold(&mut self, start: usize, bytes: &[u8]) {
    let after = self.segments.partition_point(|segment| segment.start < start);
    let segment = Segment {
      start,
      bytes: bytes.to_vec(),
    };
    self.segments.insert(after, segment);
  }
}
