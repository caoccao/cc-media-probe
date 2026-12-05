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

//! How a probe ends with what detection decided (`api.md` section 5.1, as the proposal amends it): the candidates of
//! an ambiguous detection checked in their rank, each by its check of section 10, which this model runs, the first that
//! validates used and those behind it outranked; an identified entry with a check or the ISO family, whose walker does
//! not depend on the type, used without a check, with the entries that wait beside it at a limit or the pinned prefix
//! and could rank ahead (section 5.5); `UnsupportedFormat` for a detect-only entry or a family whose walker depends on
//! the type; `FormatNotDetermined` with its candidates where detection gave some or none validated (sections 5.5 and
//! 5.6); and `UnknownFormat` otherwise, with the hint that the error carries where one was given, or the candidates that
//! their checks rejected.
//!
//! The third review of the proposal read two detect-only candidates end with `UnsupportedFormat`, where `api.md`
//! section 5.1 gives `FormatNotDetermined`, and the ISO family record nothing of an entry with a check that waits
//! beside it; and the maintainer chose there that a winner without a check, beside an entry with a check that waits,
//! ends with `FormatNotDetermined`. The fourth review read a probe of unknown bytes with the format option give the
//! same ending as one without it, where `api.md` section 5.1 has the error carry the hint. The fifth review read the
//! header of a media data box that declares 16 bytes, which the input's end cuts, use MP4, where this model took the
//! first check as passing and `api.md` section 5.1 gives `FormatNotDetermined` with both candidates not checkable. The
//! sixth review read `RIFFmoovAVI ` use AVI, whose check this model took as passing, where the input ends before the
//! `hdrl` list and MP4's check validates; and a probe that used MP4 drop QuickTime, outranked behind it, which the
//! diagnostic lists (`api.md` section 5.1). The eighth review read `UnknownFormat` drop the levels of the candidates
//! that it carries, which an error's candidates hold (`api.md` section 10), and asked which level a candidate keeps
//! where a cut stopped its check: the maintainer chose there the level at which detection matched it.

use crate::check::{Check, Position, State};
use crate::classify::{Judgment, classify, judge_entry, judge_family, rank_key};
use crate::constants::levels::{MODELED_RELEASE, WEAK_ENTRIES};
use crate::evaluation::Evaluation;
use crate::input::{Cut, Hints, Input};
use crate::inventory::{FAMILIES, INVENTORY};
use crate::level::Level;
use crate::outcome::{Format, Hint, Outcome, Reason};

/// Whether a judgment waits at the pinned prefix.
fn pinned(judgment: Option<Judgment>) -> bool {
  judgment.is_some_and(|judgment| {
    matches!(judgment.evaluation, Evaluation::Pending(_)) && judgment.reason == Cut::PinnedPrefix
  })
}

/// The candidates that a probe lists where the pinned prefix kept every rule that waits from deciding, so that
/// detection gave insufficient data without a reason, as the maintainer chose at the first review of the proposal: every
/// entry and family whose rule waits there, each not checkable at `Medium` with the cause `RangeUnavailable`,
/// detect-only entries included, in their rank, a family after every entry at the inventory's order alone, after the
/// hints, as the fifth review asked.
#[must_use]
pub fn pinned_candidates(input: &Input, hints: &Hints) -> Vec<Format> {
  if !matches!(classify(input, hints), Outcome::InsufficientData { reason: None, .. }) {
    return Vec::new();
  }
  let entries = (0..INVENTORY.len())
    .filter(|index| pinned(judge_entry(*index, input)))
    .map(Format::Entry);
  let families = (0..FAMILIES.len())
    .filter(|index| pinned(judge_family(*index, input)))
    .filter_map(|index| FAMILIES.get(index).map(|family| Format::Family(family.family)));
  let mut candidates: Vec<Format> = entries.chain(families).collect();
  candidates.sort_by_key(|format| rank_key(*format, Level::Medium, hints));
  candidates
}

/// Whether the release modeled probes the entry at `index`, so that it has a validation check.
#[must_use]
pub fn probed(index: usize) -> bool {
  INVENTORY
    .get(index)
    .is_some_and(|entry| entry.probed_from == MODELED_RELEASE)
}

/// Whether a probe can walk a candidate of `format` that detection identified alone: an entry with a check, or a
/// family whose walker does not depend on the type.
fn usable(format: Format) -> bool {
  match format {
    Format::Entry(index) => probed(index),
    Format::Family(family) => FAMILIES.iter().any(|known| known.family == family && known.walked),
  }
}

/// The highest level that the rule of the entry at `index` can reach.
fn highest(index: usize) -> Level {
  let weak = INVENTORY
    .get(index)
    .is_some_and(|entry| WEAK_ENTRIES.contains(&entry.name));
  if weak { Level::High } else { Level::Certain }
}

