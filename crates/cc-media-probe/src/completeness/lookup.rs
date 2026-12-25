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

//! What the reasons say of companion lookup, which one option turns on or off for the whole probe, and whose checks run
//! in one order (`api.md` section 13), as the review of plan revision 286 asked:
//!
//! - **Lookup was off or on,** never both, wherever reasons stand together: in a record, a completeness, a report with
//!   its header states and an error record with its partial report. `companions_not_enabled` says that it was off, and
//!   the reason of any other companion, a request, or a counter that only lookup charges that it was on
//!   (`lookup_agrees`). That review read the first beside a companion without a name, and beside one that the working
//!   memory refused.
//! - **The status** of the companions records the same cause (`fell_short_for`), which only a header's reason was held
//!   to before that review.
//! - **A refusal for good ends lookup.** The counts of the requests made and of the sources opened never fall, and they
//!   are checked first and in one order, so once either refuses a companion, it refuses every later one and no request
//!   is made. So no other refusal and no request's reason follows it (`final_refusal_is_last`), and one of the two
//!   limits at most refuses for good (`one_limit_ended_lookup`), as the maintainer chose at that review. Where it is
//!   the first reason of the companions, nothing came before it either: the review of revision 287 read it beside an
//!   entry that was not found, whose reason was counted among the omitted ones, which all came later.
//! - **A refusal that can pass leaves both counts below their limits,** since they were checked before it. So a request
//!   stands between it and a refusal for good, one that opened its source where that is the limit of the sources
//!   opened (`refusals_in_order`), as the maintainer chose at the review of revision 287, whose reviewer found a test
//!   with both refusals and no request.

use std::collections::HashSet;

use super::constants::LASTING_LIMITS;
use super::omissions::given;
use super::{CompanionStatus, Completeness, Part, PartReason, Reason, ReasonKind};
use crate::Limit;
use crate::source::{SourceEntry, SourceIdentifier};

/// Whether `reasons` agree whether companion lookup was on, and agree with the rest of their record, which says that it
/// `ran` where it holds a request or charges one. A reason of a newer kind says nothing of it.
pub(crate) fn lookup_agrees<'reason>(reasons: impl Iterator<Item = &'reason Reason>, ran: bool) -> bool {
  let (mut off, mut on) = (false, ran);
  for reason in reasons.filter(|reason| reason.is_a_companions()) {
    if says_lookup_was_off(reason) {
      off = true;
    } else {
      on = true;
    }
  }
  !(off && on)
}

/// Whether the reason is the one that a companion has while lookup is off.
fn says_lookup_was_off(reason: &Reason) -> bool {
  matches!(reason.kind(), ReasonKind::CompanionsNotEnabled)
}

/// Whether the companions fell short for the cause of `reason`, a companion's: not enabled beside
/// `companions_not_enabled`, and cut short beside a companion not found, declined, limited or without a name. A
/// companions status of a newer version needs their first reason instead, which it cannot erase.
pub(crate) fn fell_short_for(completeness: &Completeness, reason: &Reason) -> bool {
  match completeness.companions() {
    CompanionStatus::NotEnabled => says_lookup_was_off(reason),
    CompanionStatus::CutShort => !says_lookup_was_off(reason),
    CompanionStatus::Unrecognized(_) => completeness.record().first_reason(&Part::Companions).is_some(),
    _ => false,
  }
}

/// Whether the companions fell short for the cause of each companion's reason that the completeness gives, against them
/// or against the headers. What a part of a newer version makes of such a cause, only its version knows.
pub(super) fn companions_fell_short(completeness: &Completeness) -> bool {
  given(completeness)
    .filter(|reason| !matches!(reason.part(), Part::Unrecognized(_)))
    .map(PartReason::reason)
    .filter(|reason| reason.is_a_companions())
    .all(|reason| fell_short_for(completeness, reason))
}

/// The reasons of the companions in the order recorded, as far as the completeness gives them: the first one, and then
/// the kept ones.
pub(crate) fn recorded_of_companions(completeness: &Completeness) -> Vec<&PartReason> {
  let first = completeness.record().first_reason(&Part::Companions);
  first
    .into_iter()
    .chain(completeness.reasons())
    .filter(|reason| *reason.part() == Part::Companions)
    .collect()
}

/// Whether the reason is that of a companion which a limit refused for good, before its request, so that it ended
/// lookup.
fn ended_lookup(reason: &PartReason) -> bool {
  reason.source_identifier().is_none() && reason.reason().refuses_for_good()
}

