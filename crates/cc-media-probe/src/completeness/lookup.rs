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

//! What the reasons say of companion lookup, which one option turns on or off for the whole probe, and whose checks run
//! in one order (`api.md` section 13), as the review of plan revision 286 asked:
//!
//! - **Lookup was off or on,** never both, wherever reasons stand together: in a record, a completeness, a report with
//!   its header states and an error record with its partial report. `companions_not_enabled` says that it was off, and
//!   the reason of any other companion, a request, a reason that names its source, or a counter that only lookup
//!   charges that it was on (`lookup_agrees`). That review read the first beside a companion without a name, and beside
//!   one that the working memory refused, that of revision 299 beside a reason of the tags that named a companion,
//!   where the status of the companions was one of a newer version, and that of revision 300 beside a reason of the
//!   companions that named a stream (`tells_of_a_request`).
//! - **The status** of the companions records the same cause (`fell_short_for`), which only a header's reason was held
//!   to before that review.
//! - **A limit that refuses for good** has a reason of its own, `companion_limited`, which nothing else that names the
//!   limit stands for (`lasting_causes`), as the review of plan revision 293 asked, which read one that only its limit
//!   told beside a `limit_exhausted` of that limit and no reason omitted.
//! - **It says more of the last request** (`last_request`). The limit of the sources opened allows a request while
//!   fewer are open, so the last one opened the source that reached it (`crate::source::opens_explain`). The review of
//!   revision 288 read such a report beside a usage that counted no source opened, and that of revision 289 found one
//!   whose last request had given no companion. The limit of the requests followed the last of them too, so that one
//!   did not fail at its opening, which ends the probe (R19; the review of revision 293).
//!
//! In which order all of that can have come is `super::order`'s.

use super::constants::LASTING_LIMITS;
use super::omissions::given;
use super::order::Evidence;
use super::{CompanionStatus, Completeness, Part, PartReason, Reason, ReasonKind};
use crate::Limit;
use crate::source::{LastRequest, SourceIdentifier};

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

/// Whether the reason says that a companion was requested, so that lookup was on: it names the source of one, whatever
/// part it is of, or it is one of the companions that names a stream, whose header lies in one that was opened. What a
/// part and a reason of a newer version say of either, only that version knows.
pub(crate) fn tells_of_a_request(reason: &PartReason) -> bool {
  let is_known = !matches!(reason.part(), Part::Unrecognized(_)) && !reason.reason().is_of_a_newer_kind();
  let names_one = reason
    .source_identifier()
    .is_some_and(|source| source != SourceIdentifier::primary());
  let is_of_a_header = *reason.part() == Part::Companions && reason.stream().is_some();
  is_known && (names_one || is_of_a_header)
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

/// The causes of the companions that a limit refused for good, by which lookup ended: those of the `evidence` that name
/// such a limit, of the companions' own reasons and of what else says that one was never requested. A limit that only
/// its exhaustion tells is among the latter, unless a request met it (`super::endings`), as the review of plan revision
/// 291 asked, which read such a report beside a request that its limit rules out.
pub(crate) fn lasting_causes(evidence: &Evidence<'_>) -> Vec<Reason> {
  let given = evidence.kept.iter().chain(evidence.record.first_reasons());
  let of_the_companions = given.filter(|reason| *reason.part() == Part::Companions);
  let own = of_the_companions.filter(|reason| reason.source_identifier().is_none());
  let causes: Vec<&Reason> = own
    .map(PartReason::reason)
    .chain(evidence.unrequested.iter().copied())
    .filter(|reason| reason.refuses_for_good())
    .collect();
  let is_named = |limit: &&Limit| causes.iter().any(|cause| cause.limit() == Some(*limit));
  let lasting = LASTING_LIMITS.iter().filter(is_named);
  lasting.map(|limit| Reason::limited(limit.clone())).collect()
}

/// What the end of lookup, by the `lasting` causes, says of the last request, which it followed
/// (`crate::source::Told`).
pub(crate) fn last_request(lasting: &[Reason]) -> LastRequest {
  let ended_at = |limit: &Limit| lasting.iter().any(|cause| cause.limit() == Some(limit));
  if ended_at(&Limit::SourcesOpened) {
    LastRequest::Opened
  } else if ended_at(&Limit::CompanionRequests) {
    LastRequest::Answered
  } else {
    LastRequest::Any
  }
}
