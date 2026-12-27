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

//! The reasons of the streams' header states (`api.md` section 5.4), as the maintainer chose at the fourth review of
//! the third slice's first part, which read a stream whose header stopped on `bytes_read` beside no exhausted limit
//! and only `truncated_input` among the reasons of the headers, with no reason omitted. A header state that this
//! version knows and that holds a reason records a shortfall of the headers, which the report records against
//! `Part::Headers` with the stream, so:
//!
//! - **Its counter.** A limit that the reason names is among the record's exhausted limits, paired with the part that
//!   it stopped first, as the maintainer chose at the fifth review of that part.
//! - **Its record.** The reason is kept among the reasons of the headers with the stream, or is the record's first
//!   reason of the headers, or was counted among the omitted reasons, as a source entry's reason is
//!   (`crate::source::request_reasons_not_kept`).
//! - **Its companion.** A companion's reason says that the header lies in a companion that was not read, so the
//!   companions fell short for the same cause (`super::companions`).
//! - **Its order.** The reasons of the headers that name a stream follow its state (`header_reasons_follow`), as the
//!   review of revision 244 of plan Phase 4, task 8, asked, which read a parsed header beside a reason of its stream, a
//!   header that the report could not keep beside its codec details, and the limit that refused a header's fields
//!   before the reason that had ended its search.
//!
//! A state of a newer version is not checked, since only its version knows what its reason records.

use std::collections::HashSet;

use super::MediaReport;
use crate::Limit;
use crate::completeness::{HeaderState, Part, PartReason, Reason, STORAGE_LIMITS, stated_reasons_not_kept};
use crate::model::Stream;

/// What a reason of the headers says of the stream that it names.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Told {
  /// The header's own reason, which its state holds.
  Own,
  /// The limit that refused the fields of a header that already had a reason of its own.
  Refusal,
}

/// The reason of each stream's header state of this version, with the stream's index.
pub(super) fn header_reasons(streams: &[Stream]) -> impl Iterator<Item = (usize, &Reason)> {
  streams.iter().filter_map(|stream| {
    let status = stream.header_status();
    let known = !matches!(status.state(), HeaderState::Unrecognized(_));
    status.reason().filter(|_| known).map(|reason| (stream.index(), reason))
  })
}

/// Whether the header state of the stream does not say what ended the header, though it fell short: a state without a
/// reason or of a newer version, or a reason of one.
pub(super) fn leaves_its_end_open(stream: &Stream) -> bool {
  let status = stream.header_status();
  let is_newer = matches!(status.state(), HeaderState::Unrecognized(_));
  !status.is_final() && (is_newer || status.reason().is_none_or(Reason::is_newer))
}

/// Whether each limit that a header state's reason names stopped a part, so the record pairs it with the part that it
/// stopped first and holds it as exhausted (fifth review of the third slice's first part).
pub(super) fn header_reasons_stopped(report: &MediaReport) -> bool {
  let reasons = header_reasons(&report.streams).map(|(_, reason)| reason);
  report.completeness.record().limits_stopped(reasons)
}

/// The reasons of the header states that the completeness neither keeps nor gives as the first reason of the
/// headers, which it counts among the first reasons that it lacks.
pub(super) fn header_reasons_not_kept(report: &MediaReport) -> Vec<(usize, &Reason)> {
  stated_reasons_not_kept(
    &report.completeness,
    &Part::Headers,
    PartReason::stream,
    header_reasons(&report.streams),
  )
}

