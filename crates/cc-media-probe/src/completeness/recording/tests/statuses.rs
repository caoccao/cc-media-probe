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

//! The statuses that the recorder gives each part: its baseline where nothing fell short, its shortfall where one
//! did, not requested where the caller skipped it, and the headers from the streams' header states.

use super::support::{ALL, EVERY_PART, baseline, built, of, past_inventory, past_inventory_of, stream};
use crate::completeness::recording::{Baseline, Shortfalls};
use crate::completeness::{
  CompanionStatus, Completeness, DetectionStatus, DiscoveryStatus, HeaderState, HeaderStatus, HeadersStatus,
  Identification, LimitRecord, Part, PartReason, Reason, ReasonKind, SectionStatus, TimingStatus,
};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::{InventoryClass, MediaReport, ReportContents, Stream, Usage};
use crate::prober::Requests;
use crate::source::SourceEntry;
use crate::{Format, Limit, Limits};

/// The parts of a walk that finds the headers.
static HEADED: [Part; 2] = [Part::Discovery, Part::Headers];

#[test]
fn gives_every_part_its_baseline_where_nothing_fell_short() {
  let (mut shortfalls, mut budget) = past_inventory(&Limits::new());
  let identified = stream(0, HeaderStatus::identified(Identification::PendingParser));
  let statuses = shortfalls.statuses(baseline(), &[identified]);
  assert_eq!(statuses.detection, DetectionStatus::Complete);
  assert_eq!(statuses.discovery, DiscoveryStatus::Complete);
  assert_eq!(statuses.headers, HeadersStatus::Complete);
  assert_eq!(
    [
      statuses.tags.clone(),
      statuses.chapters.clone(),
      statuses.attachments.clone()
    ],
    [
      SectionStatus::Complete,
      SectionStatus::NotApplicable,
      SectionStatus::Complete
    ]
  );
  assert_eq!(statuses.timing, TimingStatus::Established);
  assert_eq!(statuses.companions, CompanionStatus::NotApplicable);
  assert!(built(&mut shortfalls, &mut budget, statuses, 0).is_complete());
}

/// Every part falls short, the headers beside a stream whose header state is not final, which holds the headers'
/// shortfall: the review of plan Phase 3, task 13, read a test of a reason of the headers beside complete headers,
/// which reading refuses.
#[test]
fn records_each_shortfall_in_its_part_s_status() {
  let (mut shortfalls, mut budget) = past_inventory_of(&EVERY_PART, &Limits::new());
  let work = Reason::exhausted(Limit::WorkUnits);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &EVERY_PART, &work);
  let cut = stream(0, HeaderStatus::sample(HeaderState::NotFoundWithinBudget, Some(work)));
  let statuses = shortfalls.statuses(baseline(), std::slice::from_ref(&cut));
  assert_eq!(statuses.detection, DetectionStatus::Incomplete);
  assert_eq!(statuses.discovery, DiscoveryStatus::Incomplete);
  assert_eq!(statuses.headers, HeadersStatus::Incomplete);
  let sections = [
    statuses.tags.clone(),
    statuses.chapters.clone(),
    statuses.attachments.clone(),
  ];
  let incomplete = [
    SectionStatus::Incomplete,
    SectionStatus::Incomplete,
    SectionStatus::Incomplete,
  ];
  assert_eq!(sections, incomplete);
  assert_eq!(statuses.timing, TimingStatus::CutShort);
  assert_eq!(statuses.companions, CompanionStatus::CutShort);
  let expected = Baseline {
    companions_expected: true,
    ..baseline()
  };
  let enabled = shortfalls.statuses(expected, &[cut]);
  assert_eq!(enabled.companions, CompanionStatus::NotEnabled);
  assert_eq!(shortfalls.stopped(), [(Limit::WorkUnits, Part::Detection)]);
  assert!(!built(&mut shortfalls, &mut budget, statuses, 0).is_complete());
}

#[test]
fn leaves_a_skipped_section_not_requested_whatever_its_baseline() {
  let none = Requests {
    tags: false,
    chapters: false,
    attachments: false,
  };
  let mut shortfalls = Shortfalls::new(&EVERY_PART, none);
  let mut budget = Budget::new(&Limits::new());
  shortfalls.fall_short(
    &mut budget,
    &mut NoOptionalMemory,
    &EVERY_PART,
    &of(ReasonKind::DamagedStructure),
  );
  let statuses = shortfalls.statuses(baseline(), &[]);
  let sections = [statuses.tags, statuses.chapters, statuses.attachments];
  let skipped = [
    SectionStatus::NotRequested,
    SectionStatus::NotRequested,
    SectionStatus::NotRequested,
  ];
  assert_eq!(sections, skipped);
  assert_eq!(shortfalls.first_reason(&Part::Tags), None);
}

/// Plan Phase 3's tests: a report whose stream has a header state that is not final has the headers status
/// incomplete, and is not complete. Each state holds a reason that reading allows it, as the review of plan Phase 3,
/// task 13, asked, which read this test pass with incomplete headers without a reason and with the reason of a
/// truncated input in a header not attempted.
///
/// The recorder gives the headers status from the streams' header states. A stream's reason joins the recording with
/// the header assembler of task 16, so the report around the status is a fixture whose reasons of the headers name
/// the stream, as reading asks of a full report: the second review of that task read this test read back the
/// completeness alone, beside two streams of index 0, where a report with the recorder's reason, which names no
/// stream, is refused.
#[test]
fn leaves_the_headers_incomplete_beside_a_header_state_that_is_not_final() {
  let truncated = of(ReasonKind::TruncatedInput);
  for (state, reason) in [
    (HeaderState::NotFoundWithinBudget, Some(truncated.clone())),
    (HeaderState::PartiallyParsedForLackOfBytes, Some(truncated.clone())),
    (HeaderState::NotAttempted, None),
  ] {
    let (mut shortfalls, mut budget) = past_inventory_of(&HEADED, &Limits::new());
    shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Headers], &truncated);
    let streams = vec![
      stream(0, HeaderStatus::parsed()),
      stream(1, HeaderStatus::sample(state, reason)),
    ];
    let statuses = shortfalls.statuses(baseline(), &streams);
    assert_eq!(statuses.headers, HeadersStatus::Incomplete);
    let of_stream = PartReason::sample(Part::Headers, truncated.clone()).of_stream(1);
    let record = LimitRecord::first_reason_only(of_stream.clone());
    let report = full_report(streams, Completeness::new(statuses, vec![of_stream], record));
    assert_eq!(report.completeness().headers(), &HeadersStatus::Incomplete);
    assert!(!report.completeness().is_complete());
  }
  let unrequested = Shortfalls::new(&HEADED, ALL);
  let parsed = [stream(0, HeaderStatus::parsed())];
  assert_eq!(
    unrequested.statuses(baseline(), &parsed).headers,
    HeadersStatus::Complete
  );
}

/// A report of `streams` beside `completeness`, read back through the strict reader with `serde`.
fn full_report(streams: Vec<Stream>, completeness: Completeness) -> MediaReport {
  let report = MediaReport::new(ReportContents {
    format: Format::Matroska,
    size: None,
    streams,
    tag_sets: Vec::new(),
    external_references: Vec::new(),
    diagnostics: Vec::new(),
    completeness,
    inventory_class: InventoryClass::Declared,
    usage: Usage::sample(),
    sources: vec![SourceEntry::sample()],
    format_details: None,
  });
  #[cfg(feature = "serde")]
  {
    let text = serde_json::to_string(&report).unwrap();
    let read: MediaReport = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
    assert_eq!(read, report);
  }
  report
}
