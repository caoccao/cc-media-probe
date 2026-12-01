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

//! `StreamReasons`, the reasons of streams that a walk records past the stream inventory beyond the first reason of
//! each cause (plan section 7.5; `api.md` section 5.3). Each stream's reason is a cause of its own, so their number
//! follows the streams', while the recorder's own list holds each part's causes, a number that no input moves: the
//! first reason of each cause stays there, so the record keeps each part's first reason whatever the limits, and the
//! others are stored here, in segments charged to the working memory, as the walk's own lists are, each with its
//! place among the recorder's other reasons, so that the report's list keeps the order recorded. The review of plan
//! Phase 3, task 14, measured 256 streams' reasons held uncharged beside the report's list, a peak 71,160 bytes above
//! the charged memory, 5,624 beyond the measured peak's fixed overhead of 64 KiB, and the maintainer chose this store
//! then. A reason that the working memory cannot store is counted and forgotten, so its caller records a stream's
//! reason once, as the maintainer chose at the second review of that task.

use super::charging::{charge, listed, unlist};
use super::{Listing, RecordedReason};
use crate::completeness::PartReason;
use crate::input::{Budget, Room, Segments};
use crate::utilities::widen;

/// A reason of a stream beyond the first of its cause, and its place among the recorder's other reasons.
#[derive(Debug)]
pub(super) struct Placed {
  /// The number of the recorder's other reasons recorded before it.
  pub(super) place: usize,
  /// The reason, with its detail's text where the report's list keeps it, and whether it does.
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
}

impl StreamReasons {
  /// Stores `reason`, whose detail is `detail`, after `place` of the recorder's other reasons, listed within the
  /// retained data as every reason past the stream inventory is, where the working memory holds its segment once
  /// `room` gave back what it can. One that the retained data cannot list is counted among the omitted reasons at
  /// once, beside the retained data, without a segment, as the third review of plan Phase 3, task 14, asked, which
  /// read such a reason mark the working memory exhausted too. One whose segment does not fit is counted the same,
  /// with its listing given up and the working memory marked exhausted, as a declaration that the working memory
  /// cannot store is counted (plan section 7.5). Either is no longer known, so a second call for it would count it
  /// again.
  pub(super) fn record(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    place: usize,
    reason: PartReason,
    detail: Option<&str>,
  ) {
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

  /// Each reason stored, in the order recorded.
  pub(super) fn iter_mut(&mut self) -> impl Iterator<Item = &mut Placed> {
    self.placed.iter_mut()
  }

  /// The reasons stored that the report's list keeps.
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

  /// Gives up the report's list, which the limit that refused it marks: each reason that it kept is counted among
  /// the omitted ones, and its charge returned with its text.
  pub(super) fn omit(&mut self, budget: &mut Budget) {
    for placed in self.placed.iter_mut() {
      let recorded = &mut placed.recorded;
      unlist(budget, recorded.listing, &mut recorded.detail);
      if recorded.listing == Listing::Kept {
        recorded.listing = Listing::Omitted;
      }
    }
  }

  /// Counts `count` reasons of streams that the recorder's own list forgot among the omitted ones.
  pub(super) fn count_forgotten(&mut self, count: u64) {
    self.dropped = self.dropped.saturating_add(count);
  }

  /// Forgets every reason, as a list of streams that the report could not keep does: each kept one's charge is
  /// returned with its text, each is counted among the omitted reasons, and the segments are released.
  pub(super) fn forget(&mut self, budget: &mut Budget) {
    for placed in self.placed.iter_mut() {
      unlist(budget, placed.recorded.listing, &mut placed.recorded.detail);
    }
    self.count_forgotten(widen(self.placed.len()));
    self.placed.release(budget);
  }

  /// Releases the segments, with their charges, once the report's list took what it keeps: the reasons omitted stay
  /// counted.
  pub(super) fn release(&mut self, budget: &mut Budget) {
    self.dropped = self.omitted();
    self.placed.release(budget);
  }
}
