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
//!   third slice's first part; `stated_reasons_not_kept`), and those that its typed details tell discovery to have (the
//!   review of plan revision 309).
//! - **The causes of companions that were never requested,** one reason for each, which names no source, as the review
//!   of plan revision 283 asked, which read a header's `companion_limited` without the one that the companions had for
//!   the same refusal (`unrequested_not_given`).
//! - **The pairs of the record.** Each limit stopped the part that the record pairs it with, so a reason of that part
//!   names it, as the review of plan revision 271 asked, which read a limit that had stopped discovery beside the
//!   input's end as discovery's only reason. It names it ahead of every reason of another part that does, so where the
//!   given and the stated ones came too late, one more was counted, one for each such limit (`Stated::counted`;
//!   the review of plan revision 295, which read one stand for two limits). Two pairs have two limits, but a stated
//!   reason can be a pair's. A limit of companion lookup stopped the companions, so where a part of a newer
//!   version has its pair, a reason of theirs names it all the same.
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
//!   stand for it). Where only another part can have found it, a reason of the companions is not it (that of revision
//!   293).
//! - **An omitted declaration:** a reason `limit_exhausted` of discovery without a stream names a limit of the storage
//!   or the stream limit (fourth review of the third slice's first part; the review of plan revision 281).
//! - **A program whose map was not read in full:** a reason of discovery without a stream (the review of plan revision
//!   281).
//! - **What a format's details lack:** a reason of discovery for each stream of which they do, which names it, and one
//!   without a stream for what else is missing (`Lacking`; the review of plan revision 309, which read one omitted
//!   reason stand for the identities of several streams and one of the headers for them all). A pair's reason can be
//!   one of these. Where damage alone can have kept something and a limit of the storage alone something else, those
//!   are two reasons, and the latter is that of a reference and of a declaration too (that of revision 310, which read
//!   one omitted reason stand for a header's version and for a link). A limit that is none of the storage refuses no
//!   field of a stream alone, so its reason is never one of a stream's (that of revision 311, which read the nesting
//!   depth stand for the identity of a track).
//!
//! A stated reason of discovery is one of its reasons as a given one is, so it gives all of these that it can be: the
//! review of plan revision 311 found a report of a probe refused whose track was cut by the limit that had refused a
//! reference, for which the count asked twice.
//!
//! An expected companion that was refused before its request has a stated reason, a `companion_limited` of the
//! companions, whose limit its reference does not tell. So the report tries each limit that can have refused it
//! (`can_have_refused`), and counts the reason that names that one.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use super::constants::{BEFORE_REQUEST_LIMITS, LOOKUP_OFF, STORAGE_LIMITS};
use super::order::Counted;
use super::reason::Cause;
use super::{CompanionStatus, Completeness, LimitRecord, Part, PartReason, Reason, ReasonKind};
use crate::Limit;
use crate::constants::COMPANION_LIMITS;
use crate::source::SourceIdentifier;
use crate::utilities::widen;

/// A reason that a record of the report states, or one that the completeness gives, by what a `PartReason` holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StatedReason<'report> {
  pub(crate) part: &'report Part,
  pub(crate) stream: Option<usize>,
  pub(crate) source: Option<SourceIdentifier>,
  pub(crate) reason: &'report Reason,
}

impl<'report> StatedReason<'report> {
  /// One of `part` that names neither a stream nor a source.
  pub(crate) fn new(part: &'report Part, reason: &'report Reason) -> Self {
    let (stream, source) = (None, None);
    StatedReason {
      part,
      stream,
      source,
      reason,
    }
  }

  /// One that the completeness gives.
  pub(crate) fn given(given: &'report PartReason) -> Self {
    StatedReason {
      stream: given.stream(),
      source: given.source_identifier(),
      ..StatedReason::new(given.part(), given.reason())
    }
  }

  /// Whether it says that streams may be missing from the report: one of discovery that names no stream (`api.md`
  /// section 5.3).
  fn tells_of_missing_streams(&self) -> bool {
    *self.part == Part::Discovery && self.stream.is_none()
  }

  /// Whether the reason can be the one of an external reference that was not kept: of a part that finds references,
  /// naming a limit of the storage. One of the companions that names a source tells what lies in it, and never of a
  /// reference.
  pub(crate) fn tells_of_a_reference(&self) -> bool {
    let is_of_a_source = *self.part == Part::Companions && self.source.is_some();
    self.part.finds_references() && !is_of_a_source && self.reason.exhausted_limit().is_some_and(stores)
  }

