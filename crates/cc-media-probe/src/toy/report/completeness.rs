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

//! The completeness of a toy report (`docs/design/toy-format.md` section 5). Detection and the headers are
//! complete, and the timing not applicable; the chapters and the attachments are not applicable unless the caller
//! skipped them, and then not requested, as are skipped tags (`api.md` section 4.3). Discovery, the tags and the
//! companions fall short with the reasons that the walk recorded for each: `reasons` keeps them in the order
//! recorded, within the retained data, and the record each part's first, with the reasons that the retained data
//! could not hold counted (`json-output.md` section 7.2). The companions are not enabled as soon as the file expects
//! one, whatever reason came first, listed or not. A source failure names the primary input, the one source that a
//! toy probe reads.

use crate::Limit;
use crate::completeness::{
  CompanionStatus, Completeness, DetectionStatus, DiscoveryStatus, HeadersStatus, LimitRecord, Omitted, Part,
  PartReason, Reason, ReasonKind, SectionStatus, Statuses, TimingStatus,
};
use crate::toy::walker::{Listing, RecordedReason, Shortfall, WALKED_PARTS, Walk};

/// The reason of a shortfall.
pub(crate) fn reason(shortfall: &Shortfall) -> Reason {
  match shortfall {
    Shortfall::TruncatedInput => Reason::of_kind(ReasonKind::TruncatedInput),
    Shortfall::Limit(limit) => Reason::exhausted(limit.clone()),
    Shortfall::DamagedStructure => Reason::of_kind(ReasonKind::DamagedStructure),
    Shortfall::CompanionsNotEnabled => Reason::of_kind(ReasonKind::CompanionsNotEnabled),
    Shortfall::RangeUnavailable => Reason::of_kind(ReasonKind::RangeUnavailable),
    Shortfall::SourceFailed => Reason::of_kind(ReasonKind::SourceFailed),
  }
}

/// The reason that `part` fell short for `shortfall`, which names the primary input for a source failure.
fn part_reason(part: &Part, shortfall: &Shortfall) -> PartReason {
  match shortfall {
    Shortfall::SourceFailed => PartReason::of_primary(part.clone(), reason(shortfall)),
    _ => PartReason::new(part.clone(), reason(shortfall)),
  }
}

/// The status of a section that a toy file never holds: `status` where the caller asked for it, and otherwise not
/// requested.
fn requested_or(requested: bool, status: SectionStatus) -> SectionStatus {
  if requested { status } else { SectionStatus::NotRequested }
}

/// The completeness of `walk`, whose report keeps the list of reasons: reserved at exactly the reasons kept, and
/// counted with them where it cannot be reserved. A reason that the retained data could not hold marks the limit
/// exhausted now, since only a report keeps the list.
pub(crate) fn completeness(walk: &mut Walk) -> Completeness {
  if walk.omitted_reasons() > 0 {
    walk.budget.exhaust(&Limit::RetainedData);
  }
  let kept = |reason: &&RecordedReason| reason.listing == Listing::Kept;
  let count = walk.reasons.iter().filter(kept).count();
  let reasons = match walk.budget.try_list(count) {
    Ok(mut list) => {
      let reasons = walk.reasons.iter().filter(kept);
      list.extend(reasons.map(|reason| part_reason(&reason.part, &reason.shortfall)));
      list
    }
    Err(limit) => {
      walk.forgo_reasons(Listing::Omitted);
      walk.budget.exhaust(&limit);
      Vec::new()
    }
  };
  Completeness::new(statuses(walk), reasons, record(walk))
}

/// The record of `walk`, whose probe ends with an error before its stream inventory: the error keeps the record
/// alone, so the reasons that a report's list would keep are neither charged nor counted, as the review of plan
/// Phase 3, task 7, asked (`api.md` section 10.2).
pub(crate) fn error_record(walk: &mut Walk) -> LimitRecord {
  walk.forgo_reasons(Listing::Forgone);
  record(walk)
}

/// The statuses of the parts of `walk`.
fn statuses(walk: &Walk) -> Statuses {
  let [discovery, tags, companions] = walk.first_reasons();
  let companion_status = match (walk.catalog.is_empty(), companions) {
    (false, _) => CompanionStatus::NotEnabled,
    (true, Some(_)) => CompanionStatus::CutShort,
    (true, None) => CompanionStatus::NotApplicable,
  };
  Statuses {
    detection: DetectionStatus::Complete,
    discovery: if discovery.is_some() {
      DiscoveryStatus::Incomplete
    } else {
      DiscoveryStatus::Complete
    },
    headers: HeadersStatus::Complete,
    tags: match (walk.requests.tags, tags) {
      (false, _) => SectionStatus::NotRequested,
      (true, Some(_)) => SectionStatus::Incomplete,
      (true, None) => SectionStatus::Complete,
    },
    chapters: requested_or(walk.requests.chapters, SectionStatus::NotApplicable),
    attachments: requested_or(walk.requests.attachments, SectionStatus::NotApplicable),
    timing: TimingStatus::NotApplicable,
    companions: companion_status,
  }
}

/// The fixed-size record of `walk`: its first reasons, its exhausted limits with the parts that they stopped first,
/// and its counts of what was not kept.
fn record(walk: &Walk) -> LimitRecord {
  let first_reasons = WALKED_PARTS
    .iter()
    .zip(walk.first_reasons())
    .filter_map(|(part, first)| Some(part_reason(part, first?)))
    .collect();
  let exhausted = walk.budget.exhausted();
  let mut stopped = walk.stopped.clone();
  stopped.sort_by_key(|(limit, _)| exhausted.iter().position(|known| known == limit));
  let omitted = Omitted {
    diagnostics: walk.omitted_diagnostics,
    declarations: walk.omitted_declarations,
    reasons: walk.omitted_reasons(),
    references: walk.omitted_references,
  };
  LimitRecord::new(exhausted, stopped, first_reasons, omitted)
}
