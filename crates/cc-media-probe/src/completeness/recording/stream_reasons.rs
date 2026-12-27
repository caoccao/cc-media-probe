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

//! `StreamReasons`, the reasons of streams that a walk records beyond the first reason of each cause (plan section
//! 7.5; `api.md` section 5.3). Each stream's reason is a cause of its own, so their number follows the streams', while
//! the recorder's own list holds each part's causes, a number that no input moves: the first reason of each cause
//! stays there, so the record keeps each part's first reason whatever the limits, and the others are stored here, in
//! segments charged to the working memory, as the walk's own lists are, each with its place among the recorder's other
//! reasons, so that the report's list keeps the order recorded. The review of plan Phase 3, task 14, measured 256
//! streams' reasons held uncharged beside the report's list, a peak 71,160 bytes above the charged memory, 5,624
//! beyond the measured peak's fixed overhead of 64 KiB, and the maintainer chose this store then. A reason that the
//! working memory cannot store is counted and forgotten, so its caller records a stream's reason once, as the
//! maintainer chose at the second review of that task.
//!
//! A reason recorded before the stream inventory is stored here too, and waits, as one in the recorder's own list
//! does, until the walk reaches the inventory, which lists it within the retained data in the order recorded, as the
//! maintainer's approval of plan revision 114 asked, which read the second stream's reason of a cause recorded before
//! the inventory left out of a report that listed both streams, beside no reason counted. One that the working memory
//! cannot store then is counted once the walk reaches the inventory, since only a report has a list that omits it; a
//! walk that ends before the inventory counts none, as its error keeps the fixed-size record alone.
//!
//! The inventory gives up each reason that the retained data could not list then, counted among the omitted ones, and
//! the reasons that the list keeps move toward the store's start, which releases each segment left empty, so that the
//! store holds what it would hold had each reason been recorded past the inventory, as the review of plan revision 115
//! asked, which read two reasons that the report omitted hold a segment that a buffer that the walk required then
//! needed. The texts that wait are taken back through a cursor, which passes each reason once, as that review asked
//! too, which read a walk back that passed again the reasons already passed cost more with each text.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::charging::unlist;
use super::charging::{charge, free_waiting, held, listed};
use super::{Listing, RecordedReason};
use crate::completeness::PartReason;
use crate::input::{Budget, Cursor, Room, Segments};
use crate::utilities::widen;

/// A reason of a stream beyond the first of its cause, and its place among the recorder's other reasons.
#[derive(Debug)]
pub(super) struct Placed {
  /// The number of the recorder's other reasons recorded before it.
  pub(super) place: usize,
  /// The reason, with its detail's text where a counter pays for it, and whether the report's list keeps it.
  pub(super) recorded: RecordedReason,
}

/// The reasons of streams beyond the first of each cause.
#[derive(Debug, Default)]
pub(super) struct StreamReasons {
  /// Each reason, in the order recorded, in segments charged to the working memory.
  placed: Segments<Placed>,
  /// The reasons no longer stored that the omitted ones count: each that the retained data could not list or the
  /// working memory could not store, each forgotten with a list of streams that the report could not keep, and each
  /// omitted before the segments were released.
  dropped: u64,
  /// The reasons recorded before the stream inventory that the working memory could not store, which the omitted
  /// ones count once the walk reaches the inventory.
  unstored: u64,
  /// The place just past the last reason that may hold a text that waits for the inventory: none after it holds one,
  /// so that the texts taken back one at a time, the one recorded last first, are each looked for once.
  reach: Cursor,
}

impl StreamReasons {
  /// Stores `reason`, whose detail is `detail`, after `place` of the recorder's other reasons, where the working
  /// memory holds its segment once `room` gave back what it can. Past the stream inventory it is listed within the
  /// retained data, as every reason then is: one that the retained data cannot list is counted among the omitted
  /// reasons at once, beside the retained data, without a segment, as the third review of plan Phase 3, task 14,
  /// asked, which read such a reason mark the working memory exhausted too. Before it, the reason waits (`wait`).
  /// One whose segment does not fit is counted, with its listing given up and the working memory marked exhausted, as
  /// a declaration that the working memory cannot store is counted (plan section 7.5). Either is no longer known, so
  /// a second call for it would count it again.
  pub(super) fn record(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    place: usize,
    reason: PartReason,
    detail: Option<&str>,
    reached_inventory: bool,
  ) {
    if !reached_inventory {
      self.wait(budget, room, place, reason, detail);
      return;
    }
    let (listing, detail) = listed(budget, detail);
    if listing != Listing::Kept {
      self.dropped = self.dropped.saturating_add(1);
      return;
    }
    let refund = charge(detail.as_ref());
    let recorded = RecordedReason {
      reason,
      detail,
      listing,
    };
    if self.placed.push(budget, room, Placed { place, recorded }).is_err() {
      budget.release_retained(refund);
      self.dropped = self.dropped.saturating_add(1);
    }
  }