  /// Whether the reason can be the one of the reference of a companion that was never requested, which was not kept: of
  /// the companions, naming a limit of the storage, and neither a source, since no request was made, nor a stream,
  /// since the reference is the whole file's (`api.md` sections 6.12 and 13).
  fn tells_of_an_omitted_companion(&self) -> bool {
    *self.part == Part::Companions
      && self.source.is_none()
      && self.stream.is_none()
      && self.reason.exhausted_limit().is_some_and(stores)
  }

  /// Whether the reason can be the one of an omitted declaration: of discovery without a stream, naming the stream
  /// limit or one of the storage, or of a newer kind, as for the stream limit alone, which refuses nothing but a
  /// declaration.
  fn tells_of_a_refused_declaration(&self) -> bool {
    let refuses = |limit: &Limit| stores(limit) || *limit == Limit::Streams;
    let can_be = self.reason.exhausted_limit().is_some_and(refuses) || self.reason.is_of_a_newer_kind();
    self.tells_of_missing_streams() && can_be
  }

  /// Whether the reason can be the one of the stream limit: of discovery without a stream, naming the limit or of a
  /// newer kind, which can stand for any limit, but never of a stream that the report holds (the review of plan
  /// revision 282).
  fn tells_of_the_stream_limit(&self) -> bool {
    let can_be = self.reason.named_limit() == Some(&Limit::Streams) || self.reason.is_of_a_newer_kind();
    self.tells_of_missing_streams() && can_be
  }
}

/// The part that found an external reference which was not kept, as far as the report tells it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Finder {
  /// Any that finds references.
  #[default]
  Any,
  /// The companions, for one that was never requested.
  Companions,
  /// Another than the companions.
  Another,
}

impl Finder {
  /// Whether the part can have found it, where it finds references.
  fn can_be(self, part: &Part) -> bool {
    part.finds_references()
      && match self {
        Finder::Any => true,
        Finder::Companions => *part == Part::Companions,
        Finder::Another => *part != Part::Companions,
      }
  }
}

/// What the typed details of a report say that discovery lacks for a reason that the completeness neither keeps nor
/// gives first, and whose cause they leave open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lacking {
  /// The streams that lack an identity, each for a reason that names it: damage or a limit of the storage.
  pub(crate) streams: usize,
  /// Those that store one with a value that it cannot have, each for a reason of damage which names it.
  pub(crate) damaged: usize,
  /// Those whose protection an unread structure left open, each for a reason of that kind which names it.
  pub(crate) unread: usize,
  /// What else is missing, each for a reason that names no stream.
  pub(crate) beyond: Vec<Missing>,
}

/// What kept something from a report, as far as what is missing tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Missing {
  /// Damage alone.
  ByDamage,
  /// A limit of the storage alone.
  ByStorage,
  /// Either of these.
  ByEither,
  /// Whatever takes a part of the input.
  Open,
}

/// What the records that a report holds, or a status of its completeness, say fell short for a reason that the
/// completeness neither keeps nor gives first.
#[derive(Default)]
pub(crate) struct Stated<'report> {
  /// The reasons that they state, each its own.
  pub(crate) reasons: Vec<StatedReason<'report>>,
  /// Whether a program can hold streams that the report lacks.
  pub(crate) lacks_streams: bool,
  /// The reasons more that the order of everything needs (`super::order`): of the pairs of the record whose limit had
  /// stopped their part ahead of every reason that is given or stated, and of headers.
  pub(crate) counted: Counted<'report>,
  /// The part that found one of the external references that were not kept.
  pub(crate) finder: Finder,
  /// What the report's details lack.
  pub(crate) lacking: Lacking,
}

/// The fewest reasons that the completeness says were omitted, or that the report which holds it does.
pub(crate) fn omitted_at_least<'report>(completeness: &'report Completeness, stated: &Stated<'report>) -> u64 {
  let mut unnamed = stops_not_named(completeness, stated);
  // A limit of the storage can have refused one field of a stream alone. Any other one that stopped discovery ended the
  // walk, so it has a reason of the whole of discovery, whatever entry it cut short too.
  let can_be_of_a_stream = |(limit, part): &(&Limit, &Part)| **part == Part::Discovery && stores(limit);
  let of_discovery = unnamed.iter().filter(|stop| can_be_of_a_stream(stop)).count();
  let of_streams = stated.lacking.streams.saturating_sub(of_discovery);
  let alone = first_reasons_lacking(completeness.record(), completeness.reasons())
    .count()
    .saturating_add(stated.reasons.len())
    .saturating_add(unnamed.len())
    .saturating_add(of_streams)
    .saturating_add(stated.lacking.damaged)
    .saturating_add(stated.lacking.unread);
  let alone = widen(alone).saturating_add(stated.counted.headers);
  if stated.lacking.streams >= of_discovery {
    // Each of those pairs has the reason of a stream, which no more than one of them can be.
    unnamed.retain(|stop| !can_be_of_a_stream(stop));
  }
  alone.saturating_add(shared_reasons(completeness, stated, &unnamed))
}

