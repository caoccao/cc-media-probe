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

//! How the recorder lists the reasons: once per cause and part, whatever the detail; pending before the stream
//! inventory and charged when the walk reaches it; counted beyond the retained data; with the cause that ended the
//! walk kept apart; and each limit paired with the first part, in the order of the parts, that the walk finds and
//! that it can stop and stopped. A reason that strikes none of its parts records nothing and ends nothing.

use super::support::{
  ALL, EVERY_PART, WALKED, baseline, built, of, past_inventory, past_inventory_of, record_reads_back, recorded,
};
use crate::completeness::recording::{Listing, Shortfalls};
use crate::completeness::{Part, PartReason, Reason, ReasonKind};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::error::Observations;
use crate::input::{Budget, NoOptionalMemory, PART_REASON_CHARGE};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::model::Usage;
use crate::prober::Requests;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::source::{SourceEntry, SourceIdentifier};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::{Error, Format};
use crate::{Limit, Limits};

#[test]
fn records_a_cause_once_against_each_part_that_the_walk_finds_and_the_caller_asked_for() {
  let skipped = Requests { tags: false, ..ALL };
  let mut shortfalls = Shortfalls::new(&WALKED, skipped);
  let mut budget = Budget::new(&Limits::new());
  shortfalls.reach_inventory(&mut budget);
  let every = [Part::Timing, Part::Companions, Part::Tags, Part::Discovery];
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &every,
    &of(ReasonKind::TruncatedInput),
  );
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &every,
    &of(ReasonKind::TruncatedInput),
  );
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery],
    &of(ReasonKind::DamagedStructure),
  );
  let truncated = |part| (part, ReasonKind::TruncatedInput, None, Listing::Kept);
  assert_eq!(
    recorded(&shortfalls),
    [
      truncated(Part::Discovery),
      truncated(Part::Companions),
      (Part::Discovery, ReasonKind::DamagedStructure, None, Listing::Kept),
    ]
  );
  assert_eq!(budget.usage().retained_data(), 3 * PART_REASON_CHARGE);
  assert_eq!(shortfalls.requests(), skipped);
}

/// The review of plan Phase 3, task 13, read one cause recorded twice for two details, each charged without its
/// text, and a first reason with its detail, which reading refuses; its second review read the list copy the text
/// that the recorder held, where the list takes it over.
#[test]
fn records_a_cause_once_whatever_its_detail_and_moves_the_detail_that_the_list_keeps_into_it() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  let not_enabled = of(ReasonKind::CompanionsNotEnabled);
  for detail in ["first", "second"] {
    let reason = not_enabled.clone().with_detail(detail);
    shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Companions], &reason);
  }
  assert_eq!(shortfalls.reasons().len(), 1);
  assert_eq!(budget.usage().retained_data(), PART_REASON_CHARGE + 5);
  let held = shortfalls.reasons()[0].detail.as_deref().unwrap();
  assert_eq!(
    (held, shortfalls.reasons()[0].reason.reason().detail()),
    ("first", None)
  );
  let address = held.as_ptr();
  let expected = crate::completeness::recording::Baseline {
    companions_expected: true,
    ..baseline()
  };
  let statuses = shortfalls.statuses(expected, &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  let listed = completeness.reasons()[0].reason().detail().unwrap();
  assert_eq!((listed, listed.as_ptr()), ("first", address));
  let first = completeness.record().first_reason(&Part::Companions).unwrap();
  assert_eq!(
    (first.reason().kind(), first.reason().detail()),
    (&ReasonKind::CompanionsNotEnabled, None)
  );
  assert_eq!(budget.usage().retained_data(), PART_REASON_CHARGE + 5);
}

/// The review of plan Phase 3, task 13, read a reason recorded before the stream inventory left out of the report
/// that the walk went on to build, beside its first reason and no reason counted, which reading refuses.
#[test]
fn keeps_a_reason_before_the_stream_inventory_pending_until_the_walk_reaches_it() {
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new().with_retained_data(PART_REASON_CHARGE));
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Tags],
    &of(ReasonKind::DamagedStructure),
  );
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery],
    &of(ReasonKind::RangeUnavailable),
  );
  let pending = |part| (part, ReasonKind::DamagedStructure, None, Listing::Pending);
  assert_eq!(recorded(&shortfalls)[0], pending(Part::Tags));
  assert_eq!((budget.usage().retained_data(), shortfalls.omitted_reasons()), (0, 0));
  shortfalls.reach_inventory(&mut budget);
  let listings: Vec<Listing> = shortfalls.reasons().iter().map(|recorded| recorded.listing).collect();
  assert_eq!(listings, [Listing::Kept, Listing::Omitted]);
  assert_eq!(budget.usage().retained_data(), PART_REASON_CHARGE);
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(completeness.reasons()[0].part(), &Part::Tags);
  assert_eq!(completeness.record().omitted_reasons(), 1);
}