/// The streams whose header lost its fields to a limit of the storage or can have, for a reason beside that of its
/// state which the completeness does not give.
pub(super) fn lost_fields(report: &MediaReport) -> Vec<usize> {
  let completeness = &report.completeness;
  let given = completeness
    .reasons()
    .iter()
    .chain(completeness.record().first_reasons());
  let refusals: HashSet<usize> = given
    .filter(|reason| *reason.part() == Part::Headers)
    .filter_map(|reason| told(report, reason))
    .filter(|(_, told)| *told == Some(Told::Refusal))
    .map(|(stream, _)| stream)
    .collect();
  let can_be_lost = |stream: &&Stream| STORAGE_LIMITS.iter().any(|limit| refused(stream, Some(limit)));
  let lost = report.streams.iter().filter(can_be_lost).map(Stream::index);
  lost.filter(|stream| !refusals.contains(stream)).collect()
}

/// Whether the reasons of the headers follow the header states of the streams that they name (`api.md` section 5.4):
///
/// - a stream whose state is final has none, since its headers fell short of nothing;
/// - a state that holds a reason gives it first, so it is the record's first reason of the headers where that names the
///   stream, and it comes first, once, among the stream's reasons that the list keeps, in the order recorded;
/// - one reason more can follow, of a header cut short with fields read or malformed: the storage limit that refused
///   those fields, whose stream then holds nothing that its header alone gives. Where the state itself says that the
///   report could not keep them, there is none.
///
/// A reason that names no stream is of the headers as a whole. A state or a reason of a newer version is not checked,
/// and neither is a stream whose state holds no reason, whose turn never came or whose header is compressed.
pub(super) fn header_reasons_follow(report: &MediaReport) -> bool {
  let completeness = &report.completeness;
  let first = completeness.record().first_reason(&Part::Headers);
  if !first
    .and_then(|first| told(report, first))
    .is_none_or(|(_, told)| told == Some(Told::Own))
  {
    return false;
  }
  let mut last: Vec<Option<Told>> = vec![None; report.streams.len()];
  let kept = completeness
    .reasons()
    .iter()
    .filter(|reason| *reason.part() == Part::Headers);
  // A first reason that was not kept is the one of its header all the same, whatever source it names.
  let lacking = first.filter(|first| {
    !kept
      .clone()
      .next()
      .is_some_and(|kept| kept.same_apart_from_detail(first))
  });
  let of_the_first = lacking.and_then(|first| told(report, first));
  if let Some((stream, told)) = of_the_first
    && let Some(last) = last.get_mut(stream)
  {
    *last = told;
  }
  kept.filter_map(|reason| told(report, reason)).all(|(stream, told)| {
    last.get_mut(stream).is_some_and(|last| match (*last, told) {
      (None, Some(_)) | (Some(Told::Own), Some(Told::Refusal)) => {
        *last = told;
        true
      }
      _ => false,
    })
  })
}

/// The stream that `reason`, one of the headers, names, with what it says of it, `None` where that contradicts the
/// stream's header state; and nothing where the reason is not checked.
fn told(report: &MediaReport, reason: &PartReason) -> Option<(usize, Option<Told>)> {
  let stream = report.streams.get(reason.stream()?)?;
  let (status, reason) = (stream.header_status(), reason.reason());
  if matches!(status.state(), HeaderState::Unrecognized(_)) || reason.is_newer() {
    return None;
  }
  if status.is_final() {
    return Some((stream.index(), None));
  }
  let own = status.reason().filter(|own| !own.is_newer())?;
  let told = if reason.same_apart_from_detail(own) {
    Some(Told::Own)
  } else {
    refused(stream, reason.exhausted_limit()).then_some(Told::Refusal)
  };
  Some((stream.index(), told))
}

/// Whether `limit` can have refused the fields of the stream's header, whose state gives another reason: a storage
/// limit, beside a header that gave fields and a stream that holds none of them.
fn refused(stream: &Stream, limit: Option<&Limit>) -> bool {
  let gave_fields = matches!(
    stream.header_status().state(),
    HeaderState::PartiallyParsedForLackOfBytes | HeaderState::Malformed
  );
  limit.is_some_and(|limit| STORAGE_LIMITS.contains(limit))
    && gave_fields
    && !stream.lost_its_header()
    && !stream.holds_its_header()
}
