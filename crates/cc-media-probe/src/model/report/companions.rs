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
//!   And a header that was attempted had its search begun in a companion that was opened
//!   (`crate::source::opens_explain`), as the maintainer chose at the review of revision 287, one that the usage counts
//!   where only it can tell (the review of revision 289).
//! - **A companion that was never requested** gives the companions a reason of their own, which names no source, for
//!   each cause that the headers, the status or an expected companion tell (`causes_not_given`), and a refusal whose
//!   limit none of them tells has one too (`refuses_a_companion`; `super::lookup`). The review of revision 283 read a
//!   companion refused by the retained data, whose reference that limit left out as well, as one reason of the
//!   companions.
//! - **It has an external reference too,** listed or counted among the omitted ones (`Referenced`), as the
//!   maintainer chose at the review of revision 284, since nothing else of the report names such a companion. A
//!   companion that was requested is not held to it: its entry names it. One that was refused can have been requested
//!   later, where the limit had room again, and its reference then names a companion of an entry (the review of
//!   revision 285, which found such a report refused). A refusal that only its exhausted limit tells, since its reason
//!   was counted, needs one all the same (the review of revision 292), and has that reason (that of revision 293).
//! - **A reference that was not kept can be all that tells of one** (`lost_an_unrequested`), unless another part can
//!   have found it, which then has a reason of the storage: that review read the input's end as discovery's only reason
//!   stand for one.
//! - **A reference names the companion of an entry** where both have the same identifier and the same name, and not the
//!   name alone: the review of revision 286 read the file `01_2` of a title set as requested by the entry of `01_1`,
//!   whose name both had.
//!
//! Whether all of it can be what one lookup gave is `super::lookup`'s.

use std::collections::HashMap;

use super::MediaReport;
use super::header_reasons::header_reasons;
use crate::Limit;
use crate::completeness::{
  Cause, CompanionStatus, Evidence, NAME_UNAVAILABLE, Part, PartReason, Reason, ReasonKind, StatedReason,
  fell_short_for, headers_of_the_unrequested, lookup_off, of_the_unrequested, stands_for_an_unrequested,
  unrequested_not_given,
};
use crate::model::{ExternalReference, Identifier, ReferenceKind};
use crate::source::{Requests, SourceEntry, SourceIdentifier};
use crate::utilities::widen;

/// The companions that the report lists as expected, whether or not one was requested.
fn expected(report: &MediaReport) -> impl Iterator<Item = &ExternalReference> {
  report
    .external_references
    .iter()
    .filter(|reference| matches!(reference.kind(), ReferenceKind::ExpectedCompanion))
}

/// The companions' entries of the source table, one for each request.
pub(super) fn requests(report: &MediaReport) -> impl Iterator<Item = &SourceEntry> {
  report.sources.iter().filter(|entry| entry.was_requested())
}

/// The expected companions, each with its name where one could be built, and with the last entry that requested it, if
/// any: the one whose attempted identity is its own, the identifier and the name alike. An entry always has both, so
/// one without either matches none. The table can list the entries in any order, and the last request is that of the
/// highest identifier (the review of plan revision 295, which had the last of the list instead).
fn expected_with_requests(report: &MediaReport) -> impl Iterator<Item = (Option<&str>, Option<SourceIdentifier>)> {
  let mut requested: HashMap<(Option<&str>, Option<&str>), SourceIdentifier> = HashMap::new();
  for entry in requests(report) {
    if let Some(identity) = entry.attempted_identity() {
      let asked = (Some(identity.identifier()), Some(identity.requested_name()));
      let last = requested.entry(asked).or_insert(entry.identifier());
      *last = entry.identifier().max(*last);
    }
  }
  expected(report).map(move |reference| {
    let identifier = reference.identifier().map(Identifier::as_str);
    let name = reference.location();
    (name, requested.get(&(identifier, name)).copied())
  })
}

/// The expected companions that no entry requested, each with its name where one could be built.
fn unrequested(report: &MediaReport) -> impl Iterator<Item = Option<&str>> {
  expected_with_requests(report)
    .filter(|(_, requested)| requested.is_none())
    .map(|(name, _)| name)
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
}