/// An entry that waits beside the candidate that a probe uses and could rank ahead of it, with the cause that kept it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waiter {
  /// The index of the entry.
  pub entry: usize,
  /// What kept its bytes: a limit or the pinned prefix.
  pub cause: Cut,
}

/// What a probe records of the candidates beside the one that it uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beside {
  /// The entries that wait and could rank ahead, each listed `NotCheckable` with its cause, in the inventory's order.
  pub listed: Vec<Waiter>,
  /// The candidates of an ambiguous detection that the probe did not use, in their rank, each with its state, as the
  /// diagnostic lists them (`api.md` section 5.1): ahead of the one used, rejected, or not checkable with its cause,
  /// none for one without a check; behind it, outranked, as the sixth review of the proposal asked.
  pub unused: Vec<(Format, State)>,
  /// Whether detection stays complete: no entry listed has a check, so none could have won validation, and no
  /// candidate ahead had its check stopped by the input's end, a limit or the pinned prefix.
  pub complete: bool,
}

/// A candidate that a probe's error lists `NotCheckable`, at a level, with the cause that kept it, none for one without
/// a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unchecked {
  /// The entry or family.
  pub format: Format,
  /// Its level: for a candidate that detection matched, the level at which it did, whatever stopped its check, as the
  /// maintainer chose at the eighth review of the proposal; `Medium` for an entry or family that waits, which
  /// detection did not decide (sections 5.5 and 5.6).
  pub level: Level,
  /// What kept it, the input's end, a limit or the pinned prefix; none for a candidate without a check.
  pub cause: Option<Cut>,
}

/// How a probe ends, as far as detection and the validation checks decide it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
  /// The probe walks `format`, with what it records of the candidates beside it.
  Uses {
    /// The candidate used.
    format: Format,
    /// The candidates beside it.
    beside: Beside,
  },
  /// `UnsupportedFormat`, naming a detect-only entry, or a family whose walker depends on the type.
  Unsupported(Format),
  /// `FormatNotDetermined`, with its candidates, each `NotCheckable`, in their rank, and detection's reason where it
  /// gave insufficient data with one.
  NotDetermined {
    /// The candidates.
    candidates: Vec<Unchecked>,
    /// Detection's reason.
    reason: Option<Reason>,
  },
  /// `UnknownFormat`: nothing matched, with the hint that detection could not confirm, where one was given, or every
  /// candidate's check rejected it, with the candidates in their rank (`api.md` section 5.1).
  Unknown {
    /// The hint: the format option's, or else the file name's.
    hint: Option<Hint>,
    /// The candidates that their checks rejected, each at the level at which detection matched it, which the
    /// candidates of an error carry (`api.md` section 10), as the eighth review of the proposal asked.
    rejected: Vec<Ranked>,
  },
}

/// The entries whose rule waits at a limit or the pinned prefix, with the cause.
fn waiting(input: &Input) -> Vec<Waiter> {
  (0..INVENTORY.len())
    .filter_map(|index| {
      let judgment = judge_entry(index, input)?;
      let waits = matches!(judgment.evaluation, Evaluation::Pending(_)) && judgment.reason != Cut::InputEnd;
      waits.then_some(Waiter {
        entry: index,
        cause: judgment.reason,
      })
    })
    .collect()
}

/// The check of the entry at `index`, where the release probes it.
#[must_use]
pub fn check_of(index: usize) -> Option<Check> {
  let entry = INVENTORY.get(index).filter(|_| probed(index))?;
  Check::of(entry.name)
}

/// The state of the check of `format`, a candidate of an ambiguous detection, where `run_check` runs a check, whose
/// state `ran` keeps, so that the formats of one check, the ISO family's, run it once: a family, or an entry that the
/// release does not probe, has no check.
fn state_of(format: Format, ran: &mut Vec<(Check, State)>, run_check: &mut dyn FnMut(Check) -> State) -> State {
  let Some(check) = (match format {
    Format::Entry(index) => check_of(index),
    Format::Family(_) => None,
  }) else {
    return State::NotCheckable(None);
  };
  if let Some((_, state)) = ran.iter().find(|(known, _)| *known == check) {
    return *state;
  }
  let state = run_check(check);
  ran.push((check, state));
  state
}

/// A candidate in its rank, at its level.
type Ranked = (Format, Level);

