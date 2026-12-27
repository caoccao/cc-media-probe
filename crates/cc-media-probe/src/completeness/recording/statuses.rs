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

//! The status of every part of a report (plan section 8.3; `api.md` section 5.3), from what the walk recorded and
//! what its format states: a part that fell short records its shortfall, and every other part has the status that
//! its format gives it where nothing cut it short, a `Baseline`. The headers status says whether every stream's header
//! state is final, which the library sets as it builds the report (`api.md` section 5.3, "The headers status").

use super::Shortfalls;
use crate::completeness::{
  CompanionStatus, DetectionStatus, DiscoveryStatus, HeadersStatus, Part, SectionStatus, Statuses, TimingStatus,
};
use crate::model::Stream;

/// The statuses that a format's parts have where nothing cut them short, which the format states: each section
/// `Complete` where the format can hold it and `NotApplicable` where it cannot; the timing `Established`,
/// `NotAvailableByDesign` or `NotApplicable`; and whether the input expects a companion. Companion lookup ships in
/// plan Phase 14, so the companions of an input that expects one are `NotEnabled`, whatever else befell them.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) struct Baseline {
  /// The status of the tags where they were requested and nothing cut them short.
  pub(crate) tags: SectionStatus,
  /// The status of the chapters where they were requested and nothing cut them short.
  pub(crate) chapters: SectionStatus,
  /// The status of the attachments where they were requested and nothing cut them short.
  pub(crate) attachments: SectionStatus,
  /// The status of the timing where nothing cut it short.
  pub(crate) timing: TimingStatus,
  /// Whether the input expects a companion.
  pub(crate) companions_expected: bool,
}

impl Shortfalls {
  /// The status of each part of a report of `streams`, whose format states `baseline`: detection and discovery
  /// `Incomplete` where they fell short; the headers `Complete` exactly when every stream's header state is final; a
  /// section `NotRequested` where the caller skipped it, `Incomplete` where it fell short, and its baseline otherwise;
  /// the timing `CutShort` where it fell short; and the companions `NotEnabled` where the input expects one,
  /// `CutShort` where they fell short otherwise, and `NotApplicable` where neither holds.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn statuses(&self, baseline: Baseline, streams: &[Stream]) -> Statuses {
    let short = |part: &Part| self.first_reason(part).is_some();
    let requests = self.requests();
    let section = |part: &Part, status: SectionStatus| match (requests.asks_for(part), short(part)) {
      (false, _) => SectionStatus::NotRequested,
      (true, true) => SectionStatus::Incomplete,
      (true, false) => status,
    };
    Statuses {
      detection: if short(&Part::Detection) {
        DetectionStatus::Incomplete
      } else {
        DetectionStatus::Complete
      },
      discovery: if short(&Part::Discovery) {
        DiscoveryStatus::Incomplete
      } else {
        DiscoveryStatus::Complete
      },
      headers: if streams.iter().all(|stream| stream.header_status().is_final()) {
        HeadersStatus::Complete
      } else {
        HeadersStatus::Incomplete
      },
      tags: section(&Part::Tags, baseline.tags),
      chapters: section(&Part::Chapters, baseline.chapters),
      attachments: section(&Part::Attachments, baseline.attachments),
      timing: if short(&Part::Timing) {
        TimingStatus::CutShort
      } else {
        baseline.timing
      },
      companions: match (baseline.companions_expected, short(&Part::Companions)) {
        (true, _) => CompanionStatus::NotEnabled,
        (false, true) => CompanionStatus::CutShort,
        (false, false) => CompanionStatus::NotApplicable,
      },
    }
  }
}
