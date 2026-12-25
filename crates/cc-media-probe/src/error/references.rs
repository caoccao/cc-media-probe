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
//! What an error record names exists in it (`api.md` sections 10.1 and 10.2; `json-output.md` section 10). The
//! error's source names an entry of the source table that its record holds, its partial report's or its
//! observations', as the review of the third slice's first part asked; a record without either names only the
//! primary input, since only a probe that reached its prober requests a companion, and then holds one of the two.
//!
//! The second review of that part read first reasons that named the source 9 and the stream 9 beside observations
//! of the primary input alone, and a source failure of an AVI file with a Matroska partial report, so:
//!
//! - **The first reasons** of a record without a partial report name no stream, since no stream is known before an
//!   inventory, and name only sources of its table. A partial report checks its own, which are the record's.
//! - **The format** of a partial report is the error's, when both are of this version.
//! - **The counters.** A candidate's reason and the reason of an entry of the observations that name a limit find it
//!   among the record's exhausted limits, as the error's own reason does, and, as the maintainer chose at the fifth
//!   review of that part, paired with the part that it stopped first.
//!
//! Its third review read a Matroska partial report beside no format, a source failure that named a request that a
//! resolver declined, an entry not found beside the reason of a decline, and usage that counted fewer bytes than the
//! partial report beside it, so:
//!
//! - **The format.** A partial report says that detection found the format, so a known kind names it (section 5.1).
//! - **The failed source.** A source failure's entry has the outcome `failed`, or one of a newer version.
//! - **The requests.** A first reason that names a request is the reason of the observed entry that it names
//!   (`crate::source::requests_agree`); a partial report checks its own.
//! - **The bytes.** Every source charges the one budget (plan section 7.5), so the error's bytes read are at least
//!   its partial report's and at least what its observed entries read.
//!
//! Its fourth review read a source failure whose observations held a companion not found beside no first reason, so
//! an observed companion that was not opened, not found, declined or refused by a limit, needs the first reason of
//! the companions, which the record keeps whatever the limits (sections 5.3 and 6.15).
//!
//! The review of plan revision 286 read an attempted identity of another source than the error's, which the form
//! refuses, since the error keeps none of its own (`ErrorParts::attempted_identity`). What the record says of companion
//! lookup is `super::lookup`'s.
//!
//! The second review of plan Phase 3, task 6, read a report of AVI with the toy format's details, so observed format
//! details of a known kind are of the error's format, as a report's are of its own, and need one; a kind of a newer
//! version is not checked.

use std::collections::HashSet;

use super::constants::{
  ERROR_REFERENCES_MESSAGE, ERROR_USAGE_MESSAGE, FAILED_SOURCE_MESSAGE, OBSERVED_REFUSAL_MESSAGE,
  OBSERVED_STREAM_MESSAGE,
};
use super::parts::ErrorParts;
use super::{CandidateCheck, ErrorKind, Observations};
use crate::Format;
use crate::completeness::{Part, PartReason};
use crate::source::{
  REQUEST_REASON_MESSAGE, SourceEntry, SourceIdentifier, SourceOutcome, UNKNOWN_SOURCE_MESSAGE, bytes_read_within,
  requests_agree,
};

/// The checks of what the error record names.
pub(super) fn check_references(parts: &ErrorParts) -> Result<(), &'static str> {
  let table = parts.sources();
  let identifiers: HashSet<SourceIdentifier> = table.map_or_else(
    || HashSet::from([SourceIdentifier::primary()]),
    |sources| sources.iter().map(SourceEntry::identifier).collect(),
  );
  // A partial report checks its own first reasons, which are the record's.
  let first_reasons = if parts.partial_report.is_some() {
    &[]
  } else {
    parts.record.first_reasons()
  };
  if first_reasons.iter().any(|first| first.stream().is_some()) {
    return Err(OBSERVED_STREAM_MESSAGE);
  }
  let named = first_reasons
    .iter()
    .filter_map(PartReason::source_identifier)
    .chain(parts.source_identifier)
    .all(|source| identifiers.contains(&source));
  if !named {
    return Err(UNKNOWN_SOURCE_MESSAGE);
  }
  let table = table.unwrap_or_default();
  if !failed_source_failed(parts, table) {
    return Err(FAILED_SOURCE_MESSAGE);
  }
  if !formats_agree(parts) || !limits_stopped(parts) {
    return Err(ERROR_REFERENCES_MESSAGE);
  }
  if !observed_details_fit(parts) {
    return Err(crate::details::DETAILS_FORMAT_MESSAGE);
  }
  let observed = parts.observations.as_ref().map(Observations::sources);
  if !observed.is_none_or(|sources| requests_agree(sources, first_reasons)) {
    return Err(REQUEST_REASON_MESSAGE);
  }
  let refused = observed.is_some_and(|sources| sources.iter().any(SourceEntry::was_refused));
  if refused && parts.record.first_reason(&Part::Companions).is_none() {
    return Err(OBSERVED_REFUSAL_MESSAGE);
  }
  let bytes_read = parts.usage.bytes_read();
  let bytes_counted = parts
    .partial_report
    .as_ref()
    .is_none_or(|report| report.usage().bytes_read() <= bytes_read)
    && observed.is_none_or(|sources| bytes_read_within(sources, bytes_read));
  if bytes_counted {
    Ok(())
  } else {
    Err(ERROR_USAGE_MESSAGE)
  }
}

/// Whether the entry of a source failure's source has the outcome `failed`, or one of a newer version.
fn failed_source_failed(parts: &ErrorParts, table: &[SourceEntry]) -> bool {
  let failure = matches!(parts.kind, ErrorKind::SourceFailed);
  parts.source_identifier.filter(|_| failure).is_none_or(|source| {
    table
      .iter()
      .filter(|entry| entry.identifier() == source)
      .all(|entry| matches!(entry.outcome(), SourceOutcome::Failed | SourceOutcome::Unrecognized(_)))
  })
}

/// Whether the observations' format details are of a kind that the error's format has.
fn observed_details_fit(parts: &ErrorParts) -> bool {
  matches!(parts.kind, ErrorKind::Unrecognized(_))
    || parts
      .observations
      .as_ref()
      .and_then(Observations::format_details)
      .is_none_or(|details| details.fits(parts.format.as_ref()))
}

/// Whether a partial report stands beside the error's format, and is of it when both are of this version.
fn formats_agree(parts: &ErrorParts) -> bool {
  match (&parts.format, &parts.partial_report) {
    (Some(format), Some(report)) => {
      matches!(format, Format::Unrecognized(_))
        || matches!(report.format(), Format::Unrecognized(_))
        || format == report.format()
    }
    (None, Some(_)) => matches!(parts.kind, ErrorKind::Unrecognized(_)),
    _ => true,
  }
}

/// Whether each limit that a candidate's reason or an observed entry's reason names stopped a part, so the record pairs
/// it with the part that it stopped first and holds it as exhausted (fifth review of the third slice's first part).
/// The error's own reason is checked with the error's description.
fn limits_stopped(parts: &ErrorParts) -> bool {
  let observed = parts.observations.as_ref().map_or_default(Observations::sources);
  let reasons = parts
    .candidates
    .iter()
    .filter_map(CandidateCheck::reason)
    .chain(observed.iter().filter_map(SourceEntry::reason));
  parts.record.limits_stopped(reasons)
}
