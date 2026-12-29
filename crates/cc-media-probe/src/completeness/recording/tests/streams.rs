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

//! The reasons of streams (plan section 7.5; `api.md` section 5.3): the first of each cause in the recorder's own
//! list, the reasons of further streams stored apart, charged to the working memory, and listed in the order recorded,
//! and every one forgotten with a list of streams that the report does not keep, as the review of plan Phase 3, task
//! 14, asked; and a reason of a stream before the stream inventory against its part alone, as its second review
//! asked.

use super::support::{ALL, EVERY_PART, baseline, built, of, past_inventory_of};
use crate::completeness::recording::Shortfalls;
use crate::completeness::{Feature, HeaderState, HeaderStatus, Part, PartReason, Reason, ReasonKind};
use crate::error::Observations;
use crate::input::{Budget, NoOptionalMemory, PART_REASON_CHARGE};
use crate::model::{Stream, Usage};
use crate::source::SourceEntry;
use crate::{Error, Format, Limit, Limits};

/// The reason that a disabled `zlib` feature gives.
pub(super) fn disabled() -> Reason {
  Reason::feature_disabled(Feature::Zlib)
}

/// Records that the headers of the stream at `stream` fell short for `reason`.
pub(super) fn short_in(shortfalls: &mut Shortfalls, budget: &mut Budget, stream: usize, reason: &Reason) {
  shortfalls.fall_short_in_stream(budget, &mut NoOptionalMemory, Part::Headers, stream, reason, None);
}

/// The reason of the headers of the stream at `stream`.
pub(super) fn headers(stream: usize, reason: &Reason) -> PartReason {
  PartReason::new(Part::Headers, reason.clone()).in_stream(Some(stream))
}

/// `count` streams whose headers a disabled `zlib` feature left unread.
pub(super) fn unavailable(count: usize) -> Vec<Stream> {
  let status = || HeaderStatus::sample(HeaderState::CompressionUnavailable, Some(disabled()));
  (0..count)
    .map(|index| super::support::stream(index, status()))
    .collect()
}

#[test]
fn stores_the_reasons_of_further_streams_apart_and_lists_every_one_in_the_order_recorded() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  short_in(&mut shortfalls, &mut budget, 0, &disabled());
  let damaged = of(ReasonKind::DamagedStructure);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Discovery], &damaged);
  assert_eq!(budget.working_memory(), 0);
  for stream in [1, 2] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  let truncated = of(ReasonKind::TruncatedInput);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Tags], &truncated);
  // the first stream's reason, discovery's and the tags' in the recorder's own list, the others in a segment
  assert_eq!(shortfalls.reasons().len(), 3);
  assert!(budget.working_memory() > 0);
  assert_eq!(budget.usage().retained_data(), 5 * PART_REASON_CHARGE);
  let statuses = shortfalls.statuses(baseline(), &unavailable(3));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(
    completeness.reasons(),
    [
      headers(0, &disabled()),
      PartReason::new(Part::Discovery, damaged),
      headers(1, &disabled()),
      headers(2, &disabled()),
      PartReason::new(Part::Tags, truncated),
    ]
  );
  let record = completeness.record();
  assert_eq!(record.first_reason(&Part::Headers), Some(&headers(0, &disabled())));
  assert_eq!(record.omitted_reasons(), 0);
  shortfalls.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn counts_the_reason_of_a_further_stream_that_the_working_memory_or_the_retained_data_cannot_hold() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new().with_working_memory(0));
  for stream in [0, 1] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  assert_eq!(budget.usage().retained_data(), PART_REASON_CHARGE);
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
  let statuses = shortfalls.statuses(baseline(), &unavailable(2));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons(), [headers(0, &disabled())]);
  assert_eq!(completeness.record().omitted_reasons(), 1);
  let retained = Limits::new().with_retained_data(PART_REASON_CHARGE);
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &retained);
  for stream in [0, 1, 2] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  // the reasons that the retained data refused are counted at once, without a segment of the working memory, as the
  // third review of plan Phase 3, task 14, asked, which read them mark the working memory exhausted too
  assert_eq!(
    (budget.working_memory(), budget.exhausted()),
    (0, vec![Limit::RetainedData])
  );
  let statuses = shortfalls.statuses(baseline(), &unavailable(3));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons(), [headers(0, &disabled())]);
  assert_eq!(completeness.record().omitted_reasons(), 2);
  shortfalls.release(&mut budget);
  assert_eq!(completeness.record().omitted_reasons(), shortfalls.omitted_reasons());
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn forgets_every_reason_of_a_stream_with_a_list_of_streams_that_the_report_does_not_keep() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  let per_stream = Reason::exhausted(Limit::DecompressedOutput);
  short_in(&mut shortfalls, &mut budget, 0, &per_stream);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Attachments], &per_stream);
  short_in(&mut shortfalls, &mut budget, 1, &per_stream);
  short_in(&mut shortfalls, &mut budget, 2, &disabled());
  short_in(&mut shortfalls, &mut budget, 3, &Reason::exhausted(Limit::WorkUnits));
  assert_eq!(
    shortfalls.stopped(),
    [
      (Limit::DecompressedOutput, Part::Headers),
      (Limit::WorkUnits, Part::Headers)
    ]
  );
  assert_eq!(budget.usage().retained_data(), 5 * PART_REASON_CHARGE);
  shortfalls.forget_streams(&mut budget);
  assert_eq!(
    (budget.usage().retained_data(), budget.working_memory()),
    (PART_REASON_CHARGE, 0)
  );
  assert_eq!(shortfalls.stopped(), [(Limit::DecompressedOutput, Part::Attachments)]);
  // the list of streams that the retained data refused, as the report records it
  let refused = Reason::exhausted(Limit::RetainedData);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Discovery], &refused);
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(
    completeness.reasons(),
    [
      PartReason::new(Part::Attachments, per_stream),
      PartReason::new(Part::Discovery, refused),
    ]
  );
  let record = completeness.record();
  assert_eq!(
    (record.first_reason(&Part::Headers), record.omitted_reasons()),
    (None, 4)
  );
  assert_eq!(
    record.first_stopped(&Limit::DecompressedOutput),
    Some(&Part::Attachments)
  );
  assert_eq!(record.first_stopped(&Limit::WorkUnits), None);
}