/// The record's first reasons that the kept reasons lack or change: those that do not lead their part's.
pub(super) fn first_reasons_lacking<'record>(
  record: &'record LimitRecord,
  reasons: &[PartReason],
) -> impl Iterator<Item = &'record PartReason> {
  let mut first_kept: HashMap<&Part, &PartReason> = HashMap::with_capacity(reasons.len());
  for kept in reasons {
    first_kept.entry(kept.part()).or_insert(kept);
  }
  record.first_reasons().iter().filter(move |first| {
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

/// The reasons that the completeness gives and those that the report's records state.
fn told<'report>(
  completeness: &'report Completeness,
  stated: &Stated<'report>,
) -> impl Iterator<Item = StatedReason<'report>> {
  let given = given(completeness).map(StatedReason::given);
  given.chain(stated.reasons.iter().copied())
}

/// The record's pairs of a limit and the part that it stopped first whose part has no reason that names the limit,
/// neither given nor stated, or needs one more ahead of those. A limit and a part of a newer version are held to it
/// too, as a limit that a reason names is held to its pair, while a reason of a newer kind can stand for any limit that
/// stopped its part, since only its version knows, unless it was recorded too late for it. The limit of a header's
/// `companion_limited` stopped the companions and never the headers (`api.md` section 5.4), so that reason names no
/// pair of the headers. The pair of the stream limit with discovery is left to `shared_reasons`, which holds its reason
/// to more. The reasons are looked up in an index, so the check stays linear.
fn stops_not_named<'report>(
  completeness: &'report Completeness,
  stated: &Stated<'report>,
) -> Vec<(&'report Limit, &'report Part)> {
  let stop_of = |told: StatedReason<'report>| {
    let is_its_own = *told.part != Part::Headers || !matches!(told.reason.kind(), ReasonKind::CompanionLimited);
    let limit = told.reason.named_limit().filter(|_| is_its_own);
    limit.map(|limit| (limit, told.part))
  };
  let mut named: HashSet<(&Limit, &Part)> = told(completeness, stated).filter_map(stop_of).collect();
  let late: HashSet<&(&Limit, &Part)> = stated.counted.ahead.iter().collect();
  named.retain(|stop| !late.contains(stop));
  let of_a_newer_kind: HashSet<&Part> = told(completeness, stated)
    .filter(|told| told.reason.is_of_a_newer_kind())
    .map(|told| told.part)
    .collect();
  let record = completeness.record();
  let stopped_elsewhere =
    |limit: &&Limit| record.exhausted(limit) && record.first_stopped(limit) != Some(&Part::Companions);
  let of_lookup = COMPANION_LIMITS.iter().filter(stopped_elsewhere);
  record
    .stops()
    .chain(of_lookup.map(|limit| (limit, &Part::Companions)))
    .filter(|stop| *stop != (&Limit::Streams, &Part::Discovery))
    .filter(|stop| late.contains(stop) || !(named.contains(stop) || of_a_newer_kind.contains(stop.1)))
    .collect()
}

