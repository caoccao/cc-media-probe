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

//! The fewest reasons that a completeness, or the report that holds it, says were omitted (`json-output.md` section
//! 7.2; `api.md` section 5.3). Whatever it says fell short has a reason, which is kept in `reasons`, is the first of
//! its part, or was counted in `omitted_reasons`. So the count is at least the number of the reasons that give all of
//! the following and are neither kept nor first, each counted once however many of them it gives, as the review of plan
//! revision 282 asked, which read one omitted reason stand for a program's missing map and for a limit that had stopped
//! the timing, two reasons of two parts.
//!
//! **On their own,** since no two of them are one reason:
//!
//! - **The first reasons** that `reasons` lacks or changes (sixteenth review).
//! - **The stated reasons,** which a report's source entries and header states hold (third and fourth reviews of the
//!   third slice's first part; `stated_reasons_not_kept`).
//! - **The causes of companions that were never requested,** one reason for each, which names no source, as the review
//!   of plan revision 283 asked, which read a header's `companion_limited` without the one that the companions had for
//!   the same refusal (`unrequested_not_given`).
//! - **The pairs of the record.** Each limit stopped the part that the record pairs it with, so a reason of that part
//!   names it, as the review of plan revision 271 asked, which read a limit that had stopped discovery beside the
//!   input's end as discovery's only reason. Two pairs have two limits, but a stated reason can be a pair's.
//!
//! **Shared,** since each says only what its reason may be, so that a pair's reason can be it too, and one more reason
//! several of them (`shared_reasons`):
//!
//! - **The stream limit,** which refuses a stream's declaration and nothing else: a reason of discovery without a
//!   stream names it, whatever part the record pairs it with (the review of plan revision 282, which read it beside a
//!   reason of a newer kind of one stream, and paired with a part of a newer version beside complete discovery).
//! - **An omitted reference:** a reason `limit_exhausted` of a part that finds references names a limit of the storage
//!   (nineteenth review). Where the report says that it is that of a companion which was never requested, the part is
//!   the companions, and the reason names no source (the review of plan revision 285, which read discovery's reason
//!   stand for it).
//! - **An omitted declaration:** a reason `limit_exhausted` of discovery without a stream names a limit of the storage
//!   or the stream limit (fourth review of the third slice's first part; the review of plan revision 281).
//! - **A program whose map was not read in full:** a reason of discovery without a stream (the review of plan revision
//!   281).
//! - **An expected companion that was refused before its request:** a reason `companion_limited` of the companions,
//!   whose limit the reference does not tell. No reason of another item in this list can be it, but it can be a pair's,
//!   which then is no omitted reference's.
//!
//! The last and the companion's reference are the companions' alone (`reasons_of_companions`).

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use super::constants::{BEFORE_REQUEST_LIMITS, LOOKUP_OFF, STORAGE_LIMITS};
use super::reason::Cause;
use super::{CompanionStatus, Completeness, Part, PartReason, Reason, ReasonKind};
use crate::Limit;
use crate::utilities::widen;

/// A reason that a record states, with its part.
type StatedReason<'report> = (&'report Part, &'report Reason);

/// What the records that a report holds, or a status of its completeness, say fell short for a reason that the
/// completeness neither keeps nor gives first.
#[derive(Default)]
pub(crate) struct Stated<'report> {
  /// The reasons that they state, each its own.
  pub(crate) reasons: Vec<StatedReason<'report>>,
  /// Whether a program can hold streams that the report lacks.
  pub(crate) lacks_streams: bool,
  /// Whether an expected companion was refused before its request by a limit that nothing names: neither a reason that
  /// is given nor one of `reasons`.
  pub(crate) refuses_a_companion: bool,
  /// Whether the external reference of a companion that was never requested is among those that were not kept.
  pub(crate) omits_a_companion: bool,
}

/// The fewest reasons that the completeness says were omitted, or that the report which holds it does.
pub(crate) fn omitted_at_least(completeness: &Completeness, stated: &Stated<'_>) -> u64 {
  let unnamed = stops_not_named(completeness, &stated.reasons);
  let alone = first_reasons_lacking(completeness)
    .count()
    .saturating_add(stated.reasons.len())
    .saturating_add(unnamed.len());
  widen(alone).saturating_add(shared_reasons(completeness, stated, &unnamed))
}

