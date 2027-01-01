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

//! What an error record says of companion lookup, which one option turns on or off for the whole probe (`api.md`
//! sections 10.2 and 13). The review of plan revision 286 read a completeness that said both, which an error record
//! cannot say either, and that of revision 287 read one that contradicted its own partial report, of which only the
//! first reasons were compared. So everything that the record holds is held together, and the partial report checks
//! itself as any report does:
//!
//! - **The error's reason,** where it is a companion's, is one that a companion of the probe had: a request of the
//!   source table gave it, or a limit refused the companion before its request, and the companions fell short for it.
//! - **Lookup was off or on,** by that reason, every reason of the partial report or, without one, the first reasons,
//!   by the requests of the table, the exhausted counters and the usage.
//! - **The order** in which some probe can have met it all, the refusals of companions, the requests and the failure
//!   of the source that the error names, whatever that one's entry says (`crate::completeness::Course`; the reviews of
//!   plan revisions 287 and 295). A partial report is held to it again with what the error says beside it
//!   (`crate::model::Beside`), its count of omitted reasons among it.
//! - **The counters** of the usage are those of the requests that the table lists. A probe that made one holds a
//!   partial report or observations, so an error with neither counts none. One of a kind of a newer version can say
//!   otherwise. A partial report counts the same (`super::references`).

use super::constants::ERROR_COMPANION_MESSAGE;
use super::parts::ErrorParts;
use super::{ErrorKind, Observations};
use crate::completeness::{
  COMPANION_LOOKUP_MESSAGE, Course, Evidence, Part, PartReason, Reason, Requested, Tries, Way, fell_short_for,
  last_request, lasting_causes, lookup_agrees, tells_of_a_request,
};
use crate::diagnostics::Diagnostic;
use crate::model::Beside;
use crate::source::{LOOKUP_COUNTERS_MESSAGE, Openings, Requests, Rows, SourceEntry, Told, lookup_counted};

/// The checks of what the error record says of companion lookup, with what the consistency check finds `beside` it.
pub(super) fn check_lookup<'parts>(parts: &'parts ErrorParts, beside: Beside<'parts>) -> Result<(), &'static str> {
  let (own, given) = (own_reason(parts), given_reasons(parts));
  let ran = parts.record.charges_lookup() || !parts.usage.charges_no_lookup();
  let table = parts.sources();
  let requested = table.unwrap_or_default().iter().any(SourceEntry::was_requested)
    || parts.record.first_reasons().iter().any(tells_of_a_request);
  if !lookup_agrees(given.into_iter().chain(own), ran || requested) {
    return Err(COMPANION_LOOKUP_MESSAGE);
  }
  if !own.is_none_or(|reason| fell_short(parts, reason)) {
    return Err(ERROR_COMPANION_MESSAGE);
  }
  if table.is_none() && matches!(parts.kind, ErrorKind::Unrecognized(_)) {
    return Ok(());
  }
  let sources = table.unwrap_or_default();
  if !lookup_counted(sources, &parts.usage) {
    return Err(LOOKUP_COUNTERS_MESSAGE);
  }
  let has_failed = matches!(parts.kind, ErrorKind::SourceFailed);
  let failed = parts.source_identifier.filter(|_| has_failed);
  let requests = Requests::of(sources, failed);
  if !own.is_none_or(|reason| requests.tell_of(reason)) {
    return Err(ERROR_COMPANION_MESSAGE);
  }
  // An offset in a source says that it was opened: one that failed at its opening has none (`api.md` section 10.1).
  let beside = Beside {
    cause: own,
    place: parts.source_identifier.filter(|_| parts.offset.is_some()),
    failed,
    ..beside
  };
  let agrees = match &parts.partial_report {
    Some(report) => report.lookup_is_explained(&beside).is_ok(),
    None => observed_agree(parts, sources, &beside),
  };
  if agrees { Ok(()) } else { Err(COMPANION_LOOKUP_MESSAGE) }
}

/// Whether some course of lookup gives what an error without a partial report states of companions, by the first
/// reasons of its record and by what stands `beside` them, and the sources opened, since no stream is known whose
/// header could. A companion whose source failed at its opening was not read, so the companions have a first reason
/// beside it.
fn observed_agree(parts: &ErrorParts, sources: &[SourceEntry], beside: &Beside<'_>) -> bool {
  let mut told = Told::by(parts.record.first_reasons());
  let observed = parts.observations.iter().flat_map(Observations::diagnostics);
  let places = observed.filter(|diagnostic| diagnostic.offset().is_some());
  for source in places.map(Diagnostic::source_identifier).chain(beside.place) {
    told.add_opened(source);
  }
  if let Some(failed) = beside.failed {
    told.add_failure(failed);
  }
  let rows = Rows::of(sources, &told);
  let requested = Requested {
    record: &parts.record,
    kept: &[],
    stated: beside.cause.into_iter().collect(),
    sources,
    told: &told,
    rows: &rows,
    failed: beside.failed,
    has_failed: false,
  };
  let Some(endings) = requested.endings() else {
    return false;
  };
  let mut tries = Tries::of(sources.len().saturating_add(parts.record.first_reasons().len()));
  let can_be = |way: Way<'_>| {
    if !tries.take() {
      return true;
    }
    let table = endings.table(&way, sources);
    let requests = Requests::settled(&table);
    let own = beside
      .cause
      .filter(|cause| !(cause.is_a_requests() && requests.can_give(cause)));
    let evidence = Evidence {
      unrequested: own.into_iter().chain(way.refused).collect(),
      sources: Some(&table),
      rows: Some(&rows),
      failed: beside.failed,
      ..Evidence::of(&parts.record, &[])
    };
    let mut told = told.clone();
    told.last = last_request(&lasting_causes(&evidence));
    let count = evidence.needs_of_a_row();
    let openings = Openings::of(&table, &parts.usage, &told, Some((&rows, count)));
    let Some(openings) = openings.filter(|_| lookup_counted(&table, &parts.usage)) else {
      return false;
    };
    let mut readings = openings.readings();
    let is_ordered = readings.by_ref().any(|reading| {
      let mut evidence: Evidence<'_> = evidence.clone();
      (evidence.reading, evidence.unread) = (Some(&reading), reading.unread);
      !tries.take() || Course::of(&evidence).solve(&evidence, &mut tries, &mut |_| true)
    });
    is_ordered || readings.is_cut()
  };
  let mut ways = endings.ways();
  ways.by_ref().any(can_be) || ways.is_cut()
}

/// The error's own reason, where it is a companion's.
fn own_reason(parts: &ErrorParts) -> Option<&Reason> {
  parts.reason.as_ref().filter(|reason| reason.is_a_companions())
}

/// The reasons that the error's partial data gives: those of its partial report, or its first reasons.
fn given_reasons(parts: &ErrorParts) -> Vec<&Reason> {
  match &parts.partial_report {
    Some(report) => report.given_reasons().collect(),
    None => parts.record.first_reasons().iter().map(PartReason::reason).collect(),
  }
}

/// Whether the companions fell short for `reason`, by the partial report's completeness or, without one, by the record,
/// which keeps their first reason whatever the limits.
fn fell_short(parts: &ErrorParts, reason: &Reason) -> bool {
  match &parts.partial_report {
    Some(report) => fell_short_for(report.completeness(), reason),
    None => parts.record.first_reason(&Part::Companions).is_some(),
  }
}