/// Whether the companion of each header state whose reason is a companion's can have fallen short so, beside the source
/// that `failed`, where an error names one.
pub(super) fn header_requests_exist(report: &MediaReport, failed: Option<SourceIdentifier>) -> bool {
  let requests = requests_beside(report, failed);
  of_companions(report).all(|(_, reason)| requests.tell_of(reason))
}

/// The causes for which the requests of the report gave no companion, beside the source that `failed`, where an error
/// names one, or that the report says did.
pub(super) fn requests_beside(report: &MediaReport, failed: Option<SourceIdentifier>) -> Requests<'_> {
  let evidence = Evidence {
    sources: Some(&report.sources),
    failed,
    ..Evidence::of(report.completeness.record(), report.completeness.reasons())
  };
  Requests::of(&report.sources, evidence.failed_source())
}

/// The cause of each reason of the headers that the completeness gives, by its stream, with whether it names a source.
fn given_of_the_headers(report: &MediaReport) -> HashMap<(usize, Cause<'_>), bool> {
  let completeness = &report.completeness;
  let given = completeness
    .reasons()
    .iter()
    .chain(completeness.record().first_reasons());
  given
    .filter(|reason| *reason.part() == Part::Headers)
    .filter_map(|reason| {
      let key = (reason.stream()?, reason.reason().stated_cause());
      Some((key, reason.source_identifier().is_some()))
    })
    .collect()
}

/// The causes of the header states whose companion was not read that only the states tell, so that nothing says which
/// request gave each, if one did.
pub(super) fn untold_by_the_headers(report: &MediaReport) -> impl Iterator<Item = &Reason> {
  let given = given_of_the_headers(report);
  let untold =
    of_companions(report).filter(move |(stream, reason)| !given.contains_key(&(*stream, reason.stated_cause())));
  untold.map(|(_, reason)| reason)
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
  let names_a_source = given_of_the_headers(report);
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
/// `of_the_headers`, that of a status which says that lookup was off, that of an expected companion without a name, and
/// the `lasting` ones by which a limit refused one for good, though only its exhaustion tells it.
pub(super) fn causes_not_given<'report>(
  report: &'report MediaReport,
  of_the_headers: &[&'report Reason],
  lasting: &'report [Reason],
) -> Vec<StatedReason<'report>> {
  let completeness = &report.completeness;
  let nameless = cut_short(report)
    && unrequested(report).any(|name| name.is_none())
    && !stands_for_an_unrequested(completeness, NAME_UNAVAILABLE.kind());
  let causes = of_the_headers
    .iter()
    .copied()
    .chain(lookup_off(completeness))
    .chain(nameless.then_some(&NAME_UNAVAILABLE))
    .chain(lasting);
  unrequested_not_given(completeness, causes)
}