/// The record's first reasons that the kept reasons lack or change: those that do not lead their part's.
pub(super) fn first_reasons_lacking(completeness: &Completeness) -> impl Iterator<Item = &PartReason> {
  let mut first_kept: HashMap<&Part, &PartReason> = HashMap::with_capacity(completeness.reasons().len());
  for kept in completeness.reasons() {
    first_kept.entry(kept.part()).or_insert(kept);
  }
  completeness.record().first_reasons().iter().filter(move |first| {
    !first_kept
      .get(first.part())
      .is_some_and(|kept| kept.same_apart_from_detail(first))
  })
}

/// The kept reasons and the first ones, all that the completeness gives.
pub(super) fn given(completeness: &Completeness) -> impl Iterator<Item = &PartReason> {
  completeness
    .reasons()
    .iter()
    .chain(completeness.record().first_reasons())
}

/// The record's pairs of a limit and the part that it stopped first whose part has no reason that names the limit,
/// neither given nor `stated`. A limit and a part of a newer version are held to it too, as a limit that a reason names
/// is held to its pair, while a reason of a newer kind can stand for any limit that stopped its part, since only its
/// version knows. The limit of a header's `companion_limited` stopped the companions and never the headers (`api.md`
/// section 5.4), so that reason names no pair of the headers. The pair of the stream limit with discovery is left to
/// `shared_reasons`, which holds its reason to more. The reasons are looked up in an index, so the check stays linear.
fn stops_not_named<'report>(
  completeness: &'report Completeness,
  stated: &[StatedReason<'report>],
) -> Vec<(&'report Limit, &'report Part)> {
  let reasons = || {
    given(completeness)
      .map(|reason| (reason.part(), reason.reason()))
      .chain(stated.iter().copied())
  };
  let named: HashSet<(&Limit, &Part)> = reasons()
    .filter(|(part, reason)| **part != Part::Headers || !matches!(reason.kind(), ReasonKind::CompanionLimited))
    .filter_map(|(part, reason)| reason.named_limit().map(|limit| (limit, part)))
    .collect();
  let of_a_newer_kind: HashSet<&Part> = reasons()
    .filter(|(_, reason)| reason.is_of_a_newer_kind())
    .map(|(part, _)| part)
    .collect();
  completeness
    .record()
    .stops()
    .filter(|stop| *stop != (&Limit::Streams, &Part::Discovery))
    .filter(|stop| !named.contains(stop) && !of_a_newer_kind.contains(stop.1))
    .collect()
}

/// The fewest reasons more that give what the given reasons and those of the pairs `unnamed` leave open of the stream
/// limit, an omitted reference, an omitted declaration, a program's map and an expected companion refused before its
/// request.
///
/// The stream limit and a reference need two reasons, since a reference's names a limit of the storage. Either can give
/// a declaration and a program too: the stream limit's is of discovery and names no stream, and so can a reference's.
/// Without either, one reason of discovery that names the storage gives both.
///
/// A refused companion shares with none of them, and neither does the reference of a companion that was never
/// requested, which a reason of the companions alone gives (`reasons_of_companions`). The refused companion's reason
/// and any other reference's can each be the one of the same pair of the companions, which gives one of the two: the
/// companion, since a reason more for the reference can give a declaration and a program as well, and one more for the
/// companion nothing else.
fn shared_reasons(completeness: &Completeness, stated: &Stated<'_>, unnamed: &[(&Limit, &Part)]) -> u64 {
  let record = completeness.record();
  let is_given = |is_meant: &dyn Fn(&PartReason) -> bool| given(completeness).any(is_meant);
  let pairs =
    |can_be: &dyn Fn(&Limit, &Part) -> bool| unnamed.iter().filter(|(limit, part)| can_be(limit, part)).count();
  let refusals = pairs(&refuses_companions);
  let taken = stated.refuses_a_companion && refusals > 0 && refusals == pairs(&keeps_companions);
  let stream_limit = record.exhausted(&Limit::Streams) && !is_given(&tells_of_the_stream_limit);
  let reference = record.omitted_references() > 0
    && !stated.omits_a_companion
    && !is_given(&|reason| reason.part().finds_references() && reason.reason().exhausted_limit().is_some_and(stores))
    && pairs(&|limit, part| part.finds_references() && stores(limit)) <= usize::from(taken);
  let of_the_companion = reasons_of_companions(completeness, stated, refusals, pairs(&keeps_companions));
  if stream_limit || reference {
    return of_the_companion
      .saturating_add(u64::from(stream_limit))
      .saturating_add(u64::from(reference));
  }
  let declaration = record.omitted_declarations() > 0
    && !is_given(&tells_of_a_refused_declaration)
    && pairs(&|limit, part| *part == Part::Discovery && stores(limit)) == 0;
  let program = stated.lacks_streams
    && !is_given(&PartReason::tells_of_missing_streams)
    && pairs(&|_, part| *part == Part::Discovery) == 0;
  of_the_companion.saturating_add(u64::from(declaration || program))
}