#[test]
fn gives_up_the_reasons_stored_apart_with_a_list_of_reasons_that_cannot_be_reserved() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  for stream in [0, 1, 2] {
    short_in(&mut shortfalls, &mut budget, stream, &disabled());
  }
  budget.refuse_lists_of::<PartReason>();
  let statuses = shortfalls.statuses(baseline(), &unavailable(3));
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons(), []);
  let record = completeness.record();
  assert_eq!((record.omitted_reasons(), budget.usage().retained_data()), (3, 0));
  assert_eq!(record.first_reason(&Part::Headers), Some(&headers(0, &disabled())));
}

/// The second review of plan Phase 3, task 14, read a reason of the stream 0 recorded before the inventory stand
/// in the record of a walk that stopped there, which reading refuses, since its observations hold no stream; the
/// record names none. Each stream's reason waits with its text, as the maintainer's approval of plan revision 114
/// asked, and the stop frees them, counting none.
#[test]
fn records_no_stream_in_the_record_of_a_walk_stopped_before_the_stream_inventory() {
  static PARTS: [Part; 2] = [Part::Discovery, Part::Headers];
  let (mut shortfalls, mut budget) = (Shortfalls::new(&PARTS, ALL), Budget::new(&Limits::new()));
  short_in(&mut shortfalls, &mut budget, 0, &disabled().with_detail("waits"));
  assert_eq!(budget.working_memory(), 5);
  short_in(&mut shortfalls, &mut budget, 1, &disabled().with_detail("waits"));
  assert_eq!(shortfalls.first_reason(&Part::Headers), Some(&headers(0, &disabled())));
  // the second stream's reason waits apart, in a segment, with its text
  assert_eq!(shortfalls.reasons().len(), 1);
  assert!(budget.working_memory() > 10);
  let work = Reason::exhausted(Limit::WorkUnits);
  shortfalls.stop(&mut budget, &PARTS, &work);
  assert_eq!(budget.working_memory(), 0);
  assert_eq!(shortfalls.omitted_reasons(), 0);
  let record = shortfalls.record(&budget, 0);
  let headers = PartReason::new(Part::Headers, disabled());
  assert_eq!(record.first_reason(&Part::Headers), Some(&headers));
  let observations = Observations::new(Vec::new(), vec![SourceEntry::sample()]);
  let error = Error::stopped_before_inventory(Format::Mp4, work, None, observations, Usage::sample(), record);
  #[cfg(feature = "serde")]
  {
    let written = error.to_record();
    let text = serde_json::to_string(&written).unwrap();
    let read: crate::error::ErrorRecord = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
    assert_eq!(read, written);
  }
  #[cfg(not(feature = "serde"))]
  let _ = error;
}

/// The third review of plan Phase 3, task 14, read a reason of a stream recorded before the inventory, kept without
/// its stream, outlive a list of streams that the report could not keep, beside headers complete, which reading
/// refuses: the reason keeps its stream until the record of a walk stopped before the inventory.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn forgets_a_reason_of_a_stream_recorded_before_the_stream_inventory_with_a_refused_list_of_streams() {
  let (mut shortfalls, mut budget) = (Shortfalls::new(&EVERY_PART, ALL), Budget::new(&Limits::new()));
  short_in(&mut shortfalls, &mut budget, 0, &disabled().with_detail("waits"));
  shortfalls.reach_inventory(&mut budget);
  assert_eq!(
    (budget.working_memory(), budget.usage().retained_data()),
    (0, PART_REASON_CHARGE + 5)
  );
  shortfalls.forget_streams(&mut budget);
  // the list of streams that the retained data refused, as the report records it
  let refused = Reason::exhausted(Limit::RetainedData);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Discovery], &refused);
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons(), [PartReason::new(Part::Discovery, refused)]);
  let record = completeness.record();
  assert_eq!(
    (record.first_reason(&Part::Headers), record.omitted_reasons()),
    (None, 1)
  );
  assert_eq!(budget.usage().retained_data(), PART_REASON_CHARGE);
}
