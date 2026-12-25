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

//! The shortfalls that a report's own records state (`api.md` sections 5.3, 5.4, 6.3, 6.9 and 13; `json-output.md`
//! section 10), held against its completeness, as the maintainer chose at the second review of the third slice's
//! first part, which read a tag set of an incomplete scope and a companion refused by a limit beside a complete
//! report:
//!
//! - **The tags.** A tag set whose target scope is incomplete leaves the tags incomplete (section 6.9).
//! - **The companions.** A companion's entry in the source table says that lookup was on and a request was made, so
//!   the companions are complete or cut short, and cut short when the entry was not opened: not found, declined or
//!   refused by a limit (section 13). An expected companion that the report lists says that the input expects one,
//!   so the companions are not "not applicable" (`super::companions`). The reason of an entry that names a limit names
//!   one that the record pairs with the part that it stopped first, so one that it holds as exhausted.
//!
//! The third review of that part read a nameless expected companion beside complete companions, so, as the
//! maintainer chose, an expected companion that no entry requested, whose name no entry's requested name is, rules
//! out complete companions: lookup was off, no name could be built, or a limit refused it before its request. A
//! nameless one matches no entry. That review also read a tag set of an incomplete scope beside tags of a newer
//! status and no first reason, so a shortfall that a record states beside a status of a newer version needs that
//! part's first reason, which the newer status cannot erase, as a header state does (section 5.3).
//!
//! The fourth review of that part read a protection declaration of the scope `unread` beside complete discovery, so
//! such a declaration, which records an interruption of the structure that held it, leaves discovery incomplete
//! (section 6.3), as a program whose map was cut short or never found does, since the map can declare streams that the
//! report lacks (section 6.11; the review of revision 265 of the plan). Such a program needs a reason of discovery that
//! names no stream, kept, first or counted among the omitted ones, since one that names a stream says that none is
//! missing (section 5.3; the review of revision 281). A protection that was not examined in full states no shortfall of
//! its own, since an encoding that this version cannot undo leaves it so by design.
//!
//! The reasons that the records state agree with the completeness: a reason that names a request is its entry's
//! (`crate::source::requests_agree`); and the reason of each entry not opened and of each header state is kept, the
//! first reason of its part, or counted among the omitted reasons, with a limit that a header state's reason names
//! among the exhausted ones (`super::header_reasons`, fourth review), and paired with the part that it stopped
//! first (fifth review). The reasons of the headers follow the header state of the stream that each names
//! (`header_reasons_follow`; the review of revision 244 of plan Phase 4, task 8), and a companion's reason of a header
//! stands beside companions that fell short for the same cause, which one of them can have had (`super::companions`;
//! the review of revision 283 of the plan). A companion that was never requested has an external reference, listed or
//! counted, and one that a limit refused for a reason that was not kept stands beside a limit that can have refused it
//! (that of revision 284). A reference of such a companion that was counted leaves the companions a reason of its own,
//! which one of another part is not (that of revision 285). The omitted reasons count what these records and the
//! completeness say was neither kept nor first, together (`omitted_at_least`; that of revision 282).
//!
//! The usage states the companion lookup that ran, so, as the maintainer chose at the seventh review of that part,
//! which read companion requests counted beside companions not applicable, companions that are not applicable or
//! not enabled stand beside a usage that counts no companion request and no companion source opened: they have no
//! request, and the usage counts those of the table (`crate::source::lookup_counted`; the review of revision 287). A
//! status of a newer version is not checked, but a reason that says that lookup was off is, beside it too
//! (`says_one_thing_of_lookup`; the review of revision 286).

use super::MediaReport;
use super::companions::{
  causes_not_given, companions_agree, header_companions_agree, header_requests_exist, references_lacking,
  refuses_a_companion, says_one_thing_of_lookup, searches_began, unrequested_by_the_headers,
};
use super::constants::{
  HEADER_REASONS_MESSAGE, SHORTFALL_MESSAGE, UNCOUNTED_REASON_MESSAGE, UNOPENED_COMPANION_MESSAGE,
  UNREFERENCED_COMPANION_MESSAGE,
};
use super::header_reasons::{header_reasons_follow, header_reasons_not_kept, header_reasons_stopped};
use crate::completeness::{
  COMPANION_LOOKUP_MESSAGE, Part, Shortfall, Stated, can_have_refused_a_companion, omitted_at_least,
};
use crate::model::{Program, Protection, ProtectionDeclaration, ProtectionScope, Stream, TagSet, TargetScope};
use crate::source::{REQUEST_REASON_MESSAGE, Requests, SourceEntry, request_reasons_not_kept, requests_agree};