/// The candidate used among `candidates`, in their rank, and the others with their states: an ambiguous detection's
/// candidates each checked until one validates, those behind it outranked; a single one used without a check where a
/// probe can walk it.
fn checked_in_rank(
  candidates: &[Ranked],
  ambiguous: bool,
  run_check: &mut dyn FnMut(Check) -> State,
) -> (Option<Ranked>, Vec<(Format, Level, State)>) {
  let mut ran = Vec::new();
  let mut unused = Vec::new();
  let mut used = None;
  for (format, level) in candidates.iter().copied() {
    let state = match (used, ambiguous, usable(format)) {
      (Some(_), ..) => State::Outranked,
      (None, true, _) => state_of(format, &mut ran, &mut *run_check),
      (None, false, true) => State::Validated,
      (None, false, false) => State::NotCheckable(None),
    };
    if state == State::Validated {
      used = Some((format, level));
    } else {
      unused.push((format, level, state));
    }
  }
  (used, unused)
}

/// How a probe of `input` with `hints` ends, each check reading the bytes that `input` holds.
#[must_use]
pub fn ending(input: &Input, hints: &Hints) -> Ending {
  concluded(input, hints, &mut |check| check.run(input, Position::default()).state)
}

/// How a probe ends with what detection decided over `detected` with `hints`, where `run_check` runs a check, at most
/// once each, where an ambiguous detection's candidates reach it.
pub fn concluded(detected: &Input, hints: &Hints, run_check: &mut dyn FnMut(Check) -> State) -> Ending {
  let (candidates, ambiguous): (Vec<(Format, Level)>, bool) = match classify(detected, hints) {
    Outcome::Identified { entry, level } => (vec![(Format::Entry(entry), level)], false),
    Outcome::Ambiguous(found) => {
      let found = found
        .iter()
        .map(|candidate| (Format::Entry(candidate.entry), candidate.level));
      (found.collect(), true)
    }
    Outcome::FamilyOnly(family) => (vec![(Format::Family(family), Level::Medium)], false),
    Outcome::InsufficientData { reason, .. } => {
      let candidates = pinned_candidates(detected, hints)
        .into_iter()
        .map(|format| Unchecked {
          format,
          level: Level::Medium,
          cause: Some(Cut::PinnedPrefix),
        })
        .collect();
      return Ending::NotDetermined { candidates, reason };
    }
    Outcome::HintOnly { format, origin } => {
      return Ending::Unknown {
        hint: Some(Hint { format, origin }),
        rejected: Vec::new(),
      };
    }
    Outcome::Unknown => {
      return Ending::Unknown {
        hint: None,
        rejected: Vec::new(),
      };
    }
  };
  let (used, unused) = checked_in_rank(&candidates, ambiguous, run_check);
  let waiting = waiting(detected);
  if let Some((format, level)) = used {
    let rank = rank_key(format, level, hints);
    let listed: Vec<Waiter> = waiting
      .into_iter()
      .filter(|waiter| rank_key(Format::Entry(waiter.entry), highest(waiter.entry), hints) < rank)
      .collect();
    let stopped = unused
      .iter()
      .any(|(_, _, state)| matches!(state, State::NotCheckable(Some(_))));
    let complete = listed.iter().all(|waiter| !probed(waiter.entry)) && !stopped;
    let unused = unused.iter().map(|(format, _, state)| (*format, *state)).collect();
    return Ending::Uses {
      format,
      beside: Beside {
        listed,
        unused,
        complete,
      },
    };
  }
  // No candidate validated, so an entry with a check that waits could have, whatever its rank: it is listed with its
  // cause, at the level of section 5.6's candidates, beside the candidates that were not rejected.
  let mut unchecked: Vec<Unchecked> = waiting
    .into_iter()
    .filter(|waiter| probed(waiter.entry))
    .map(|waiter| Unchecked {
      format: Format::Entry(waiter.entry),
      level: Level::Medium,
      cause: Some(waiter.cause),
    })
    .collect();
  if let ([(only, _)], []) = (candidates.as_slice(), unchecked.as_slice()) {
    return Ending::Unsupported(*only);
  }
  unchecked.extend(unused.iter().filter_map(|(format, level, state)| match state {
    State::NotCheckable(cause) => Some(Unchecked {
      format: *format,
      level: *level,
      cause: *cause,
    }),
    State::Validated | State::Rejected | State::Outranked => None,
  }));
  if unchecked.is_empty() {
    return Ending::Unknown {
      hint: None,
      rejected: unused.iter().map(|(format, level, _)| (*format, *level)).collect(),
    };
  }
  unchecked.sort_by_key(|candidate| rank_key(candidate.format, candidate.level, hints));
  Ending::NotDetermined {
    candidates: unchecked,
    reason: None,
  }
}

/// What a probe records beside the candidate that it uses for `input` with `hints`: none where it uses none.
#[must_use]
pub fn beside(input: &Input, hints: &Hints) -> Option<Beside> {
  match ending(input, hints) {
    Ending::Uses { beside, .. } => Some(beside),
    Ending::Unsupported(_) | Ending::NotDetermined { .. } | Ending::Unknown { .. } => None,
  }
}
