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

//! What a report's records say of the companions that were not read (`api.md` sections 5.4, 6.12, 6.15 and 13), held
//! against their status and their reasons:
//!
//! - **The entries of the source table and the expected companions** agree with the status (`companions_agree`), as the
//!   maintainer chose at the second and the third review of the third slice's first part.
//! - **A header whose companion was not read** has the companions' cause, as the maintainer chose at the review of
//!   revision 265 of the plan: they are not enabled beside `companions_not_enabled`, and cut short beside every other
//!   (`header_companions_agree`). The cause is one that a companion of the report can have: a request's, which an entry
//!   gives, or that of a companion refused before its request (`header_requests_exist`; the review of revision 283,
//!   which read a header whose companion was not found beside no request, its reason counted among the omitted ones).
//!   And a header that was attempted had its search begun in a companion that was opened (`searches_began`), as the
//!   maintainer chose at the review of revision 287.
//! - **A companion that was never requested** gives the companions a reason of their own, which names no source, for
//!   each cause that the headers, the status or an expected companion tell (`causes_not_given`), and a refusal whose
//!   limit none of them tells has one too (`refuses_a_companion`). The review of revision 283 read a companion refused
//!   by the retained data, whose reference that limit left out as well, as one reason of the companions.
//! - **It has an external reference too,** listed or counted among the omitted ones (`references_lacking`), as the
//!   maintainer chose at the review of revision 284, since nothing else of the report names such a companion. A
//!   companion that was requested is not held to it: its entry names it. One that was refused can have been requested
//!   later, where the limit had room again, and its reference then names a companion of an entry (the review of
//!   revision 285, which found such a report refused).
//! - **A reference names the companion of an entry** where both have the same identifier and the same name, and not the
//!   name alone: the review of revision 286 read the file `01_2` of a title set as requested by the entry of `01_1`,
//!   whose name both had.
//! - **Lookup was on or off** for the whole probe, and a refusal for good ends it
//!   (`crate::completeness::lookup_agrees`, `refusals_in_order`; that review and the one of revision 287). What a
//!   completeness cannot know, the report checks: its header states and the requests of its table
//!   (`says_one_thing_of_lookup`).

use std::collections::{HashMap, HashSet};

use super::MediaReport;
use super::header_reasons::header_reasons;
use crate::completeness::{
  Cause, CompanionStatus, NAME_UNAVAILABLE, Part, PartReason, Reason, ReasonKind, fell_short_for,
  headers_of_the_unrequested, lookup_agrees, lookup_off, of_the_unrequested, recorded_of_companions, refusals_in_order,
  stands_for_an_unrequested, unrequested_not_given,
};
use crate::model::{ExternalReference, Identifier, ReferenceKind, Stream};
use crate::source::{Requests, SourceEntry};
use crate::utilities::widen;

/// The companions that the report lists as expected, whether or not one was requested.
fn expected(report: &MediaReport) -> impl Iterator<Item = &ExternalReference> {
  report
    .external_references
    .iter()
    .filter(|reference| matches!(reference.kind(), ReferenceKind::ExpectedCompanion))
}

/// The companions' entries of the source table, one for each request.
fn requests(report: &MediaReport) -> impl Iterator<Item = &SourceEntry> {
  report.sources.iter().filter(|entry| entry.was_requested())
}

/// The expected companions that no entry requested, since no entry's attempted identity is theirs, the identifier and
/// the name alike, each with its name where one could be built. An entry always has both, so one without either matches
/// none.
fn unrequested(report: &MediaReport) -> impl Iterator<Item = Option<&str>> {
  let requested: HashSet<(Option<&str>, Option<&str>)> = requests(report)
    .filter_map(|entry| entry.attempted_identity())
    .map(|identity| (identity.identifier(), identity.requested_name()))
    .collect();
  expected(report)
    .filter(move |reference| {
      let identifier = reference.identifier().map(Identifier::as_str);
      !requested.contains(&(identifier, reference.location()))
    })
    .map(ExternalReference::location)
}

