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

//! The reasons of streams recorded before the stream inventory, as the maintainer's approval of plan revision 114
//! asked, which read the second stream's reason of a cause left out of a report that listed both streams, beside no
//! reason counted, which reading refuses: each stream's reason waits, the first of each cause in the recorder's own
//! list and the others stored apart, and a walk that reaches the inventory lists each within the retained data, in the
//! order recorded, and counts each that a limit refused; one that ends before it keeps its fixed-size record alone.

use super::streams::{disabled, headers, short_in, unavailable};
use super::support::{ALL, EVERY_PART, baseline, built, full_report, of, past_inventory_of, record_reads_back};
use crate::completeness::recording::Shortfalls;
use crate::completeness::{HeaderState, HeaderStatus, Part, PartReason, Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory, PART_REASON_CHARGE, Room};
use crate::model::{CodecInformation, Stream, StreamKind};
use crate::utilities::widen;
use crate::{Limit, Limits};

/// The record of a walk that finds every part, before its stream inventory, under `limits`.
fn before_inventory(limits: &Limits) -> (Shortfalls, Budget) {
  (Shortfalls::new(&EVERY_PART, ALL), Budget::new(limits))
}

/// Records that discovery fell short for `reason`.
fn short_in_discovery(shortfalls: &mut Shortfalls, budget: &mut Budget, reason: &Reason) {
  shortfalls.fall_short(budget, &mut NoOptionalMemory, &[Part::Discovery], reason);
}

#[test]
fn lists_the_reason_of_each_stream_recorded_before_the_stream_inventory() {
  let (mut shortfalls, mut budget) = before_inventory(&Limits::new());
  for stream in [0, 1] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  shortfalls.reach_inventory(&mut budget);
  let statuses = shortfalls.statuses(baseline(), &unavailable(2));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(
    completeness.reasons(),
    [headers(0, &disabled()), headers(1, &disabled())]
  );
  assert_eq!(completeness.record().omitted_reasons(), 0);
  // the report that lists both streams reads back, which the review read refused
  full_report(unavailable(2), completeness);
  shortfalls.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
}

/// The retained data lists the reasons that waited in the order recorded, those stored apart at their places: a
/// limit that holds the first two keeps the second stream's reason, with its text, before discovery's, recorded after
/// it, and one that cannot hold that text counts it, frees the text and its segment, which no reason kept holds then,
/// and keeps discovery's.
#[test]
fn lists_the_reasons_that_waited_in_the_order_recorded_within_the_retained_data() {
  let late = disabled().with_detail("late");
  let damaged = of(ReasonKind::DamagedStructure);
  let both = [
    (
      2 * PART_REASON_CHARGE + 4,
      vec![headers(0, &disabled()), headers(1, &late)],
      true,
    ),
    (
      2 * PART_REASON_CHARGE,
      vec![
        headers(0, &disabled()),
        PartReason::new(Part::Discovery, damaged.clone()),
      ],
      false,
    ),
  ];
  for (retained, listed, stored) in both {
    let (mut shortfalls, mut budget) = before_inventory(&Limits::new().with_retained_data(retained));
    short_in(&mut shortfalls, &mut budget, 0, &disabled());
    short_in(&mut shortfalls, &mut budget, 1, &late);
    let waiting = budget.working_memory();
    short_in_discovery(&mut shortfalls, &mut budget, &damaged);
    shortfalls.reach_inventory(&mut budget);
    // the text moved to the retained data or was freed, and the segment stays where it holds the reason kept
    let segment = if stored { waiting - 4 } else { 0 };
    assert_eq!(budget.working_memory(), segment);
    assert_eq!(budget.exhausted(), [Limit::RetainedData]);
    let statuses = shortfalls.statuses(baseline(), &unavailable(2));
    let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
    assert_eq!(completeness.reasons(), listed);
    assert_eq!(completeness.record().omitted_reasons(), 1);
    full_report(unavailable(2), completeness);
  }
}

