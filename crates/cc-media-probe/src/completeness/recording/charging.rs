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

//! What the recorder charges for a reason (plan section 7.5): its entry in the report's list and its detail's text,
//! charged to the retained data where the list keeps it, or the text held in the working memory while it waits for
//! the stream inventory.

use super::{Listing, RecordedReason};
use crate::Limit;
use crate::input::{Budget, PART_REASON_CHARGE, Room};
use crate::utilities::widen;

/// Whether the report's list keeps a reason whose detail is `detail`, with the text that it keeps: its entry is
/// charged to the retained data first, and the text is copied, at exactly its length, only once its charge fits, so
/// a reason that the list cannot hold is counted whole and holds no text, beside the limit that refused it: the
/// retained data, or the working memory where the allocator refused the copy (plan section 7.5).
pub(super) fn listed(budget: &mut Budget, detail: Option<&str>) -> (Listing, Option<String>) {
  let kept = budget.try_charge_retained(PART_REASON_CHARGE).and_then(|()| {
    detail
      .map(|text| budget.try_retain_copy(text))
      .transpose()
      .inspect_err(|_| budget.release_retained(PART_REASON_CHARGE))
  });
  kept.map_or_else(|limit| (omitted(budget, &limit), None), |text| (Listing::Kept, text))
}

/// A reason that the report's list cannot keep for `limit`, which is marked exhausted as the omission becomes final,
/// so that every record of the walk, the one that a report's completeness keeps and one built without it, counts the
/// reason beside the limit that refused it, as the third review of plan Phase 3, task 13, asked, which read a record
/// built directly count a reason beside no limit exhausted, which reading refuses, and a text that the allocator
/// refused counted against the retained data.
pub(super) fn omitted(budget: &mut Budget, limit: &Limit) -> Listing {
  budget.exhaust(limit);
  Listing::Omitted
}

/// A reason before the stream inventory, which waits with the text of `detail` in the working memory, copied at
/// exactly its length once its charge fits. A text that does not fit takes back the optional blocks that `room`, the
/// walk's sources, holds, as a buffer that the walk requires does (plan section 7.5, "Optional memory gives way"),
/// as the fourth review of plan Phase 3, task 13, asked, which read a cache of two blocks leave out a text that one
/// block kept. A text that the working memory cannot hold even then is left out, with the limit marked exhausted and
/// no part stopped, as a path that the retained data cannot hold is (plan section 7.5, "Paths"), and the reason waits
/// without it. Another text that waits is not taken back for it, so a text never takes the place of an earlier one.
pub(super) fn held(budget: &mut Budget, room: &mut dyn Room, detail: Option<&str>) -> (Listing, Option<String>) {
  let text = detail.and_then(|text| budget.require(Some(room), |budget| budget.try_hold_copy(text)).ok());
  (Listing::Pending, text)
}

/// The charge of a reason of the report's list: its entry and the capacity of its detail's text, which is held at
/// exactly its length (`docs/design/limits.md` section 3), as the review of plan Phase 3, task 13, asked.
pub(super) fn charge(text: Option<&String>) -> u64 {
  PART_REASON_CHARGE.saturating_add(text.map_or(0, |text| widen(text.capacity())))
}

/// Gives up the place of `detail`'s reason in the report's list, which kept it where `listing` says so: its charge,
/// the entry's and the text's, is returned with the text.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) fn unlist(budget: &mut Budget, listing: Listing, detail: &mut Option<String>) {
  if listing == Listing::Kept {
    budget.release_retained(charge(detail.take().as_ref()));
  }
}

/// Settles `recorded`, a reason that waited for the stream inventory, which the walk reached: the report's list keeps
/// it within the retained data, which is checked first, and its text moves from the working memory to the retained
/// data; one that the list cannot keep is counted, its text freed and the limit that refused it marked exhausted.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) fn settle(budget: &mut Budget, recorded: &mut RecordedReason) {
  let held = recorded.detail.as_ref().map_or(0, |text| widen(text.capacity()));
  match budget.try_charge_retained(charge(recorded.detail.as_ref())) {
    Ok(()) => {
      budget.release_memory(held);
      recorded.listing = Listing::Kept;
    }
    Err(limit) => {
      free_waiting(budget, recorded);
      recorded.listing = omitted(budget, &limit);
    }
  }
}

/// Frees the text of `recorded` where it waits for the stream inventory, with its working memory.
pub(super) fn free_waiting(budget: &mut Budget, recorded: &mut RecordedReason) {
  if recorded.listing == Listing::Pending
    && let Some(text) = recorded.detail.take()
  {
    budget.free(text);
  }
}