/// Whether the companions status agrees with the source table and the expected companions.
pub(super) fn companions_agree(report: &MediaReport) -> bool {
  let requested = requests(report).next().is_some();
  let lacking = || requests(report).any(SourceEntry::was_refused) || unrequested(report).next().is_some();
  match report.completeness.companions() {
    CompanionStatus::NotApplicable => !requested && expected(report).next().is_none(),
    CompanionStatus::NotEnabled => !requested,
    CompanionStatus::Complete => !lacking(),
    CompanionStatus::CutShort => true,
    CompanionStatus::Unrecognized(_) => has_first_reason(report) || !lacking(),
  }
}

/// Whether the companions have their first reason in the record, which a shortfall beside a status of a newer version
/// needs.
fn has_first_reason(report: &MediaReport) -> bool {
  report.completeness.record().first_reason(&Part::Companions).is_some()
}

/// The reasons of the header states that are a companion's, each with its stream.
fn of_companions(report: &MediaReport) -> impl Iterator<Item = (usize, &Reason)> {
  header_reasons(&report.streams).filter(|(_, reason)| reason.is_a_companions())
}

/// Whether the companions fell short for the cause of each header state whose reason is a companion's, as they did for
/// that of each reason that the completeness gives (`fell_short_for`).
pub(super) fn header_companions_agree(report: &MediaReport) -> bool {
  of_companions(report).all(|(_, reason)| fell_short_for(&report.completeness, reason))
}

/// Whether the reasons of the report, the requests of its source table and the counters that its record exhausts agree
/// whether companion lookup was on, and the refusals of companions before a request, by a reason of theirs or
/// `of_the_headers`, can have come in the order of the checks beside those requests. The usage counts the requests
/// (`crate::source::lookup_counted`), so it says nothing more.
pub(super) fn says_one_thing_of_lookup(report: &MediaReport, of_the_headers: &[&Reason]) -> bool {
  let completeness = &report.completeness;
  let ran = requests(report).next().is_some() || completeness.record().charges_lookup();
  let unrequested = of_the_unrequested(completeness).chain(of_the_headers.iter().copied());
  lookup_agrees(report.given_reasons(), ran)
    && refusals_in_order(&recorded_of_companions(completeness), unrequested, &report.sources)
}

impl MediaReport {
  /// The reasons that the report gives: those that its completeness keeps, its first ones and those of its header
  /// states that are a companion's, wherever one can say whether companion lookup was on.
  pub(crate) fn given_reasons(&self) -> impl Iterator<Item = &Reason> {
    let completeness = &self.completeness;
    let of_the_parts = completeness
      .reasons()
      .iter()
      .chain(completeness.record().first_reasons());
    of_the_parts
      .map(PartReason::reason)
      .chain(of_companions(self).map(|(_, reason)| reason))
  }

  /// The causes for which companions of the report were never requested, wherever it states one.
  pub(crate) fn causes_of_the_unrequested(&self) -> Vec<&Reason> {
    let mut causes = unrequested_by_the_headers(self, &Requests::of(&self.sources));
    causes.extend(of_the_unrequested(&self.completeness));
    causes
  }
}

/// Whether a companion was opened wherever the search for a header had begun in one when it needed another that was not
/// read. Without one the header is not attempted (`api.md` section 5.4).
pub(super) fn searches_began(report: &MediaReport) -> bool {
  let has_begun = |stream: &Stream| stream.header_status().began_in_a_companion();
  requests(report).any(SourceEntry::was_opened) || !report.streams.iter().any(has_begun)
}

/// Whether the companion of each header state whose reason is a companion's can have fallen short so.
pub(super) fn header_requests_exist(report: &MediaReport, requests: &Requests<'_>) -> bool {
  of_companions(report).all(|(_, reason)| requests.tell_of(reason))
}

/// The causes for which the headers say that their companions were never requested: one for each header state, and one
/// for each given reason of the headers, which tells it where the state holds no reason or is of a newer version (the
/// review of revision 287, which read such a reason beside no companion that had it and no reference).
///
/// A header's `companion_limited` can be a request's or a refusal's before one. Where its own reason is kept or first,
/// that reason tells, since it names the source of a request; where it is not, the reason is taken as that of an entry
/// that gives the same one, so that a report is held to no more than it says.
pub(super) fn unrequested_by_the_headers<'report>(
  report: &'report MediaReport,
  requests: &Requests<'_>,
) -> Vec<&'report Reason> {
  let completeness = &report.completeness;
  let names_a_source: HashMap<(usize, Cause<'_>), bool> = completeness
    .reasons()
    .iter()
    .chain(completeness.record().first_reasons())
    .filter(|reason| *reason.part() == Part::Headers)
    .filter_map(|reason| {
      let key = (reason.stream()?, reason.reason().stated_cause());
      Some((key, reason.source_identifier().is_some()))
    })
    .collect();
  of_companions(report)
    .filter(|(stream, reason)| {
      let given = names_a_source.get(&(*stream, reason.stated_cause())).copied();
      !reason.is_a_requests() || !given.unwrap_or_else(|| requests.can_give(reason))
    })
    .map(|(_, reason)| reason)
    .chain(headers_of_the_unrequested(completeness))
    .collect()
}