/// The review of plan Phase 3, task 13, read the first reason that a walk recorded named as its stop, where a later
/// event ended it.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn names_the_cause_that_ended_a_walk_before_the_stream_inventory_and_charges_nothing() {
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new());
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Tags],
    &of(ReasonKind::DamagedStructure),
  );
  assert_eq!(shortfalls.stopped_before_inventory(), None);
  let work = Reason::exhausted(Limit::WorkUnits);
  shortfalls.stop(&mut budget, &WALKED, &work);
  shortfalls.stop(&mut budget, &WALKED, &Reason::exhausted(Limit::WorkingMemory));
  assert_eq!(shortfalls.stopped_before_inventory(), Some(&work));
  assert!(
    recorded(&shortfalls)
      .iter()
      .all(|(_, _, _, listing)| *listing == Listing::Pending)
  );
  assert_eq!((budget.usage().retained_data(), shortfalls.omitted_reasons()), (0, 0));
  assert!(!shortfalls.reached_inventory());
  shortfalls.reach_inventory(&mut budget);
  assert_eq!(shortfalls.stopped_before_inventory(), None);
}

#[test]
fn counts_a_reason_that_the_retained_data_cannot_hold_and_gives_up_the_list() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new().with_retained_data(PART_REASON_CHARGE));
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery, Part::Tags],
    &of(ReasonKind::DamagedStructure),
  );
  let listings: Vec<Listing> = shortfalls.reasons().iter().map(|recorded| recorded.listing).collect();
  assert_eq!(listings, [Listing::Kept, Listing::Omitted]);
  assert_eq!(shortfalls.omitted_reasons(), 1);
  assert_eq!(budget.exhausted(), [Limit::RetainedData]);
  shortfalls.omit_reasons(&mut budget, &Limit::WorkingMemory);
  assert_eq!(shortfalls.omitted_reasons(), 2);
  assert_eq!(budget.usage().retained_data(), 0);
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory, Limit::RetainedData]);
}

/// A reason that the list cannot keep marks the limit that refused it as the omission becomes final, after the
/// inventory or at it, so that a record built without the report's completeness reads back too: the third review of
/// plan Phase 3, task 13, read one count a reason beside no limit exhausted, which reading refuses.
#[test]
fn marks_the_limit_that_refused_a_reason_as_the_omission_becomes_final() {
  let limits = Limits::new().with_retained_data(0);
  let (mut after, mut budget) = past_inventory(&limits);
  after.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery],
    &of(ReasonKind::TruncatedInput),
  );
  assert_eq!(
    (after.omitted_reasons(), budget.exhausted()),
    (1, vec![Limit::RetainedData])
  );
  record_reads_back(&after.record(&budget, 0));
  let mut before = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&limits);
  before.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Discovery],
    &of(ReasonKind::TruncatedInput),
  );
  assert_eq!(budget.exhausted(), []);
  before.reach_inventory(&mut budget);
  assert_eq!(
    (before.omitted_reasons(), budget.exhausted()),
    (1, vec![Limit::RetainedData])
  );
  record_reads_back(&before.record(&budget, 0));
}

/// The diagnostics limit only bounds the diagnostics stored, and stops no part, whatever part a reason names: the
/// third review of plan Phase 3, task 13, read it recorded against discovery, which reading refuses. Every activity
/// can charge it all the same.
#[test]
fn records_no_part_stopped_by_the_diagnostics_limit() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &EVERY_PART,
    &Reason::exhausted(Limit::Diagnostics),
  );
  assert_eq!((shortfalls.reasons(), shortfalls.stopped()), (&[][..], &[][..]));
  assert_eq!(budget.exhausted(), []);
  record_reads_back(&shortfalls.record(&budget, 0));
  assert!(
    EVERY_PART
      .iter()
      .all(|part| !Limit::Diagnostics.can_stop(part) && Limit::Diagnostics.in_scope_of(part))
  );
}

