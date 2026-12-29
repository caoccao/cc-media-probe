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
//! What detection gives its callers (`api.md` sections 5.1 and 8; `docs/design/detection.md` sections 5.5, 5.6 and
//! 10): the `Detection` of `detect_*`, and the error that ends a probe at detection and the validation checks of its
//! candidates (`procedure.rs`). Matroska and WebM proceed to a shared walker after validation.
//! Other validated formats end with `UnsupportedFormat` and the candidates considered. A detect-only entry or the
//! RIFF family ends with `UnsupportedFormat` too, or with `FormatNotDetermined` beside an entry with a check that
//! waits; an ambiguous detection whose candidates no check validated ends with `FormatNotDetermined`, or with
//! `UnknownFormat` carrying them where every check rejected its own; too few bytes end with `FormatNotDetermined` and
//! the reason, or, where only a forward-only source's pinned prefix kept the rules, with every entry and family whose
//! rule waits there as a candidate, not checkable at the confidence 50 with `RangeUnavailable`, in their rank (section
//! 5.6); and a hint or nothing with `UnknownFormat`. An error of too few bytes gives where reading stopped, as the
//! review of the task's first part asked, which read `OggS` cut short at its fourth byte without an offset, and so
//! does one whose candidates' checks could not finish, for the strongest of their causes, as the second review of the
//! task's fourth part asked, which read a media data box of 16 bytes in an input of 8 without its offset of 8. Each
//! candidate's cause joins the record of detection in the order of the candidates, so that the record's first reason
//! of detection is the first cause in their rank (`api.md` section 5.3).

use super::checks::State;
use super::classify::{Classified, Hinted, Hints, Named, rank_key};
use super::constants::common::RULE_COUNT;
use super::held::Cut;
use super::level::Level;
use super::procedure::{Ending, Listed};
use super::reading::Probed;
use crate::completeness::{Part, Reason, ReasonKind, Shortfalls, insufficient_reason};
use crate::error::{CandidateCheck, CheckState};
use crate::input::{Budget, NoOptionalMemory};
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

/// The cause that `cut` gives a candidate that it kept from its check, or an entry that it kept from deciding: the
/// input's end, the limit by name, or the range past the pinned prefix (`api.md` section 5.1).
fn cause_of(cut: Cut) -> Reason {
  reason_of(cut).unwrap_or_else(|| Reason::of_kind(ReasonKind::RangeUnavailable))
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

/// The candidates of `listed`, in their order, each in its state at its level, the cause of each that a check could
/// not finish, or that kept an entry waiting, recorded against detection in that order, under `budget`.
fn checks_of(listed: &[Listed], budget: &mut Budget, detection: &mut Shortfalls) -> Vec<CandidateCheck> {
  let check = |listed: &Listed| {
    let state = match listed.state {
      State::Validated => CheckState::Validated,
      State::Rejected => CheckState::Rejected,
      State::NotCheckable(_) => CheckState::NotCheckable,
      State::Outranked => CheckState::Outranked,
    };
    let cause = listed.state.cause().map(cause_of);
    if let Some(cause) = &cause {
      detection.fall_short(budget, &mut NoOptionalMemory, &[Part::Detection], cause);
    }
    CandidateCheck::of_state(listed.named.format(), listed.level.confidence(), state, cause)
  };
  listed.iter().map(check).collect()
}

/// What a format inherits from detection, including any source failure survived during the checks.
pub(crate) struct Selected {
  pub(crate) format: Format,
  pub(crate) pending: Option<crate::input::Failure>,
  pub(crate) candidates: Vec<CandidateCheck>,
}

impl Probed {
  /// Starts a container walk only for a candidate selected by the procedure. Carry over the checks and any
  /// failure survived by detection so that the walk never asks a failed input for more data.
  pub(crate) fn walker(&mut self, budget: &mut Budget, shortfalls: &mut Shortfalls) -> Option<Selected> {
    if let Probed::Checked(Ending::Uses(named, listing), pending) = self
      && matches!(named.format(), Format::Matroska | Format::WebM)
    {
      return Some(Selected {
        format: named.format(),
        pending: pending.take(),
        candidates: checks_of(listing.as_slice(), budget, shortfalls),
      });
    }
    None
  }
}

/// The error that ends a probe whose detection gave `probed`, with `hints`, under `budget`, with the record of
/// `detection`, what detection recorded, which a cause that stopped it joins. A read that failed during a check ends
/// with the source's failure after the causes of the checks that finished, which stay first (plan Phase 3, task 13).
pub(crate) fn probe_ending(probed: Probed, hints: &Hints, budget: &mut Budget, detection: &mut Shortfalls) -> Error {
  match probed {
    Probed::Detected(classified) => detected_ending(classified, hints, budget, detection),
    Probed::Checked(ending, _) => checked_ending(&ending, budget, detection),
    Probed::Failed(failure, procedure) => {
      if let Some(procedure) = procedure {
        checks_of(procedure.settled().as_slice(), budget, detection);
      }
      Error::failed_in_detection(failure, budget, detection, 0)
    }
  }
}

/// The error that ends a probe with `ending`, which the procedure of its candidates gave, under `budget`, with the
/// record of `detection`.
fn checked_ending(ending: &Ending, budget: &mut Budget, detection: &mut Shortfalls) -> Error {
  let listed = match ending {
    Ending::Uses(_, listing) | Ending::NotDetermined(listing, _) | Ending::Rejected(listing) => listing.as_slice(),
    Ending::Unsupported(_) => &[],
  };
  let candidates = checks_of(listed, budget, detection);
  let record = detection.record(budget, 0);
  let usage = budget.usage();
  match ending {
    Ending::Uses(named, _) | Ending::Unsupported(named) => {
      Error::unsupported(named.format(), candidates, usage, record)
    }
    Ending::NotDetermined(_, stop) => Error::format_not_determined(None, candidates, *stop, usage, record),
    Ending::Rejected(_) => Error::rejected(candidates, usage, record),
  }
}

/// The error that ends a probe whose detection gave `classified`, an outcome that names no candidate, with `hints`,
/// under `budget`, with the record of `detection`. An outcome that names candidates reaches the procedure instead, so
/// it ends as no outcome does here.
fn detected_ending(classified: Classified, hints: &Hints, budget: &mut Budget, detection: &mut Shortfalls) -> Error {
  match classified {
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
    Classified::Unknown | Classified::Identified(_) | Classified::Ambiguous(_) | Classified::FamilyOnly(_) => {
      Error::unknown_format(&Detection::unmatched(None, budget.usage()))
    }
  }
}
