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

//! The agreement of a completeness that was read (`json-output.md` section 7.2): its kept reasons, its record's first
//! reasons and its statuses agree part by part, wherever it is read, alone too, since the check needs nothing but the
//! completeness (fifteenth review of `api.md`). The one check of that agreement that needs the streams, of a headers
//! status of a newer version beside a known header state that is not final, stays with the report.
//!
//! - **The kept reasons.** Each reason in `reasons` has the first reason of its part in the record, and a limit
//!   reason among them names a limit that the record pairs with the part that it stopped first.
//! - **Their order.** `reasons` keeps the order recorded, so a first reason that it holds leads those of its part, as
//!   the review of revision 245 of plan Phase 4, task 8, asked, which read the record's first reason of the headers
//!   counted as omitted and kept all the same, below another stream's (`first_reasons_lead`).
//! - **The statuses.** A known part whose status records a shortfall has a first reason, and one whose status
//!   records none has no first reason. A status of a newer version leaves its part open.
//! - **The omitted reasons.** `omitted_reasons` counts at least the fewest reasons that the completeness says were
//!   neither kept nor first (`super::omissions`): what it lacks of its first reasons, of the limits that stopped a
//!   part, of the references and the declarations that were omitted, and of companions whose status says that lookup
//!   was off. A report checks the count again with what its own records say.
//! - **The companion counters.** Companions that are not applicable or not enabled never ran, so the record exhausts
//!   neither of the counters that only companion lookup charges, as the maintainer chose at the sixth review of the
//!   third slice's first part, which read the companion requests exhausted beside companions not applicable. A
//!   status of a newer version is not checked.
//!
//! Each check looks a part up in an index of the reasons by part, never in a list, so the checks stay linear
//! whatever parts of a newer version a completeness names (review of the third slice's first part).

use std::collections::{HashMap, HashSet};

use super::constants::{COMPANION_COUNTER_MESSAGE, PART_COUNT, REASONS_DISAGREE_MESSAGE};
use super::omissions::{Stated, first_reasons_lacking, lookup_off, omitted_at_least, unrequested_not_given};
use super::{CompanionStatus, Completeness, LimitRecord, Part, PartReason};
use crate::constants::COMPANION_LIMITS;

/// Whether the statuses, the reasons and the record of a completeness agree. What the programs, the source entries and
/// the header states say of its reasons, only the report that holds them tells.
pub(super) fn check_agreement(completeness: &Completeness) -> Result<(), &'static str> {
  let stated = Stated {
    reasons: unrequested_not_given(completeness, lookup_off(completeness).into_iter()),
    ..Stated::default()
  };
  let agree = kept_reasons_agree(completeness)
    && first_reasons_lead(completeness)
    && statuses_agree(completeness)
    && omitted_at_least(completeness, &stated) <= completeness.record().omitted_reasons();
  if !agree {
    return Err(REASONS_DISAGREE_MESSAGE);
  }
  let companions_never_ran = matches!(
    completeness.companions(),
    CompanionStatus::NotApplicable | CompanionStatus::NotEnabled
  );
  if companions_never_ran && !completeness.record().exhausts_none_of(&COMPANION_LIMITS) {
    Err(COMPANION_COUNTER_MESSAGE)
  } else {
    Ok(())
  }
}

/// Whether each kept reason has its part's first reason in the record, and names only a limit that stopped a part
/// (fifth review of the third slice's first part), which for a reason of detection stopped detection first (fourth
/// review).
fn kept_reasons_agree(completeness: &Completeness) -> bool {
  let record = completeness.record();
  let first_parts: HashSet<&Part> = record.first_reasons().iter().map(PartReason::part).collect();
  record.stopped_detection_first(LimitRecord::of_detection(completeness.reasons().iter()))
    && record.limits_stopped(completeness.reasons().iter().map(PartReason::reason))
    && completeness
      .reasons()
      .iter()
      .all(|reason| first_parts.contains(reason.part()))
}

/// Whether a known status records a shortfall: `None` for a status of a newer version.
fn shortfall(satisfied: bool, unrecognized: bool) -> Option<bool> {
  (!unrecognized).then_some(!satisfied)
}

/// Each part with whether its status records a shortfall, or `None` for a status of a newer version, which the
/// agreement of a completeness and the outcome of a document's entry read.
pub(crate) fn shortfalls(completeness: &Completeness) -> [(Part, Option<bool>); PART_COUNT] {
  [
    (Part::Detection, completeness.detection().shortfall()),
    (Part::Discovery, completeness.discovery().shortfall()),
    (Part::Headers, completeness.headers().shortfall()),
    (Part::Tags, completeness.tags().shortfall()),
    (Part::Chapters, completeness.chapters().shortfall()),
    (Part::Attachments, completeness.attachments().shortfall()),
    (Part::Timing, completeness.timing().shortfall()),
    (Part::Companions, completeness.companions().shortfall()),
  ]
}

/// Whether each known part's status and its first reason agree.
fn statuses_agree(completeness: &Completeness) -> bool {
  let record = completeness.record();
  shortfalls(completeness)
    .iter()
    .all(|(part, shortfall)| shortfall.is_none_or(|expected| expected == record.first_reason(part).is_some()))
}

/// Whether each first reason that the kept reasons hold leads those of its part: they stand in the order recorded, so
/// one that does not lead them was not kept, was counted among the omitted reasons, and stands nowhere among them. A
/// part or a reason of a newer version is not compared, since only its version knows what tells two of them apart.
fn first_reasons_lead(completeness: &Completeness) -> bool {
  let lacking: HashMap<&Part, &PartReason> = first_reasons_lacking(completeness)
    .filter(|first| !matches!(first.part(), Part::Unrecognized(_)) && !first.reason().is_newer())
    .map(|first| (first.part(), first))
    .collect();
  !completeness.reasons().iter().any(|kept| {
    lacking
      .get(kept.part())
      .is_some_and(|first| kept.same_apart_from_detail(first))
  })
}

/// The shortfall of each kind of status, which `statuses_agree` reads and a report's records that state a shortfall
/// are held against.
pub(crate) trait Shortfall {
  /// Whether the status records a shortfall, or `None` for a status of a newer version.
  fn shortfall(&self) -> Option<bool>;
}

/// The shortfall of a status from its `is_satisfied()` and its catch-all.
macro_rules! shortfall_of {
  ($($status:ident),* $(,)?) => {
    $(
      impl Shortfall for super::$status {
        fn shortfall(&self) -> Option<bool> {
          shortfall(self.is_satisfied(), matches!(self, super::$status::Unrecognized(_)))
        }
      }
    )*
  };
}

shortfall_of!(
  DetectionStatus,
  DiscoveryStatus,
  HeadersStatus,
  SectionStatus,
  TimingStatus,
  CompanionStatus
);