  /// Stores `reason`, recorded before the stream inventory, which waits uncharged to the retained data, with the text
  /// of `detail` in the working memory once its segment is stored, as `held` says, so that a text never takes the
  /// place of the reason; one whose segment does not fit waits for the inventory to be counted.
  fn wait(&mut self, budget: &mut Budget, room: &mut dyn Room, place: usize, reason: PartReason, detail: Option<&str>) {
    let recorded = RecordedReason {
      reason,
      detail: None,
      listing: Listing::Pending,
    };
    if self.placed.push(budget, room, Placed { place, recorded }).is_err() {
      self.unstored = self.unstored.saturating_add(1);
      return;
    }
    let (_, text) = held(budget, room, detail);
    if text.is_some() {
      self.reach = self.placed.end_cursor();
    }
    if let Some(last) = self.placed.last_mut() {
      last.recorded.detail = text;
    }
  }

  /// Each reason stored, in the order recorded.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = &mut Placed> {
    self.placed.iter_mut()
  }

  /// Counts the reasons that the working memory could not store before the stream inventory, which the walk reached,
  /// and those that the retained data could not list then among the omitted ones, gives up the latter, and releases
  /// each segment that the reasons kept leave empty; the texts that waited have all moved by then, so none is looked
  /// for.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(super) fn reach_inventory(&mut self, budget: &mut Budget) {
    let unstored = std::mem::take(&mut self.unstored);
    self.dropped = self.omitted().saturating_add(unstored);
    self
      .placed
      .retain(budget, |placed| placed.recorded.listing == Listing::Kept);
    self.reach = Cursor::default();
  }

  /// Takes back the text of the reason recorded last that waits for the stream inventory with one, among those
  /// recorded after `later_than` of the recorder's other reasons, or after none where it is `None`: a text that a
  /// buffer that the walk requires takes back (plan section 7.5, "Optional memory gives way").
  pub(super) fn take_text(&mut self, later_than: Option<usize>) -> Option<String> {
    while let Some((cursor, placed)) = self.placed.before_mut(self.reach) {
      if later_than.is_some_and(|index| placed.place <= index) {
        break;
      }
      self.reach = cursor;
      let waits = placed.recorded.listing == Listing::Pending;
      let taken = waits.then(|| placed.recorded.detail.take()).flatten();
      if taken.is_some() {
        return taken;
      }
    }
    None
  }

  /// The reasons stored that the report's list keeps.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(super) fn kept(&self) -> usize {
    self
      .placed
      .iter()
      .filter(|placed| placed.recorded.listing == Listing::Kept)
      .count()
  }

  /// The reasons that the omitted ones count: each stored that the report's list does not keep, and each dropped.
  pub(super) fn omitted(&self) -> u64 {
    let omitted = self
      .placed
      .iter()
      .filter(|placed| placed.recorded.listing == Listing::Omitted)
      .count();
    widen(omitted).saturating_add(self.dropped)
  }

  /// Gives up the report's list, which the limit that refused it marks: each reason stored, each of which the list
  /// kept, since the inventory gave up the others, is counted among the omitted ones, and its charge returned with its
  /// text.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(super) fn omit(&mut self, budget: &mut Budget) {
    for placed in self.placed.iter_mut() {
      let recorded = &mut placed.recorded;
      unlist(budget, recorded.listing, &mut recorded.detail);
      recorded.listing = Listing::Omitted;
    }
  }

  /// Counts `count` reasons of streams that the recorder's own list forgot among the omitted ones.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(super) fn count_forgotten(&mut self, count: u64) {
    self.dropped = self.dropped.saturating_add(count);
  }

  /// Forgets every reason, as a list of streams that the report could not keep does: each kept one's charge is
  /// returned with its text, each is counted among the omitted reasons, and the segments are released.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(super) fn forget(&mut self, budget: &mut Budget) {
    for placed in self.placed.iter_mut() {
      unlist(budget, placed.recorded.listing, &mut placed.recorded.detail);
    }
    self.count_forgotten(widen(self.placed.len()));
    self.placed.release(budget);
    self.reach = Cursor::default();
  }

  /// Releases the segments, with their charges, once the report's list took what it keeps, or the walk ended before
  /// the stream inventory, whose texts that wait are freed: the reasons omitted stay counted.
  pub(super) fn release(&mut self, budget: &mut Budget) {
    for placed in self.placed.iter_mut() {
      free_waiting(budget, &mut placed.recorded);
    }
    self.dropped = self.omitted();
    self.placed.release(budget);
    self.reach = Cursor::default();
  }
}
