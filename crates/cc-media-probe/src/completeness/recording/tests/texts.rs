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

//! How the recorder holds a reason's detail: only where a counter pays for it, as the second review of plan Phase 3,
//! task 13, asked, which read a text of 256 KiB recorded against three parts held three times beside no charge, and
//! carried into the error of a walk stopped before the stream inventory. The retained data pays for the text of a
//! reason that the report's list keeps, the working memory for one that waits for the inventory, which hands it over,
//! and a reason that the list cannot keep holds none, nor one of a walk that ended before the inventory, whose end
//! frees each text that waits, as its third review asked.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::support::record_reads_back;
use super::support::{ALL, WALKED, baseline, built, of, past_inventory};
use crate::completeness::recording::{Listing, Shortfalls};
use crate::completeness::{Part, PartReason, Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory, PART_REASON_CHARGE};
use crate::{Limit, Limits};

/// A resolver's text for declining, the detail of the tests' reasons.
const DECLINED: &str = "the resolver declined the request";

/// A reason of a truncated input whose detail is `DECLINED`.
fn detailed() -> Reason {
  of(ReasonKind::TruncatedInput).with_detail(DECLINED)
}

/// The bytes of `DECLINED`.
fn length() -> u64 {
  u64::try_from(DECLINED.len()).unwrap()
}

/// Whether no reason that `shortfalls` recorded holds a text.
fn no_text(shortfalls: &Shortfalls) -> bool {
  shortfalls
    .reasons()
    .iter()
    .all(|recorded| recorded.detail.is_none() && recorded.reason.reason().detail().is_none())
}

/// A reason after the inventory whose entry, or whose text, the retained data cannot hold is counted whole and holds
/// no text, whatever the working memory.
#[test]
fn holds_no_text_for_a_reason_that_the_list_cannot_keep() {
  for retained in [0, PART_REASON_CHARGE] {
    let limits = Limits::new().with_retained_data(retained).with_working_memory(0);
    let (mut shortfalls, mut budget) = past_inventory(&limits);
    shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &WALKED, &detailed());
    let listings: Vec<Listing> = shortfalls.reasons().iter().map(|recorded| recorded.listing).collect();
    assert_eq!(listings, [Listing::Omitted; 3]);
    assert!(no_text(&shortfalls));
    assert_eq!((budget.usage().retained_data(), budget.working_memory()), (0, 0));
  }
}

/// A text before the stream inventory waits in the working memory; the walk's reaching the inventory moves it to the
/// retained data, its allocation and its charge, and the report's list takes it over in turn.
#[test]
fn holds_the_text_of_a_reason_before_the_stream_inventory_in_the_working_memory_and_hands_it_over() {
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new());
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Tags], &detailed());
  let waiting = &shortfalls.reasons()[0];
  assert_eq!(
    (
      waiting.listing,
      waiting.detail.as_deref(),
      waiting.reason.reason().detail()
    ),
    (Listing::Pending, Some(DECLINED), None)
  );
  let address = waiting.detail.as_deref().unwrap().as_ptr();
  assert_eq!((budget.working_memory(), budget.usage().retained_data()), (length(), 0));
  shortfalls.reach_inventory(&mut budget);
  assert_eq!(shortfalls.reasons()[0].listing, Listing::Kept);
  let charged = PART_REASON_CHARGE + length();
  assert_eq!((budget.working_memory(), budget.usage().retained_data()), (0, charged));
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  let listed = completeness.reasons()[0].reason().detail().unwrap();
  assert_eq!((listed, listed.as_ptr()), (DECLINED, address));
  assert_eq!(budget.usage().peak_working_memory(), length());
}