/// The per-stream header limit stops discovery where it cuts the header of a later sample description of a track, whose
/// stream's own header was read whole: the review of revision 247 of plan Phase 4, task 9, read the reason that the API
/// gives such a stream dropped here, and refused by reading. It stops the companions where it cuts a header of another
/// form in one of them, as the review of plan revision 278 asked, which read that reason refused.
#[test]
fn records_the_header_limit_of_a_second_header_against_the_part_that_holds_it() {
  for part in [Part::Discovery, Part::Companions] {
    let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
    let reason = Reason::exhausted(Limit::HeaderBytesPerStream);
    shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, std::slice::from_ref(&part), &reason);
    let first = shortfalls.first_reason(&part).map(PartReason::reason);
    assert_eq!(
      (first, shortfalls.first_reason(&Part::Headers)),
      (Some(&reason), None),
      "{part:?}"
    );
    assert_eq!(budget.exhausted(), [Limit::HeaderBytesPerStream]);
    record_reads_back(&shortfalls.record(&budget, 0));
    assert_eq!(shortfalls.stopped(), [(Limit::HeaderBytesPerStream, part)]);
  }
}

/// The stream limit stops a part by refusing a declaration, so that discovery falls short beside whatever part a walk
/// names, and is the part that the limit stopped first: the review of plan revision 270 read a report whose discovery
/// was complete beside timing that the stream limit had cut short, which reading refuses since.
#[test]
fn records_the_stream_limit_against_discovery_beside_any_part_that_it_stops() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  let streams = Reason::exhausted(Limit::Streams);
  for part in [Part::Timing, Part::Tags] {
    shortfalls.fall_short(
      &mut budget,
      &mut NoOptionalMemory,
      std::slice::from_ref(&part),
      &streams,
    );
    for struck in [Part::Discovery, part] {
      let first = shortfalls.first_reason(&struck).map(PartReason::reason);
      assert_eq!(first, Some(&streams), "{struck:?}");
    }
  }
  assert_eq!(shortfalls.stopped(), [(Limit::Streams, Part::Discovery)]);
  assert_eq!(shortfalls.reasons().len(), 3);
  // It stops no header, and so nothing beside one.
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Headers], &streams);
  assert_eq!(shortfalls.first_reason(&Part::Discovery), None);
  record_reads_back(&shortfalls.record(&budget, 0));
}

/// A cause ends a walk only where it strikes one of its parts, as it is recorded: the third review of plan Phase 3,
/// task 13, read the stream limit stop the companions before the inventory, which it cannot stop, and end the walk
/// with an error whose record paired the limit with no part, which reading refuses. Tags that were not requested
/// lack nothing, so a cause against them alone ends nothing either.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn ends_a_walk_only_with_a_cause_that_strikes_one_of_its_parts() {
  let skipped = Requests { tags: false, ..ALL };
  let mut shortfalls = Shortfalls::new(&WALKED, skipped);
  let mut budget = Budget::new(&Limits::new());
  shortfalls.stop(&mut budget, &[Part::Companions], &Reason::exhausted(Limit::Streams));
  shortfalls.stop(&mut budget, &[Part::Tags], &Reason::exhausted(Limit::WorkUnits));
  assert_eq!(shortfalls.stopped_before_inventory(), None);
  assert_eq!((shortfalls.reasons(), budget.exhausted()), (&[][..], vec![]));
  let streams = Reason::exhausted(Limit::Streams);
  // A walk counts the declaration that the limit refuses, which reading requires (the review of plan revision 283).
  shortfalls.omit_declarations(1);
  shortfalls.stop(&mut budget, &WALKED, &streams);
  assert_eq!(shortfalls.stopped_before_inventory(), Some(&streams));
  assert_eq!(shortfalls.stopped(), [(Limit::Streams, Part::Discovery)]);
  let observations = Observations::new(Vec::new(), vec![SourceEntry::sample()]);
  let record = shortfalls.record(&budget, 0);
  let error = Error::stopped_before_inventory(Format::Toy, streams, None, observations, Usage::sample(), record);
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