/// A stream whose header a limit cut and whose fields the retained data then refused has its own reason before that
/// limit's, beside a stream whose header was read whole, whose state names the retained data itself: both as they were
/// recorded, before the inventory and past it, in an order that the reading of the report takes (`api.md` section 5.4;
/// the review of revision 244 of plan Phase 4, task 8).
#[test]
fn lists_the_limit_that_refused_a_headers_fields_after_the_reason_that_ended_its_search() {
  let (lost, work) = (
    Reason::exhausted(Limit::RetainedData),
    Reason::exhausted(Limit::WorkUnits),
  );
  let recorded = [(0, &work), (1, &lost), (2, &work), (2, &lost), (0, &lost)];
  let short = |index: usize, reason: &Reason| {
    let status = HeaderStatus::sample(HeaderState::PartiallyParsedForLackOfBytes, Some(reason.clone()));
    Stream::declared(
      index,
      None,
      StreamKind::Unknown,
      CodecInformation::unnamed(),
      status,
      None,
    )
  };
  let streams = || vec![short(0, &work), short(1, &lost), short(2, &work)];
  for before in 0..=recorded.len() {
    let (mut shortfalls, mut budget) = before_inventory(&Limits::new());
    for (index, (stream, reason)) in recorded.into_iter().enumerate() {
      if index == before {
        shortfalls.reach_inventory(&mut budget);
      }
      short_in(&mut shortfalls, &mut budget, stream, reason);
    }
    shortfalls.reach_inventory(&mut budget);
    let statuses = shortfalls.statuses(baseline(), &streams());
    let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
    assert_eq!(
      completeness.reasons(),
      recorded.map(|(stream, reason)| headers(stream, reason))
    );
    full_report(streams(), completeness);
  }
}

/// A reason of a stream that the working memory cannot store before the stream inventory is counted once the walk
/// reaches the inventory, beside the working memory, and not at all by the record of a walk that ends before it.
#[test]
fn counts_a_reason_that_the_working_memory_cannot_store_before_the_stream_inventory_only_in_a_report() {
  for reached in [true, false] {
    let (mut shortfalls, mut budget) = before_inventory(&Limits::new().with_working_memory(0));
    for stream in [0, 1] {
      short_in(&mut shortfalls, &mut budget, stream, &disabled());
    }
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
    if reached {
      shortfalls.reach_inventory(&mut budget);
      let statuses = shortfalls.statuses(baseline(), &unavailable(2));
      let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
      assert_eq!(completeness.reasons(), [headers(0, &disabled())]);
      assert_eq!(completeness.record().omitted_reasons(), 1);
      full_report(unavailable(2), completeness);
    } else {
      let work = Reason::exhausted(Limit::WorkUnits);
      shortfalls.stop(&mut budget, &EVERY_PART, &work);
      let record = shortfalls.record(&budget, 0);
      assert_eq!(record.omitted_reasons(), 0);
      assert_eq!(
        record.first_reason(&Part::Headers),
        Some(&PartReason::new(Part::Headers, disabled()))
      );
      record_reads_back(&record);
    }
  }
}

/// The texts that wait are given back the one recorded last first, whichever list holds the reason: the fourth
/// stream's, discovery's, the second stream's and the first stream's, the third stream's having none.
#[test]
fn gives_back_the_texts_that_wait_the_one_recorded_last_first_in_either_list() {
  let (mut shortfalls, mut budget) = before_inventory(&Limits::new());
  short_in(&mut shortfalls, &mut budget, 0, &disabled().with_detail("a"));
  short_in(&mut shortfalls, &mut budget, 1, &disabled().with_detail("bb"));
  short_in_discovery(
    &mut shortfalls,
    &mut budget,
    &of(ReasonKind::DamagedStructure).with_detail("ccc"),
  );
  short_in(&mut shortfalls, &mut budget, 2, &disabled());
  short_in(&mut shortfalls, &mut budget, 3, &disabled().with_detail("dddd"));
  let mut freed = Vec::new();
  let mut held = budget.working_memory();
  while shortfalls.make_room(&mut budget) {
    freed.push(held - budget.working_memory());
    held = budget.working_memory();
  }
  assert_eq!(freed, [4, 3, 2, 1]);
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
  shortfalls.reach_inventory(&mut budget);
  let statuses = shortfalls.statuses(baseline(), &unavailable(4));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  let damaged = PartReason::new(Part::Discovery, of(ReasonKind::DamagedStructure));
  assert_eq!(
    completeness.reasons(),
    [
      headers(0, &disabled()),
      headers(1, &disabled()),
      damaged,
      headers(2, &disabled()),
      headers(3, &disabled()),
    ]
  );
  assert_eq!(completeness.record().first_stopped(&Limit::WorkingMemory), None);
  full_report(unavailable(4), completeness);
}

