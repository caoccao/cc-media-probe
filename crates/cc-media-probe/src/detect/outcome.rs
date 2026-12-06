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

//! What detection gives its callers (`api.md` sections 5.1 and 8; `docs/design/detection.md` sections 5.5 and 5.6):
//! the `Detection` of `detect_*`, and the error that ends a probe at detection. A probe whose detection identified a
//! format, or a family, ends with `UnsupportedFormat` naming it, since no format of this build has a walker yet (plan
//! Phase 3, task 18); an ambiguous one ends with `FormatNotDetermined`, its candidates not checkable without a cause
//! until the validation checks of the task's fourth part; too few bytes end with `FormatNotDetermined` and the
//! reason, or, where only a forward-only source's pinned prefix kept the rules, with every entry and family whose rule
//! waits there as a candidate, not checkable at the confidence 50 with `RangeUnavailable`, in their rank (section
//! 5.6); and a hint or nothing with `UnknownFormat`. An error of too few bytes gives where reading stopped, as the
//! review of the task's first part asked, which read `OggS` cut short at its fourth byte without an offset.

use super::classify::{Classified, Hinted, Hints, Named, rank_key};
use super::constants::common::RULE_COUNT;
use super::held::Cut;
use super::level::Level;
use crate::completeness::{Part, Reason, ReasonKind, Shortfalls, insufficient_reason};
use crate::error::CandidateCheck;
use crate::input::Budget;
use crate::model::{Candidate, Confidence, Detection, Hint, HintOrigin, Usage};
use crate::{Error, Format};

/// The format of the entry at `entry`.
fn format_of(entry: usize) -> Format {
  Named::Entry(entry).format()
}

/// The reason of insufficient data that `cut` gives: the input's end or the limit by name, none for the pinned
/// prefix, which no reason of an insufficient detection names (`api.md` section 8).
fn reason_of(cut: Cut) -> Option<Reason> {
  match cut {
    Cut::InputEnd => Some(insufficient_reason(None)),
    Cut::Limit(refusal) => Some(insufficient_reason(Some(refusal))),
    Cut::PinnedPrefix => None,
  }
}

/// The hint of a hint-only outcome, from `hints`.
fn hint_of(hinted: Hinted, hints: &Hints) -> Option<Hint> {
  match hinted {
    Hinted::FormatOption => hints
      .format()
      .map(|format| Hint::new(format.clone(), HintOrigin::FormatOption)),
    Hinted::FileName(entry) => Some(Hint::new(format_of(entry), HintOrigin::FileName)),
  }
}

/// The `Detection` of `classified`, with `hints` and the `usage` of detection's reads.
pub(crate) fn detection_of(classified: Classified, hints: &Hints, usage: Usage) -> Detection {
  match classified {
    Classified::Identified((entry, level)) => Detection::of_format(format_of(entry), level.confidence(), usage),
    Classified::Ambiguous(candidates) => {
      let listed = candidates
        .ranked(hints)
        .as_slice()
        .iter()
        .map(|(entry, level)| Candidate::new(format_of(*entry), level.confidence()))
        .collect();
      Detection::ambiguous(listed, usage)
    }
    Classified::FamilyOnly(family) => Detection::family_only(family.format(), usage),
    Classified::Insufficient { needed, reason, .. } => {
      Detection::insufficient(needed, reason.and_then(reason_of), usage)
    }
    Classified::HintOnly(hinted) => Detection::unmatched(hint_of(hinted, hints), usage),
    Classified::Unknown => Detection::unmatched(None, usage),
  }
}

/// The error that ends a probe whose detection gave `classified`, with `hints`, under `budget`, with the record of
/// `detection`, what detection recorded, which a cause that stopped it joins.
pub(crate) fn probe_ending(
  classified: Classified,
  hints: &Hints,
  budget: &mut Budget,
  detection: &mut Shortfalls,
) -> Error {
  match classified {
    Classified::Identified((entry, _)) => {
      let record = detection.record(budget, 0);
      Error::unsupported(format_of(entry), budget.usage(), record)
    }
    Classified::FamilyOnly(family) => {
      let record = detection.record(budget, 0);
      Error::unsupported(family.format(), budget.usage(), record)
    }
    Classified::Ambiguous(candidates) => {
      let unchecked = candidates
        .ranked(hints)
        .as_slice()
        .iter()
        .map(|(entry, level)| CandidateCheck::not_checkable(format_of(*entry), level.confidence(), None))
        .collect();
      let record = detection.record(budget, 0);
      Error::format_not_determined(None, unchecked, None, budget.usage(), record)
    }
    Classified::Insufficient {
      reason: Some(cut),
      stop,
      ..
    } => {
      let reason = reason_of(cut).unwrap_or_else(|| insufficient_reason(None));
      detection.stop(budget, &[Part::Detection], &reason);
      let record = detection.record(budget, 0);
      Error::format_not_determined(Some(reason), Vec::new(), stop, budget.usage(), record)
    }
    Classified::Insufficient {
      reason: None,
      stop,
      pinned,
      ..
    } => {
      let unavailable = Reason::of_kind(ReasonKind::RangeUnavailable);
      detection.stop(budget, &[Part::Detection], &unavailable);
      let record = detection.record(budget, 0);
      let mut ranked = [None; RULE_COUNT];
      for (slot, named) in ranked.iter_mut().zip(pinned.iter()) {
        *slot = Some(named);
      }
      ranked.sort_by_key(|named| named.map(|named| rank_key(named, Level::Medium, hints)));
      let candidates = ranked
        .iter()
        .flatten()
        .map(|named| CandidateCheck::not_checkable(named.format(), Confidence::MEDIUM, Some(unavailable.clone())))
        .collect();
      Error::format_not_determined(None, candidates, stop, budget.usage(), record)
    }
    Classified::HintOnly(hinted) => {
      Error::unknown_format(&Detection::unmatched(hint_of(hinted, hints), budget.usage()))
    }
    Classified::Unknown => Error::unknown_format(&Detection::unmatched(None, budget.usage())),
  }
}