/// The second review of plan Phase 3, task 13, read this test record the stream limit against the companions, which
/// it cannot stop, and pass, since it read only the first part that the limit stopped; reading refuses that record.
#[test]
fn pairs_a_limit_once_with_the_first_part_asked_for_that_it_can_stop() {
  let skipped = Requests { tags: false, ..ALL };
  let mut shortfalls = Shortfalls::new(&WALKED, skipped);
  let mut budget = Budget::new(&Limits::new());
  let streams = Reason::exhausted(Limit::Streams);
  shortfalls.omit_declarations(1);
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Tags, Part::Discovery],
    &streams,
  );
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Companions], &streams);
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Tags],
    &Reason::exhausted(Limit::NestingDepth),
  );
  assert_eq!(shortfalls.stopped(), [(Limit::Streams, Part::Discovery)]);
  assert_eq!(budget.exhausted(), [Limit::Streams]);
  assert_eq!(shortfalls.first_reason(&Part::Companions), None);
  record_reads_back(&shortfalls.record(&budget, 0));
}

/// A limit that interrupted detection names detection, which comes first, whatever the order of the event's parts: the
/// second review of plan Phase 3, task 13, read an event over discovery and detection pair the work limit with
/// discovery, which reading refuses.
#[test]
fn pairs_a_limit_that_stopped_detection_with_detection_whatever_the_order_of_the_event() {
  for parts in [[Part::Discovery, Part::Detection], [Part::Detection, Part::Discovery]] {
    let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
    shortfalls.fall_short(
      &mut budget,
      &mut NoOptionalMemory,
      &parts,
      &Reason::exhausted(Limit::WorkUnits),
    );
    assert_eq!(shortfalls.stopped(), [(Limit::WorkUnits, Part::Detection)]);
    let statuses = shortfalls.statuses(baseline(), &[]);
    built(&mut shortfalls, &mut budget, statuses, 0);
  }
}

/// The review of plan Phase 3, task 13, read a limit paired with the timing of a walk that finds no timing, which
/// reading refuses.
#[test]
fn pairs_a_limit_only_with_a_part_that_the_walk_finds() {
  static DISCOVERY: [Part; 1] = [Part::Discovery];
  let (mut shortfalls, mut budget) = past_inventory_of(&DISCOVERY, &Limits::new());
  let work = Reason::exhausted(Limit::WorkUnits);
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Timing],
    &Reason::exhausted(Limit::BytesRead),
  );
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Timing, Part::Discovery],
    &work,
  );
  assert_eq!(shortfalls.stopped(), [(Limit::WorkUnits, Part::Discovery)]);
  assert_eq!(budget.exhausted(), [Limit::WorkUnits]);
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert_eq!(
    completeness.record().first_stopped(&Limit::WorkUnits),
    Some(&Part::Discovery)
  );
}

/// A source other than the primary input, so that a recorder that named the primary input whatever failed fails, and
/// only the part that the failure cut short, as the review of plan Phase 3, task 13, asked.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[test]
fn names_the_failing_source_on_the_parts_that_it_cut_short() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  let companion = SourceIdentifier::sample(2);
  shortfalls.fail_source(&mut budget, &[Part::Tags], companion);
  let failed = (Part::Tags, ReasonKind::SourceFailed, Some(companion), Listing::Kept);
  assert_eq!(recorded(&shortfalls), [failed]);
  assert_eq!(shortfalls.first_reason(&Part::Discovery), None);
  assert_eq!(budget.exhausted(), []);
  let mut before = Shortfalls::new(&WALKED, ALL);
  before.fail_source(&mut budget, &WALKED, companion);
  let source_failed = of(ReasonKind::SourceFailed);
  assert_eq!(before.stopped_before_inventory(), Some(&source_failed));
  assert_eq!(recorded(&before).len(), WALKED.len());
}

#[test]
fn gives_each_part_s_first_reason_in_the_order_of_the_parts() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &[Part::Companions],
    &of(ReasonKind::CompanionsNotEnabled),
  );
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &WALKED,
    &of(ReasonKind::TruncatedInput),
  );
  let firsts: Vec<(&Part, &ReasonKind)> = shortfalls
    .first_reasons()
    .map(|first| (first.part(), first.reason().kind()))
    .collect();
  assert_eq!(
    firsts,
    [
      (&Part::Discovery, &ReasonKind::TruncatedInput),
      (&Part::Tags, &ReasonKind::TruncatedInput),
      (&Part::Companions, &ReasonKind::CompanionsNotEnabled),
    ]
  );
  assert_eq!(shortfalls.first_reason(&Part::Timing), None);
}