/// Whether the reasons of the companions, as they were recorded, give no other refusal and no request's reason after a
/// refusal for good. The name of a companion is built before any limit is checked, so `companion_name_unavailable` can
/// follow, and so can the reason of a companion that was opened before. A limit of a newer version can be checked ahead
/// of the others. A reason that is repeated contradicts nothing (`api.md` section 5.3), so one that stood before the
/// refusal can stand after it too.
pub(super) fn final_refusal_is_last(completeness: &Completeness) -> bool {
  let mut recorded = HashSet::new();
  let mut has_ended = false;
  recorded_of_companions(completeness)
    .into_iter()
    .filter(|reason| reason.reason().is_a_requests() && !reason.reason().is_newer())
    .all(|reason| {
      let is_new = recorded.insert((reason.source_identifier(), reason.reason().stated_cause()));
      let fits = !(has_ended && is_new);
      has_ended |= ended_lookup(reason);
      fits
    })
}

/// Whether one limit at most refused companions for good, by the `given` reasons of the companions and of the headers.
/// Where that refusal is the `first` reason of the companions, it is the only one of a companion that was refused or
/// requested in vain, since nothing came before it and nothing can follow. Otherwise the reasons of the headers tell no
/// order, since theirs is that of their streams. A part, a limit and a kind of a newer version are not checked.
pub(super) fn one_limit_ended_lookup<'reason>(
  first: Option<&PartReason>,
  given: impl Iterator<Item = &'reason PartReason>,
) -> bool {
  let ended_at_once = first.is_some_and(ended_lookup);
  let mut ending = first.filter(|_| ended_at_once).and_then(|first| first.reason().limit());
  given
    .filter(|reason| matches!(reason.part(), Part::Companions | Part::Headers))
    .filter(|reason| reason.reason().is_a_requests() && !reason.reason().is_newer())
    .all(|reason| {
      if !ended_lookup(reason) {
        return !ended_at_once;
      }
      let limit = reason.reason().limit();
      ending = ending.or(limit);
      ending == limit
    })
}

/// Whether the refusals of companions before a request can have come in the order of their checks, beside the `sources`
/// that the probe requested. The `unrequested` causes are those for which companions were never requested, wherever
/// the result says so, and `recorded` are the companions' reasons as they were recorded:
///
/// - one limit at most refused for good;
/// - where that refusal is the first reason, no other limit refused a companion, and no request ended without one;
/// - otherwise a request that can have spent that limit followed each refusal by another, which had left it room.
///
/// A limit, a kind and an outcome of a newer version are not checked.
pub(crate) fn refusals_in_order<'reason>(
  recorded: &[&PartReason],
  unrequested: impl Iterator<Item = &'reason Reason>,
  sources: &[SourceEntry],
) -> bool {
  let refusing: HashSet<&Limit> = unrequested
    .filter(|cause| cause.refuses_a_request() && !cause.is_newer())
    .filter_map(Reason::limit)
    .collect();
  let (lasting, passing): (Vec<&Limit>, Vec<&Limit>) =
    refusing.into_iter().partition(|limit| LASTING_LIMITS.contains(limit));
  let last = match lasting[..] {
    [] => return true,
    [last] => last,
    _ => return false,
  };
  if recorded.first().is_some_and(|first| ended_lookup(first)) {
    return passing.is_empty() && !sources.iter().any(SourceEntry::was_refused_for_a_known_cause);
  }
  let can_have_spent = |entry: &SourceEntry| match last {
    Limit::SourcesOpened => entry.can_have_opened(),
    _ => entry.was_requested(),
  };
  passing.into_iter().all(|limit| {
    let requested = requested_before(recorded, limit);
    sources
      .iter()
      .any(|entry| Some(entry.identifier()) > requested && can_have_spent(entry))
  })
}

/// The last source that was requested, as far as the `recorded` reasons tell, before `limit` first refused a companion.
/// Requests take their identifiers in order, so an entry of a higher one came after it. A refusal whose own reason was
/// not kept came after the first reason all the same.
fn requested_before(recorded: &[&PartReason], limit: &Limit) -> Option<SourceIdentifier> {
  let refused = |reason: &&PartReason| {
    let own = reason.reason();
    reason.source_identifier().is_none() && own.refuses_a_request() && own.limit() == Some(limit)
  };
  let before = recorded.iter().position(refused).unwrap_or(1);
  recorded
    .iter()
    .take(before)
    .filter_map(|reason| reason.source_identifier())
    .max()
}