/// The fewest reasons more that give what the given and the stated reasons and those of the pairs `unnamed` leave open
/// of the stream limit, an omitted reference, an omitted declaration, a program's map and what the details lack without
/// a stream.
///
/// The stream limit, a limit of the storage and damage are three reasons where each is needed: a reference needs the
/// second, and so does what the storage alone can have kept. Each of them that is there gives a program and what is
/// `Open` too, since it is of discovery and names no stream, as a reference's can be. The first two give a declaration,
/// and the last two what is missing `ByEither`. Without the ones that give it, a declaration has a limit of the
/// storage, which gives all of these.
///
/// The reference of a companion that was never requested shares with none of them, since a reason of the companions
/// alone gives it (`tells_of_an_omitted_companion`), one without a source, which no other reference needs beside it.
fn shared_reasons<'report>(
  completeness: &'report Completeness,
  stated: &Stated<'report>,
  unnamed: &[(&Limit, &Part)],
) -> u64 {
  let record = completeness.record();
  let is_told =
    |is_meant: &dyn Fn(&StatedReason<'report>) -> bool| told(completeness, stated).any(|told| is_meant(&told));
  let pairs =
    |can_be: &dyn Fn(&Limit, &Part) -> bool| unnamed.iter().filter(|(limit, part)| can_be(limit, part)).count();
  let was_ahead = stated.counted.ahead.iter().any(|(limit, _)| **limit == Limit::Streams);
  let stream_limit =
    record.exhausted(&Limit::Streams) && (was_ahead || !is_told(&StatedReason::tells_of_the_stream_limit));
  let finder = stated.finder;
  let reference = record.omitted_references() > 0
    && finder != Finder::Companions
    && !is_told(&|told| finder.can_be(told.part) && told.tells_of_a_reference())
    && pairs(&|limit, part| finder.can_be(part) && stores(limit)) == 0;
  let of_the_companion = u64::from(
    finder == Finder::Companions
      && !is_told(&StatedReason::tells_of_an_omitted_companion)
      && pairs(&|limit, part| *part == Part::Companions && stores(limit)) == 0,
  );
  let lacks = |missing: Missing| stated.lacking.beyond.contains(&missing);
  let has_a_storage_pair = pairs(&|limit, part| *part == Part::Discovery && stores(limit)) > 0;
  let damage = lacks(Missing::ByDamage);
  let is_refused = is_told(&StatedReason::tells_of_a_refused_declaration);
  let declaration = record.omitted_declarations() > 0 && !stream_limit && !is_refused;
  let of_the_storage = (declaration || lacks(Missing::ByStorage)) && !has_a_storage_pair;
  let storage = reference || of_the_storage;
  let either = lacks(Missing::ByEither) && !has_a_storage_pair && !damage && !storage;
  let lacks_streams = stated.lacks_streams && !is_told(&StatedReason::tells_of_missing_streams);
  let is_open = (lacks_streams || lacks(Missing::Open)) && pairs(&|_, part| *part == Part::Discovery) == 0;
  let open = is_open && !(stream_limit || damage || storage || either);
  let needed = [stream_limit, damage, storage, either, open];
  let needed = needed.into_iter().filter(|is_needed| *is_needed).count();
  of_the_companion.saturating_add(widen(needed))
}

/// Whether the limit can keep an item from being stored: one of the storage, or one of a newer version, which only its
/// version knows (`LimitRecord`).
pub(crate) fn stores(limit: &Limit) -> bool {
  STORAGE_LIMITS.contains(limit) || limit.is_newer()
}

/// Whether the limit can refuse a companion before its request (`api.md` section 13), or is one of a newer version.
fn refuses_before_a_request(limit: &Limit) -> bool {
  BEFORE_REQUEST_LIMITS.contains(limit) || limit.is_newer()
}

/// The limits that can have refused a companion before its request, among those that stopped a part, as every limit
/// that a reason names did. Of those of a newer version one stands for all, since this version knows no more of any of
/// them, and rather one that stopped the companions by a reason which nothing gives or states, neither a reason of
/// theirs nor an answer of the requests, the `answered` limits. The review of plan revision 299 asked for the latter,
/// which had another report refused with two such limits in one order and taken with them in the other.
pub(crate) fn can_have_refused<'report>(
  completeness: &'report Completeness,
  answered: impl Iterator<Item = &'report Limit>,
) -> Vec<&'report Limit> {
  let of_the_companions = given(completeness).filter(|reason| *reason.part() == Part::Companions);
  let named = of_the_companions.filter_map(|reason| reason.reason().named_limit());
  let named: HashSet<&Limit> = named.chain(answered).collect();
  let stops = completeness.record().stops();
  let refusing = stops.filter(|(limit, _)| refuses_before_a_request(limit));
  let (newer, mut found): (Vec<_>, Vec<_>) = refusing.partition(|(limit, _)| limit.is_newer());
  let lacks_a_reason = |(limit, part): &&(&Limit, &Part)| **part == Part::Companions && !named.contains(limit);
  found.extend(newer.iter().find(lacks_a_reason).or(newer.first()));
  found.into_iter().map(|(limit, _)| limit).collect()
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
  let stated = stated_reasons_not_kept(
    completeness,
    &Part::Companions,
    PartReason::source_identifier,
    of_a_request,
  );
  lacking.extend(stated.into_iter().map(|(source, reason)| StatedReason {
    source: Some(source),
    ..StatedReason::new(&Part::Companions, reason)
  }));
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
    .map(|cause| StatedReason::new(&Part::Companions, cause))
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
  part: &Part,
  key: impl Fn(&PartReason) -> Option<Key>,
  stated: impl Iterator<Item = (Key, &'reason Reason)>,
) -> Vec<(Key, &'reason Reason)> {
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
    .collect()
}
