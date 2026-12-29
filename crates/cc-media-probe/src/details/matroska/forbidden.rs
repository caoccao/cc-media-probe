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

//! The values that the specification forbids and that the details keep as the file stores them (plan Phase 5, task 1;
//! the maintainer's choice at the review of plan revision 312). No field of the common model takes one, and a report
//! that is read has one only where it says so: by the warning of each such value, and by the damage of what it belongs
//! to. The review of plan revision 313 read four of them beside one warning, and an error whose observations had a
//! scale of 0 without the reason of the timing.

use std::collections::HashSet;

use super::discovery::tells_of_damage;
use super::{LinkedSegment, MatroskaDetails, MatroskaTrackDetails};
use crate::MediaReport;
use crate::completeness::{DAMAGED_STRUCTURE, LimitRecord, Part, PartReason, StatedReason, TimingStatus};
use crate::constants::INVALID_VALUE_CODE;
use crate::diagnostics::Diagnostic;
use crate::model::FloatingPointWidth;
use crate::utilities::widen;

/// How many elements with a value that they cannot have `diagnostics` and `record` tell of: each has a warning at an
/// offset of its own, or one that was omitted.
pub(super) fn faults_told(diagnostics: &[Diagnostic], record: &LimitRecord) -> u64 {
  let warnings = diagnostics.iter().filter(|entry| entry.warns_of(INVALID_VALUE_CODE));
  let offsets: HashSet<Option<u64>> = warnings.map(Diagnostic::offset).collect();
  record.omitted_diagnostics().saturating_add(widen(offsets.len()))
}

impl MatroskaDetails {
  /// Whether each value that these details hold and that the specification forbids has its warning among
  /// `diagnostics`, or among those that `record` counts as omitted.
  pub(in crate::details) fn have_their_faults_named(&self, diagnostics: &[Diagnostic], record: &LimitRecord) -> bool {
    self.forbidden_values() <= faults_told(diagnostics, record)
  }

  /// How many values that the specification forbids the details hold, each of an element of its own.
  pub(super) fn forbidden_values(&self) -> u64 {
    let versions = [self.document_type_version(), self.document_type_read_version()];
    let versions = versions.into_iter().flatten().filter(|version| *version.value() == 0);
    let links = [self.previous_segment(), self.next_segment()].into_iter().flatten();
    let identifiers = links
      .filter_map(LinkedSegment::unique_identifier)
      .chain(self.segment_unique_identifier())
      .filter(|identifier| identifier.is_zero());
    let of_the_tracks = self.tracks().iter().map(MatroskaTrackDetails::forbidden_identities);
    [versions.count(), identifiers.count(), self.forbidden_times()]
      .into_iter()
      .chain(of_the_tracks)
      .fold(0, |total, count| total.saturating_add(widen(count)))
  }

  /// How many of the scale and the duration are such that a segment cannot have them (RFC 9559 sections 5.1.2.9 and
  /// 5.1.2.10), either of which leaves it without a time. A width of a newer version is not checked.
  fn forbidden_times(&self) -> usize {
    let is_forbidden = |stored: &crate::model::FloatingPointValue| {
      !matches!(stored.width(), FloatingPointWidth::Unrecognized(_))
        && stored.binary_parts().is_none_or(|(significand, _)| significand <= 0)
    };
    let has_no_scale = self.timestamp_scale().is_some_and(|scale| *scale.value() == 0);
    usize::from(has_no_scale).saturating_add(usize::from(self.stored_duration().is_some_and(is_forbidden)))
  }

  /// Whether the `record` of an error, whose observations these details are, tells why such a time is none: by its
  /// first reason of the timing, which the probe records as it leaves the `Info`, ahead of what ended the probe.
  pub(in crate::details) fn have_their_time_explained(&self, record: &LimitRecord) -> bool {
    let first = record.first_reason(&Part::Timing);
    self.forbidden_times() == 0 || first.is_some_and(|first| tells_of_damage(first.reason()))
  }

  /// The reason that the timing has for such a time, where the report does not give it. One of a newer kind can stand
  /// for it.
  pub(super) fn untold_of_the_timing<'report>(&self, report: &'report MediaReport) -> Option<StatedReason<'report>> {
    let completeness = report.completeness();
    let given = completeness
      .reasons()
      .iter()
      .chain(completeness.record().first_reasons());
    let mut of_the_timing = given
      .filter(|reason| reason.part() == &Part::Timing)
      .map(PartReason::reason);
    let is_told = matches!(completeness.timing(), TimingStatus::Unrecognized(_)) || of_the_timing.any(tells_of_damage);
    (self.forbidden_times() > 0 && !is_told).then(|| StatedReason::new(&Part::Timing, &DAMAGED_STRUCTURE))
  }
}
