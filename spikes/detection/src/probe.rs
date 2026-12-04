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

//! How a probe ends with what detection decided (`api.md` section 5.1, as the proposal amends it), where this model
//! takes the check of the first candidate in rank that has one as passing: the candidate that it uses, an entry or the
//! ISO family, whose walker does not depend on the type, with the entries that wait beside it at a limit or the pinned
//! prefix and could rank ahead (section 5.5); `UnsupportedFormat` for a detect-only entry or a family whose walker
//! depends on the type; `FormatNotDetermined` with its candidates where detection gave some (sections 5.5 and 5.6);
//! and `UnknownFormat` otherwise, with the hint that the error carries where one was given. The third review of the
//! proposal read two detect-only candidates end with `UnsupportedFormat`, where `api.md` section 5.1 gives
//! `FormatNotDetermined`, and the ISO family record nothing of an entry with a check that waits beside it; and the
//! maintainer chose there that a winner without a check, beside an entry with a check that waits, ends with
//! `FormatNotDetermined`. The fourth review read a probe of unknown bytes with the format option give the same ending
//! as one without it, where `api.md` section 5.1 has the error carry the hint.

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
/// detect-only entries included, in their rank.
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

/// Whether a probe can walk a candidate of `format`: an entry with a check, or a family whose walker does not depend on
/// the type.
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

/// What a probe records of the entries that wait beside the candidate that it uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beside {
  /// The entries that wait and could rank ahead, each listed `NotCheckable` with its cause, in the inventory's order.
  pub listed: Vec<Waiter>,
  /// Whether detection stays complete: no entry listed has a check, so none could have won validation.
  pub complete: bool,
}

/// A candidate that a probe's error lists `NotCheckable`, at a level, with the cause that kept it, none for one without
/// a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unchecked {
  /// The entry or family.
  pub format: Format,
  /// Its level.
  pub level: Level,
  /// What kept it, a limit or the pinned prefix; none for a candidate without a check.
  pub cause: Option<Cut>,
}

/// How a probe ends, as far as detection decides it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
  /// The probe walks `format`, with what it records of the entries that wait beside it.
  Uses {
    /// The candidate used.
    format: Format,
    /// The entries that wait beside it.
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
  /// `UnknownFormat`: nothing matched, with the hint that detection could not confirm, where one was given
  /// (`api.md` section 5.1).
  Unknown {
    /// The hint: the format option's, or else the file name's.
    hint: Option<Hint>,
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

/// How a probe of `input` with `hints` ends.
#[must_use]
pub fn ending(input: &Input, hints: &Hints) -> Ending {
  let candidates: Vec<(Format, Level)> = match classify(input, hints) {
    Outcome::Identified { entry, level } => vec![(Format::Entry(entry), level)],
    Outcome::Ambiguous(found) => found
      .iter()
      .map(|candidate| (Format::Entry(candidate.entry), candidate.level))
      .collect(),
    Outcome::FamilyOnly(family) => vec![(Format::Family(family), Level::Medium)],
    Outcome::InsufficientData { reason, .. } => {
      let candidates = pinned_candidates(input, hints)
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
      };
    }
    Outcome::Unknown => return Ending::Unknown { hint: None },
  };
  let waiting = waiting(input);
  if let Some((format, level)) = candidates.iter().find(|(format, _)| usable(*format)) {
    let used = rank_key(*format, *level, hints);
    let listed: Vec<Waiter> = waiting
      .into_iter()
      .filter(|waiter| rank_key(Format::Entry(waiter.entry), highest(waiter.entry), hints) < used)
      .collect();
    let complete = listed.iter().all(|waiter| !probed(waiter.entry));
    return Ending::Uses {
      format: *format,
      beside: Beside { listed, complete },
    };
  }
  // No candidate can be walked, so an entry with a check that waits could have been, whatever its rank: it is listed
  // with its cause, at the level of section 5.6's candidates, and the candidates without a check without one.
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
  unchecked.extend(candidates.iter().map(|(format, level)| Unchecked {
    format: *format,
    level: *level,
    cause: None,
  }));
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
