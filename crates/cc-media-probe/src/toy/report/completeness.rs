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
//! complete, and the chapters, the attachments and the timing not applicable. Discovery, the tags and the companions
//! fall short with the reasons that the walk recorded for each: `reasons` keeps them in the order recorded, and the
//! record each part's first. The companions are not enabled as soon as the file expects one, whatever reason came
//! first. Every reason is kept, so the record and the kept reasons agree (`json-output.md` section 7.2).

use crate::completeness::{
  CompanionStatus, Completeness, DetectionStatus, DiscoveryStatus, HeadersStatus, LimitRecord, PartReason, Reason,
  ReasonKind, SectionStatus, Statuses, TimingStatus,
};
use crate::toy::walker::{Shortfall, WALKED_PARTS, Walk};

/// The reason of a shortfall.
fn reason(shortfall: &Shortfall) -> Reason {
  match shortfall {
    Shortfall::TruncatedInput => Reason::of_kind(ReasonKind::TruncatedInput),
    Shortfall::Limit(limit) => Reason::exhausted(limit.clone()),
    Shortfall::DamagedStructure => Reason::of_kind(ReasonKind::DamagedStructure),
    Shortfall::CompanionsNotEnabled => Reason::of_kind(ReasonKind::CompanionsNotEnabled),
  }
}

/// The completeness of `walk`.
pub(crate) fn completeness(walk: &Walk) -> Completeness {
  let firsts = walk.first_reasons();
  let [discovery, tags, companions] = firsts;
  let companion_status = match (walk.catalog.is_empty(), companions) {
    (false, _) => CompanionStatus::NotEnabled,
    (true, Some(_)) => CompanionStatus::CutShort,
    (true, None) => CompanionStatus::NotApplicable,
  };
  let statuses = Statuses {
    detection: DetectionStatus::Complete,
    discovery: if discovery.is_some() {
      DiscoveryStatus::Incomplete
    } else {
      DiscoveryStatus::Complete
    },
    headers: HeadersStatus::Complete,
    tags: if tags.is_some() {
      SectionStatus::Incomplete
    } else {
      SectionStatus::Complete
    },
    chapters: SectionStatus::NotApplicable,
    attachments: SectionStatus::NotApplicable,
    timing: TimingStatus::NotApplicable,
    companions: companion_status,
  };
  let reasons = walk
    .reasons
    .iter()
    .map(|(part, shortfall)| PartReason::new(part.clone(), reason(shortfall)))
    .collect();
  let first_reasons = WALKED_PARTS
    .iter()
    .zip(firsts)
    .filter_map(|(part, first)| Some(PartReason::new(part.clone(), reason(first?))))
    .collect();
  let exhausted = walk.budget.exhausted();
  let mut stopped = walk.stopped.clone();
  stopped.sort_by_key(|(limit, _)| exhausted.iter().position(|known| known == limit));
  let record = LimitRecord::new(
    exhausted,
    stopped,
    first_reasons,
    walk.omitted_diagnostics,
    walk.omitted_declarations,
  );
  Completeness::new(statuses, reasons, record)
}
