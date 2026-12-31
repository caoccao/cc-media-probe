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

//! What the recorder's tests share: the parts, the requests, the record of a walk past its stream inventory, a stream
//! in a header state, a format's baseline, and the round trip through the strict reader, of a whole report too.

use crate::completeness::recording::{Baseline, Listing, Shortfalls};
use crate::completeness::{
  Completeness, HeaderStatus, LimitRecord, Part, Reason, ReasonKind, SectionStatus, Statuses, TimingStatus,
};
use crate::input::Budget;
use crate::model::{CodecInformation, InventoryClass, MediaReport, ReportContents, Stream, StreamKind, Usage};
use crate::prober::Requests;
use crate::source::{SourceEntry, SourceIdentifier};
use crate::{Format, Limits};

/// Every part, in the order of the parts.
pub(super) const EVERY_PART: [Part; 8] = [
  Part::Detection,
  Part::Discovery,
  Part::Headers,
  Part::Tags,
  Part::Chapters,
  Part::Attachments,
  Part::Timing,
  Part::Companions,
];

/// The parts that the toy format's walk finds.
pub(super) const WALKED: [Part; 3] = [Part::Discovery, Part::Tags, Part::Companions];

/// Every section requested.
pub(super) const ALL: Requests = Requests {
  tags: true,
  chapters: true,
  attachments: true,
};

/// A reason of `kind`.
pub(super) fn of(kind: ReasonKind) -> Reason {
  Reason::of_kind(kind)
}

/// Each reason recorded, with its part, its source and whether the report's list keeps it.
pub(super) fn recorded(shortfalls: &Shortfalls) -> Vec<(Part, ReasonKind, Option<SourceIdentifier>, Listing)> {
  let reasons = shortfalls.reasons().iter();
  reasons
    .map(|recorded| {
      let reason = &recorded.reason;
      let kind = reason.reason().kind().clone();
      (
        reason.part().clone(),
        kind,
        reason.source_identifier(),
        recorded.listing,
      )
    })
    .collect()
}

/// The record of a walk that finds `parts` past its stream inventory, under `limits`.
pub(super) fn past_inventory_of(parts: &'static [Part], limits: &Limits) -> (Shortfalls, Budget) {
  let (mut shortfalls, mut budget) = (Shortfalls::new(parts, ALL), Budget::new(limits));
  shortfalls.reach_inventory(&mut budget);
  (shortfalls, budget)
}

/// The record of a walk of the toy format's parts past its stream inventory, under `limits`.
pub(super) fn past_inventory(limits: &Limits) -> (Shortfalls, Budget) {
  past_inventory_of(&WALKED, limits)
}

/// The stream at `index`, of an unknown kind, whose header is in `status`.
pub(super) fn stream(index: usize, status: HeaderStatus) -> Stream {
  Stream::declared(
    index,
    None,
    StreamKind::Unknown,
    CodecInformation::opus_sample(),
    status,
    None,
  )
}

/// The baseline of a format that holds tags and attachments, whose timing is established and whose input expects no
/// companion.
pub(super) fn baseline() -> Baseline {
  Baseline {
    tags: SectionStatus::Complete,
    chapters: SectionStatus::NotApplicable,
    attachments: SectionStatus::Complete,
    timing: TimingStatus::Established,
    companions_expected: false,
  }
}

/// The completeness that `shortfalls` builds of `statuses`, read back through the strict reader with `serde`.
pub(super) fn built(
  shortfalls: &mut Shortfalls,
  budget: &mut Budget,
  statuses: Statuses,
  omitted_diagnostics: u64,
) -> Completeness {
  let completeness = shortfalls.completeness(budget, statuses, omitted_diagnostics);
  #[cfg(feature = "serde")]
  {
    let text = serde_json::to_string(&completeness).unwrap();
    let read: Completeness = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
    assert_eq!(read, completeness);
  }
  completeness
}

/// `record`, read back through the strict reader with `serde`.
pub(super) fn record_reads_back(record: &LimitRecord) {
  #[cfg(feature = "serde")]
  {
    let text = serde_json::to_string(record).unwrap();
    let read: LimitRecord = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
    assert_eq!(&read, record);
  }
  #[cfg(not(feature = "serde"))]
  let _ = record;
}

/// A report of `streams` beside `completeness`, of a format whose reports need no details of their own, read back
/// through the strict reader with `serde`.
pub(super) fn full_report(streams: Vec<Stream>, completeness: Completeness) -> MediaReport {
  let report = MediaReport::new(ReportContents {
    format: Format::Ogg,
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
