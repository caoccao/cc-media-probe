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
//! that is read has one only where it says so: by the warning of each such value (`warnings`), and by the damage of
//! what it belongs to. The review of plan revision 313 read an error whose observations had a scale of 0 without the
//! reason of the timing.

use super::super::constants::IDENTIFIER_BYTES;
use super::constants::{LEAST_SETTING, ONE_OCTET, THREE_OCTETS, TWO_OCTETS};
use super::content::{duration, element, number, setting};
use super::discovery::tells_of_damage;
use crate::MediaReport;
use crate::completeness::{DAMAGED_STRUCTURE, LimitRecord, Part, PartReason, StatedReason, TimingStatus};
use crate::details::{LinkedSegment, MatroskaDetails, MatroskaTrackDetails};
use crate::model::{FloatingPointWidth, Identifier};
use crate::utilities::widen;

impl MatroskaDetails {
  /// The bytes of each version of the document type that the details hold and that no document can have.
  pub(super) fn forbidden_versions(&self) -> impl Iterator<Item = u64> {
    let versions = [self.document_type_version(), self.document_type_read_version()];
    let forbidden = versions
      .into_iter()
      .filter(|version| version.is_some_and(|own| *own.value() == 0));
    forbidden.map(|version| setting(TWO_OCTETS, version).max(LEAST_SETTING))
  }

  /// Only these values can stand before the first possible child of a `TrackEntry`.
  pub(super) fn forbidden_values(&self) -> impl Iterator<Item = u64> {
    let of = |octets: u64, stored: Option<&Identifier>| {
      let own = stored.filter(|identifier| identifier.is_zero());
      own.map(|_| element(octets, widen(IDENTIFIER_BYTES)))
    };
    let of_a_link = |link: Option<&LinkedSegment>| of(THREE_OCTETS, link.and_then(LinkedSegment::unique_identifier));
    let of_the_information = [
      of(TWO_OCTETS, self.segment_unique_identifier()),
      of_a_link(self.previous_segment()),
      of_a_link(self.next_segment()),
    ];
    of_the_information.into_iter().flatten().chain(self.forbidden_times())
  }

  /// The bytes of the scale and of the duration, each where a segment cannot have it (RFC 9559 sections 5.1.2.9 and
  /// 5.1.2.10), either of which leaves it without a time. A width of a newer version is not checked.
  fn forbidden_times(&self) -> impl Iterator<Item = u64> {
    let is_forbidden = |stored: &crate::model::FloatingPointValue| {
      !matches!(stored.width(), FloatingPointWidth::Unrecognized(_))
        && stored.binary_parts().is_none_or(|(significand, _)| significand <= 0)
    };
    let scale = self.timestamp_scale().filter(|scale| *scale.value() == 0);
    let stored = self.stored_duration().filter(|stored| is_forbidden(stored));
    let scale = scale.map(|_| setting(THREE_OCTETS, scale));
    scale.into_iter().chain(stored.map(duration))
  }

  /// Whether the segment has no time for one of them.
  fn has_a_forbidden_time(&self) -> bool {
    self.forbidden_times().next().is_some()
  }

  /// Whether the `record` of an error, whose observations these details are, tells why such a time is none: by its
  /// first reason of the timing, which the probe records as it leaves the `Info`, ahead of what ended the probe.
  pub(in crate::details) fn have_their_time_explained(&self, record: &LimitRecord) -> bool {
    let first = record.first_reason(&Part::Timing);
    !self.has_a_forbidden_time() || first.is_some_and(|first| tells_of_damage(first.reason()))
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
      .filter(|reason| reason.part() == &Part::Timing && reason.stream().is_none())
      .map(PartReason::reason);
    let is_told = matches!(completeness.timing(), TimingStatus::Unrecognized(_)) || of_the_timing.any(tells_of_damage);
    (self.has_a_forbidden_time() && !is_told).then(|| StatedReason::new(&Part::Timing, &DAMAGED_STRUCTURE))
  }
}

impl MatroskaTrackDetails {
  /// Forbidden identities occupy their own entry even when other values are also damaged.
  pub(super) fn forbidden_identities(&self) -> impl Iterator<Item = u64> {
    let numbers = [ONE_OCTET, TWO_OCTETS, ONE_OCTET];
    let forbidden = self.forbidden_numbers().into_iter().zip(numbers);
    let of_the_numbers = forbidden.map(|(stored, octets)| stored.map(|stored| element(octets, number(stored))));
    let codec = self
      .codec_identifier_data()
      .map(|data| element(ONE_OCTET, widen(data.len())));
    of_the_numbers.chain([codec]).flatten()
  }
}
