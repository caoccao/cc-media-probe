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
//! - **The refusals** of companions before a request can have come in the order of the checks beside those requests.
//! - **The counters** of the usage are those of the requests that the table lists. A probe that made one holds a
//!   partial report or observations, so an error with neither counts none. One of a kind of a newer version can say
//!   otherwise.

use super::ErrorKind;
use super::constants::ERROR_COMPANION_MESSAGE;
use super::parts::ErrorParts;
use crate::completeness::{
  COMPANION_LOOKUP_MESSAGE, Part, PartReason, Reason, fell_short_for, lookup_agrees, recorded_of_companions,
  refusals_in_order,
};
use crate::source::{LOOKUP_COUNTERS_MESSAGE, Requests, SourceEntry, lookup_counted};

/// The checks of what the error record says of companion lookup.
pub(super) fn check_lookup(parts: &ErrorParts) -> Result<(), &'static str> {
  let (own, given) = (own_reason(parts), given_reasons(parts));
  let ran = parts.record.charges_lookup() || !parts.usage.charges_no_lookup();
  let table = parts.sources();
  let requested = table.unwrap_or_default().iter().any(SourceEntry::was_requested);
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
  let requests = Requests::of(sources);
  if !own.is_none_or(|reason| requests.tell_of(reason)) {
    return Err(ERROR_COMPANION_MESSAGE);
  }
  let (recorded, mut unrequested) = refusals(parts);
  unrequested.extend(own.filter(|reason| !requests.can_give(reason)));
  if refusals_in_order(&recorded, unrequested.into_iter(), sources) {
    Ok(())
  } else {
    Err(COMPANION_LOOKUP_MESSAGE)
  }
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

/// The companions' reasons as they were recorded, and the causes for which companions were never requested. Without a
/// partial report the record tells both by the first reason of the companions alone, since no stream is known whose
/// header could.
fn refusals(parts: &ErrorParts) -> (Vec<&PartReason>, Vec<&Reason>) {
  if let Some(report) = &parts.partial_report {
    return (
      recorded_of_companions(report.completeness()),
      report.causes_of_the_unrequested(),
    );
  }
  let first = parts.record.first_reason(&Part::Companions);
  let unrequested = first.filter(|first| first.source_identifier().is_none());
  (
    first.into_iter().collect(),
    unrequested.map(PartReason::reason).into_iter().collect(),
  )
}