/// The causes for which companions were never requested, each once, that no reason of theirs gives: those
/// `of_the_headers`, that of a status which says that lookup was off, and that of an expected companion without a name.
pub(super) fn causes_not_given<'report>(
  report: &'report MediaReport,
  of_the_headers: &[&'report Reason],
) -> Vec<(&'report Part, &'report Reason)> {
  let completeness = &report.completeness;
  let nameless = cut_short(report)
    && unrequested(report).any(|name| name.is_none())
    && !stands_for_an_unrequested(completeness, NAME_UNAVAILABLE.kind());
  let causes = of_the_headers
    .iter()
    .copied()
    .chain(lookup_off(completeness))
    .chain(nameless.then_some(&NAME_UNAVAILABLE));
  unrequested_not_given(completeness, causes)
}

/// Whether an expected companion that has a name was refused before its request, for which neither a given reason nor
/// one of `causes` stands.
pub(super) fn refuses_a_companion(report: &MediaReport, causes: &[(&Part, &Reason)]) -> bool {
  cut_short(report)
    && unrequested(report).any(|name| name.is_some())
    && !causes.iter().any(|(_, cause)| cause.refuses_a_request())
    && !stands_for_an_unrequested(&report.completeness, &ReasonKind::CompanionLimited)
}

/// The fewest companions that were never requested whose external references the list lacks, so that each was counted
/// among those that were not kept (`api.md` sections 6.12 and 13). Each kind of cause for which the report says that
/// there was one needs a reference that such a companion can have: one without a name where no name could be built, one
/// with a name for a refusal by a limit, and any for lookup that was off, which its status says too.
///
/// The name of a companion that was refused for good is one that no entry requested. Any other limit can have had room
/// when the file named the companion again, so that its entry can have the name. The refusals by two limits need no two
/// references, since such a companion is judged each time. A reference of a newer kind can stand for any of them, since
/// only its version knows what it refers to.
pub(super) fn references_lacking(report: &MediaReport, of_the_headers: &[&Reason]) -> u64 {
  let completeness = &report.completeness;
  let says = |is_meant: &dyn Fn(&Reason) -> bool| {
    of_the_unrequested(completeness)
      .chain(of_the_headers.iter().copied())
      .any(is_meant)
  };
  let says_kind = |kind: &ReasonKind| says(&|cause| cause.kind() == kind);
  let nameless = says_kind(NAME_UNAVAILABLE.kind()) && unrequested(report).all(|name| name.is_some());
  let refused = if says(&Reason::refuses_for_good) {
    unrequested(report).all(|name| name.is_none())
  } else {
    says_kind(&ReasonKind::CompanionLimited) && expected(report).all(|reference| reference.location().is_none())
  };
  let off =
    matches!(completeness.companions(), CompanionStatus::NotEnabled) || says_kind(&ReasonKind::CompanionsNotEnabled);
  let lacking = u64::from(nameless)
    .saturating_add(u64::from(refused))
    .max(u64::from(off && unrequested(report).next().is_none()));
  let of_a_newer_kind = report
    .external_references
    .iter()
    .filter(|reference| matches!(reference.kind(), ReferenceKind::Unrecognized(_)))
    .count();
  lacking.saturating_sub(widen(of_a_newer_kind))
}

/// Whether lookup was on and the companions fell short, so that one that was not requested had no name or was refused
/// by a limit (`api.md` section 13). A status of a newer version is not checked.
fn cut_short(report: &MediaReport) -> bool {
  matches!(report.completeness.companions(), CompanionStatus::CutShort)
}