/// The fewest reasons more that give what is left open of the companions alone: the refusal of one before its request,
/// and the reference of one that was never requested. They are two reasons, of two kinds. The `refusals` are the pairs
/// whose reason can be the first, and the `keeping` those among them whose reason can be the second instead, of which
/// it takes one, since no other pair can give it.
fn reasons_of_companions(completeness: &Completeness, stated: &Stated<'_>, refusals: usize, keeping: usize) -> u64 {
  let reference = stated.omits_a_companion && !given(completeness).any(tells_of_an_omitted_companion);
  let left = refusals.saturating_sub(usize::from(reference && keeping > 0));
  let refusal = stated.refuses_a_companion && left == 0;
  u64::from(refusal).saturating_add(u64::from(reference && keeping == 0))
}

/// Whether the pair's reason can be that of a companion refused before its request.
fn refuses_companions(limit: &Limit, part: &Part) -> bool {
  *part == Part::Companions && refuses_before_a_request(limit)
}

/// Whether the pair's reason can be that of a companion's reference that was not kept.
fn keeps_companions(limit: &Limit, part: &Part) -> bool {
  *part == Part::Companions && stores(limit)
}

/// Whether the reason can be the one of the reference of a companion that was never requested, which was not kept: of
/// the companions, naming a limit of the storage, and neither a source, since no request was made, nor a stream, since
/// the reference is the whole file's (`api.md` sections 6.12 and 13).
fn tells_of_an_omitted_companion(reason: &PartReason) -> bool {
  *reason.part() == Part::Companions
    && reason.source_identifier().is_none()
    && reason.stream().is_none()
    && reason.reason().exhausted_limit().is_some_and(stores)
}

/// Whether the reason can be the one of an omitted declaration: of discovery without a stream, naming the stream limit
/// or one of the storage, or of a newer kind, as for the stream limit alone, which refuses nothing but a declaration.
fn tells_of_a_refused_declaration(reason: &PartReason) -> bool {
  let cause = reason.reason();
  let refuses = |limit: &Limit| stores(limit) || *limit == Limit::Streams;
  reason.tells_of_missing_streams() && (cause.exhausted_limit().is_some_and(refuses) || cause.is_of_a_newer_kind())
}

/// Whether the reason can be the one of the stream limit: of discovery without a stream, naming the limit or of a newer
/// kind, which can stand for any limit, but never of a stream that the report holds (the review of plan revision 282).
fn tells_of_the_stream_limit(reason: &PartReason) -> bool {
  let cause = reason.reason();
  reason.tells_of_missing_streams() && (cause.named_limit() == Some(&Limit::Streams) || cause.is_of_a_newer_kind())
}

/// Whether the limit can keep an item from being stored: one of the storage, or one of a newer version, which only its
/// version knows (`LimitRecord`).
fn stores(limit: &Limit) -> bool {
  STORAGE_LIMITS.contains(limit) || limit.is_newer()
}

/// Whether the limit can refuse a companion before its request (`api.md` section 13), or is one of a newer version.
fn refuses_before_a_request(limit: &Limit) -> bool {
  BEFORE_REQUEST_LIMITS.contains(limit) || limit.is_newer()
}

/// Whether a limit that stopped a part, as every limit that a reason names did, can have refused a companion before its
/// request.
pub(crate) fn can_have_refused_a_companion(completeness: &Completeness) -> bool {
  completeness
    .record()
    .stops()
    .any(|(limit, _)| refuses_before_a_request(limit))
}

/// The given reasons of companions that were never requested: those of the companions that name no source.
pub(crate) fn of_the_unrequested(completeness: &Completeness) -> impl Iterator<Item = &Reason> {
  given(completeness)
    .filter(|reason| *reason.part() == Part::Companions && reason.source_identifier().is_none())
    .map(PartReason::reason)
}