/// The checks of the shortfalls that the report's records state.
pub(super) fn check_shortfalls(report: &MediaReport) -> Result<(), &'static str> {
  let completeness = &report.completeness;
  let record = completeness.record();
  let stated = tags_agree(report)
    && discovery_agrees(report)
    && companions_agree(report)
    && record.limits_stopped(report.sources.iter().filter_map(SourceEntry::reason))
    && header_reasons_stopped(report)
    && header_companions_agree(report);
  if !stated {
    return Err(SHORTFALL_MESSAGE);
  }
  let reasons = completeness.reasons().iter().chain(record.first_reasons());
  let requests = Requests::of(&report.sources);
  if !requests_agree(&report.sources, reasons) || !header_requests_exist(report, &requests) {
    return Err(REQUEST_REASON_MESSAGE);
  }
  if !searches_began(report) {
    return Err(UNOPENED_COMPANION_MESSAGE);
  }
  if !header_reasons_follow(report) {
    return Err(HEADER_REASONS_MESSAGE);
  }
  let of_the_headers = unrequested_by_the_headers(report, &requests);
  if !says_one_thing_of_lookup(report, &of_the_headers) {
    return Err(COMPANION_LOOKUP_MESSAGE);
  }
  let references_lacking = references_lacking(report, &of_the_headers);
  if references_lacking > record.omitted_references() {
    return Err(UNREFERENCED_COMPANION_MESSAGE);
  }
  let causes = causes_not_given(report, &of_the_headers);
  let refuses_a_companion = refuses_a_companion(report, &causes);
  if refuses_a_companion && !can_have_refused_a_companion(completeness) {
    return Err(SHORTFALL_MESSAGE);
  }
  let mut reasons = causes;
  reasons.append(&mut request_reasons_not_kept(&report.sources, completeness));
  reasons.append(&mut header_reasons_not_kept(report));
  let stated = Stated {
    reasons,
    lacks_streams: lacks_streams(report),
    refuses_a_companion,
    omits_a_companion: references_lacking > 0,
  };
  if omitted_at_least(completeness, &stated) <= record.omitted_reasons() {
    Ok(())
  } else {
    Err(UNCOUNTED_REASON_MESSAGE)
  }
}

/// Whether the part has its first reason in the record, which a shortfall beside a status of a newer version needs.
fn has_first_reason(report: &MediaReport, part: &Part) -> bool {
  report.completeness.record().first_reason(part).is_some()
}

/// Whether a shortfall that a record states, when `cut`, stands beside a status that records one, or beside a status
/// of a newer version, `None`, and the part's first reason.
fn stated_beside(report: &MediaReport, part: &Part, shortfall: Option<bool>, cut: bool) -> bool {
  match shortfall {
    Some(true) => true,
    Some(false) => !cut,
    None => !cut || has_first_reason(report, part),
  }
}

/// Whether a tag set of an incomplete scope stands beside incomplete tags.
fn tags_agree(report: &MediaReport) -> bool {
  let cut = report
    .tag_sets
    .iter()
    .map(TagSet::target_scope)
    .any(|scope| matches!(scope, TargetScope::Incomplete));
  stated_beside(report, &Part::Tags, report.completeness.tags().shortfall(), cut)
}

/// Whether a program of the report can hold streams that the report lacks, since its map was not read in full.
fn lacks_streams(report: &MediaReport) -> bool {
  report.programs.iter().any(Program::lacks_streams)
}

/// Whether a protection declaration whose scope was not read, and a program whose map was not read in full, stands
/// beside incomplete discovery.
fn discovery_agrees(report: &MediaReport) -> bool {
  let unread = report
    .streams
    .iter()
    .filter_map(Stream::protection)
    .flat_map(Protection::declarations)
    .map(ProtectionDeclaration::scope)
    .any(|scope| matches!(scope, ProtectionScope::Unread));
  let cut = unread || lacks_streams(report);
  stated_beside(
    report,
    &Part::Discovery,
    report.completeness.discovery().shortfall(),
    cut,
  )
}