/// Whether an expected companion that has a name was refused before its request, for which neither a given reason nor
/// one of `causes` stands.
pub(super) fn refuses_a_companion(report: &MediaReport, causes: &[StatedReason<'_>]) -> bool {
  cut_short(report)
    && unrequested(report).any(|name| name.is_some())
    && !causes.iter().any(|stated| stated.reason.refuses_a_request())
    && !stands_for_an_unrequested(&report.completeness, &ReasonKind::CompanionLimited)
}

/// Whether a reference that was not kept is all that tells of a companion which was never requested, so that the cause
/// of that companion was counted too, as the search over the courses of lookup found: no request was made whose
/// companion the reference can be, no reason of another part says that it lost one, and neither a reason nor one of
/// `causes` says why a companion was not requested. Where another part fell short for another cause, its reason of the
/// reference can have been counted instead (`another_can_have_found`).
pub(super) fn lost_an_unrequested(report: &MediaReport, causes: &[StatedReason<'_>]) -> bool {
  let completeness = &report.completeness;
  let record = completeness.record();
  let given = completeness.reasons().iter().chain(record.first_reasons());
  let mut given = given.map(StatedReason::given);
  // A known kind says what it is of, whatever limit it names (the review of plan revision 294).
  let is_a_cause = |reason: &Reason| reason.is_a_companions() || reason.is_of_a_newer_kind();
  record.omitted_references() > 0
    && causes.is_empty()
    && requests(report).next().is_none()
    && !given.any(|given| *given.part != Part::Companions && given.tells_of_a_reference())
    && !of_the_unrequested(completeness).any(is_a_cause)
}

/// Whether a part other than the companions fell short that finds references, so that it can have found one that was
/// not kept, for a reason that was counted.
pub(super) fn another_can_have_found(report: &MediaReport) -> bool {
  let is_anothers = |first: &PartReason| first.part().finds_references() && *first.part() != Part::Companions;
  report.completeness.record().first_reasons().iter().any(is_anothers)
}

/// What the external references of a report say of its companions that were never requested, each of which has one,
/// listed or counted among those that were not kept (`api.md` sections 6.12 and 13). Each kind of cause for which the
/// report says that there was one needs a reference that such a companion can have: one without a name where no name
/// could be built, one with a name for a refusal by a limit, and any for lookup that was off, which its status says
/// too.
///
/// The name of a companion that was refused for good is one that no entry requested. Any other limit can have had room
/// when the file named the companion again, so that an entry of a later request can have the name, and none of an
/// earlier one, as the search over the courses of lookup found. The refusals by two limits need no two references,
/// since such a companion is judged each time. A reference of a newer kind can stand for any of them, since only its
/// version knows what it refers to.
pub(super) struct Referenced<'report> {
  /// The limits that refused a companion, where no listed reference can be that of one that no entry requested.
  refusing: Vec<&'report Limit>,
  /// The last request whose companion the list names.
  last: Option<SourceIdentifier>,
  /// How many references without a name are lacking.
  nameless: u64,
  /// How many of any companion that was never requested, while lookup was off.
  of_any: u64,
  /// How many of a newer kind are listed.
  of_a_newer_kind: u64,
}

impl<'report> Referenced<'report> {
  /// What those of the report say of companions that were never requested for `causes`.
  pub(super) fn of(report: &'report MediaReport, causes: &[&'report Reason]) -> Referenced<'report> {
    let says_kind = |kind: &ReasonKind| causes.iter().any(|cause| cause.kind() == kind);
    let named: Vec<Option<SourceIdentifier>> = expected_with_requests(report)
      .filter_map(|(name, requested)| name.map(|_| requested))
      .collect();
    let lists_another = named.contains(&None);
    let refusals = causes
      .iter()
      .filter(|cause| *cause.kind() == ReasonKind::CompanionLimited);
    let is_off = matches!(report.completeness.companions(), CompanionStatus::NotEnabled)
      || says_kind(&ReasonKind::CompanionsNotEnabled);
    let of_a_newer_kind = report
      .external_references
      .iter()
      .filter(|reference| matches!(reference.kind(), ReferenceKind::Unrecognized(_)));
    Referenced {
      refusing: refusals
        .filter(|_| !lists_another)
        .filter_map(|cause| cause.limit())
        .collect(),
      last: named.into_iter().max().flatten(),
      nameless: u64::from(says_kind(NAME_UNAVAILABLE.kind()) && unrequested(report).all(|name| name.is_some())),
      of_any: u64::from(is_off && unrequested(report).next().is_none()),
      of_a_newer_kind: widen(of_a_newer_kind.count()),
    }
  }

  /// The limits that refused a companion of which no listed reference is known to be.
  pub(super) fn refusing(&self) -> impl Iterator<Item = &'report Limit> {
    self.refusing.iter().copied()
  }

  /// The ways in which a companion that a limit refused can have its reference, each with the request that asked for it
  /// later, if one did, and with the fewest references that are then lacking.
  pub(super) fn ways(&self) -> Vec<(Option<SourceIdentifier>, u64)> {
    let lacking = |refused: u64| {
      let lacking = self.nameless.saturating_add(refused).max(self.of_any);
      lacking.saturating_sub(self.of_a_newer_kind)
    };
    if self.refusing.is_empty() {
      return vec![(None, lacking(0))];
    }
    let later = self.last.map(|source| (Some(source), lacking(0)));
    later.into_iter().chain([(None, lacking(1))]).collect()
  }
}

/// Whether lookup was on and the companions fell short, so that one that was not requested had no name or was refused
/// by a limit (`api.md` section 13). A status of a newer version is not checked.
fn cut_short(report: &MediaReport) -> bool {
  matches!(report.completeness.companions(), CompanionStatus::CutShort)
}