/// A text that waits is freed with its working memory where the list cannot keep its reason at the inventory, or
/// where the walk ends before it, as it ends, and the cause that ended the walk holds none, as an error's reason is
/// fixed-size. A walk whose end comes before the inventory holds no text of the reasons recorded at its end or after
/// it, so that the storage of its error, its diagnostics among them, has the working memory that they held: the third
/// review of plan Phase 3, task 13, read a stop's text of 900 bytes for each of three parts leave a diagnostic of its
/// error out of a working memory of 3,000 bytes.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn frees_a_waiting_text_that_no_list_keeps() {
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new().with_retained_data(PART_REASON_CHARGE));
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Tags], &detailed());
  shortfalls.reach_inventory(&mut budget);
  assert_eq!(shortfalls.reasons()[0].listing, Listing::Omitted);
  assert!(no_text(&shortfalls));
  assert_eq!((budget.working_memory(), budget.usage().retained_data()), (0, 0));
  for ends in [true, false] {
    let mut stopped = Shortfalls::new(&WALKED, ALL);
    let mut budget = Budget::new(&Limits::new());
    if ends {
      stopped.stop(&mut budget, &WALKED, &detailed());
    } else {
      stopped.fall_short(&mut budget, &mut NoOptionalMemory, &WALKED, &detailed());
    }
    let held = budget.working_memory();
    stopped.stop(&mut budget, &[Part::Discovery], &Reason::exhausted(Limit::WorkUnits));
    stopped.fall_short(
      &mut budget,
      &mut NoOptionalMemory,
      &[Part::Tags],
      &of(ReasonKind::DamagedStructure).with_detail(DECLINED),
    );
    assert_eq!(
      (held, budget.working_memory()),
      (if ends { 0 } else { 3 * length() }, 0)
    );
    assert!(no_text(&stopped));
    record_reads_back(&stopped.record(&budget, 0));
  }
  let mut stopped = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new());
  stopped.stop(&mut budget, &WALKED, &detailed());
  assert_eq!(
    stopped.stopped_before_inventory(),
    Some(&of(ReasonKind::TruncatedInput))
  );
  let record = stopped.record(&budget, 0);
  let firsts: Vec<Option<&str>> = WALKED
    .iter()
    .filter_map(|part| record.first_reason(part))
    .map(|first| first.reason().detail())
    .collect();
  assert_eq!(firsts, [None; 3]);
  record_reads_back(&record);
}

/// A text that the working memory cannot hold before the inventory is left out, as a path that the retained data
/// cannot hold is: the limit is exhausted, no part stopped, and the reason is listed without its text.
#[test]
fn leaves_out_a_text_that_the_working_memory_cannot_hold_before_the_stream_inventory() {
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new().with_working_memory(0));
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Tags], &detailed());
  assert!(no_text(&shortfalls));
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
  shortfalls.reach_inventory(&mut budget);
  assert_eq!(budget.usage().retained_data(), PART_REASON_CHARGE);
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons()[0].reason().detail(), None);
  assert_eq!(completeness.record().first_stopped(&Limit::WorkingMemory), None);
}

/// A text that the allocator refuses once the retained data's charge fit leaves its reason out of the list, beside
/// the working memory, which names an allocator's refusal (plan section 7.5): the third review of plan Phase 3, task
/// 13, read it counted against the retained data.
#[test]
fn names_the_working_memory_where_the_allocator_refuses_a_text_that_the_list_would_keep() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  budget.refuse_next_retained_reservation();
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Tags], &detailed());
  assert_eq!(shortfalls.reasons()[0].listing, Listing::Omitted);
  assert!(no_text(&shortfalls));
  assert_eq!(
    (budget.exhausted(), budget.usage().retained_data()),
    (vec![Limit::WorkingMemory], 0)
  );
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  let record = completeness.record();
  let limits = (
    record.exhausted(&Limit::WorkingMemory),
    record.exhausted(&Limit::RetainedData),
  );
  assert_eq!((record.omitted_reasons(), limits), (1, (true, false)));
}

/// A list that the allocator refuses gives up each text that it would have kept, with its charge.
#[test]
fn gives_up_each_text_with_a_list_that_cannot_be_reserved() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &WALKED, &detailed());
  assert_eq!(budget.usage().retained_data(), 3 * (PART_REASON_CHARGE + length()));
  budget.refuse_lists_of::<PartReason>();
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert!(no_text(&shortfalls));
  assert_eq!(budget.usage().retained_data(), 0);
  assert_eq!(completeness.record().omitted_reasons(), 3);
}