/// The given reasons of headers whose companions were never requested: those of a companion's kind that name no source.
/// They tell it whatever the state of their stream holds, which can be one without a reason or of a newer version, as
/// the review of plan revision 287 asked, which read such a reason beside no companion that had it.
pub(crate) fn headers_of_the_unrequested(completeness: &Completeness) -> impl Iterator<Item = &Reason> {
  given(completeness)
    .filter(|reason| *reason.part() == Part::Headers && reason.source_identifier().is_none())
    .map(PartReason::reason)
    .filter(|reason| reason.is_a_companions())
}

/// The reasons that the companions have by what the completeness alone says, and that it neither keeps nor gives first:
/// those of the given reasons of the headers, whose companions have the same (`api.md` section 5.4), of each request
/// and of each cause without one once, and that of lookup which was off.
pub(super) fn companions_not_given(completeness: &Completeness) -> Vec<StatedReason<'_>> {
  let unrequested = headers_of_the_unrequested(completeness).chain(lookup_off(completeness));
  let mut lacking = unrequested_not_given(completeness, unrequested);
  let mut seen = HashSet::new();
  let of_a_request = given(completeness)
    .filter(|reason| *reason.part() == Part::Headers && reason.reason().is_a_requests())
    .filter_map(|reason| reason.source_identifier().map(|source| (source, reason.reason())))
    .filter(|(source, reason)| seen.insert((*source, reason.stated_cause())));
  lacking.append(&mut stated_reasons_not_kept(
    completeness,
    &Part::Companions,
    PartReason::source_identifier,
    of_a_request,
  ));
  lacking
}

/// The `causes` for which companions were never requested, each once, that no given reason of theirs states. Such
/// companions have no source that would tell their reasons apart, so all of one cause share a reason, and two causes
/// never do (`api.md` sections 5.3 and 13; the review of plan revision 283).
pub(crate) fn unrequested_not_given<'report>(
  completeness: &Completeness,
  causes: impl Iterator<Item = &'report Reason>,
) -> Vec<StatedReason<'report>> {
  let given: HashSet<Cause<'_>> = of_the_unrequested(completeness).map(Reason::stated_cause).collect();
  let mut seen = HashSet::new();
  causes
    .filter(|cause| !given.contains(&cause.stated_cause()) && seen.insert(cause.stated_cause()))
    .map(|cause| (&Part::Companions, cause))
    .collect()
}

/// Whether a given reason of the companions that names no source is of `kind`, or of a newer kind, which can stand for
/// the cause of a companion that a status or a reference, and no header, says was never requested.
pub(crate) fn stands_for_an_unrequested(completeness: &Completeness, kind: &ReasonKind) -> bool {
  of_the_unrequested(completeness).any(|reason| reason.kind() == kind || reason.is_of_a_newer_kind())
}

/// The cause that the status of the companions states by itself, where no reason given can be it: lookup that was off.
pub(crate) fn lookup_off(completeness: &Completeness) -> Option<&'static Reason> {
  let off = matches!(completeness.companions(), CompanionStatus::NotEnabled);
  (off && !stands_for_an_unrequested(completeness, LOOKUP_OFF.kind())).then_some(&LOOKUP_OFF)
}

/// The reasons that a report's records state, each with the key of the record that keeps it, that are neither among the
/// kept reasons of `part` with that key nor the record's first reason of `part`, so that each can only have been
/// counted among the omitted reasons: the reasons of the source entries by their source (third review of the third
/// slice's first part) and of the header states by their stream (fourth review). The first reason that the kept reasons
/// lack is counted among the first reasons, so it counts once.
pub(crate) fn stated_reasons_not_kept<'reason, Key: Eq + Hash>(
  completeness: &Completeness,
  part: &'reason Part,
  key: impl Fn(&PartReason) -> Option<Key>,
  stated: impl Iterator<Item = (Key, &'reason Reason)>,
) -> Vec<(&'reason Part, &'reason Reason)> {
  let first = completeness.record().first_reason(part);
  let mut kept_by_key: HashMap<Key, Vec<&Reason>> = HashMap::new();
  for reason in completeness.reasons().iter().filter(|reason| reason.part() == part) {
    if let Some(found) = key(reason) {
      kept_by_key.entry(found).or_default().push(reason.reason());
    }
  }
  stated
    .filter(|(found, own)| {
      let given_first =
        first.is_some_and(|first| key(first).as_ref() == Some(found) && first.reason().same_apart_from_detail(own));
      let kept_too = kept_by_key
        .get(found)
        .is_some_and(|reasons| reasons.iter().any(|reason| reason.same_apart_from_detail(own)));
      !given_first && !kept_too
    })
    .map(|(_, own)| (part, own))
    .collect()
}