/// The texts of many streams' reasons, over several segments, are given back the one recorded last first, each once,
/// through a cursor that passes each reason once, as the review of plan revision 115 asked, which read a walk back
/// that passed again the reasons already passed cost more with each text.
#[test]
fn gives_back_the_texts_of_many_streams_across_their_segments() {
  let (mut shortfalls, mut budget) = before_inventory(&Limits::new());
  let streams = 3 * 64 + 2;
  let length = |stream: usize| stream % 5 + 1;
  for stream in 0..streams {
    let text = "x".repeat(length(stream));
    short_in(&mut shortfalls, &mut budget, stream, &disabled().with_detail(&text));
  }
  let mut freed = Vec::new();
  let mut held = budget.working_memory();
  while shortfalls.make_room(&mut budget) {
    freed.push(held - budget.working_memory());
    held = budget.working_memory();
  }
  let expected: Vec<u64> = (0..streams).rev().map(|stream| widen(length(stream))).collect();
  assert_eq!(freed, expected);
  shortfalls.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
}

/// The reasons that the report omits give up their segments when the walk reaches the stream inventory, so that the
/// working memory holds what it would hold had each been recorded past it, as the review of plan revision 115 asked,
/// which read two reasons that the report omitted hold 12,384 bytes of a working memory of 13,000, which a buffer of
/// 2,048 bytes that the walk required then needed; those that the list keeps move toward the start, in their order.
#[test]
fn releases_the_segments_of_the_reasons_that_the_report_omits_at_the_stream_inventory() {
  let limits = Limits::new().with_working_memory(13_000).with_retained_data(0);
  let (mut shortfalls, mut budget) = before_inventory(&limits);
  for stream in [0, 1] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  assert!(budget.working_memory() > 12_000);
  shortfalls.reach_inventory(&mut budget);
  assert_eq!((budget.working_memory(), shortfalls.omitted_reasons()), (0, 2));
  let required: Vec<u8> = budget.try_allocate(2048).unwrap();
  budget.free(required);
  // 130 streams' reasons, of which the retained data lists 70
  let (streams, listed) = (130, 70);
  let limits = Limits::new().with_retained_data(widen(listed) * PART_REASON_CHARGE);
  let (mut before, mut budget) = before_inventory(&limits);
  let (mut after, mut past) = past_inventory_of(&EVERY_PART, &limits);
  for stream in 0..streams {
    short_in(&mut before, &mut budget, stream, &disabled());
    short_in(&mut after, &mut past, stream, &disabled());
  }
  before.reach_inventory(&mut budget);
  assert_eq!(budget.working_memory(), past.working_memory());
  let statuses = before.statuses(baseline(), &unavailable(streams));
  let completeness = built(&mut before, &mut budget, statuses, 0);
  let kept: Vec<PartReason> = (0..listed).map(|stream| headers(stream, &disabled())).collect();
  assert_eq!(completeness.reasons(), kept);
  assert_eq!(completeness.record().omitted_reasons(), widen(streams - listed));
  full_report(unavailable(streams), completeness);
}

/// A walk that ended before the stream inventory stores no further stream's reason, since its error keeps no list.
#[test]
fn stores_no_further_stream_s_reason_once_the_walk_ended_before_the_stream_inventory() {
  let (mut shortfalls, mut budget) = before_inventory(&Limits::new());
  shortfalls.stop(&mut budget, &[Part::Discovery], &Reason::exhausted(Limit::WorkUnits));
  for stream in [0, 1] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled().with_detail("late"));
  }
  assert_eq!((shortfalls.reasons().len(), budget.working_memory()), (2, 0));
  let record = shortfalls.record(&budget, 0);
  assert_eq!(record.omitted_reasons(), 0);
  record_reads_back(&record);
}

/// A reason that waited and that the retained data refused at the inventory stays counted once where the report's
/// list of reasons cannot be reserved either, beside the reason that the list gives up.
#[test]
fn counts_once_a_reason_that_waited_when_the_list_of_reasons_is_given_up() {
  let (mut shortfalls, mut budget) = before_inventory(&Limits::new().with_retained_data(PART_REASON_CHARGE));
  for stream in [0, 1] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  shortfalls.reach_inventory(&mut budget);
  assert_eq!(shortfalls.omitted_reasons(), 1);
  budget.refuse_lists_of::<PartReason>();
  let statuses = shortfalls.statuses(baseline(), &unavailable(2));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons(), []);
  assert_eq!(completeness.record().omitted_reasons(), 2);
  full_report(unavailable(2), completeness);
}
