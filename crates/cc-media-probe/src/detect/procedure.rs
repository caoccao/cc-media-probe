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

//! The ordered procedure of a probe as far as detection and the validation checks decide it (plan section 8.3;
//! `api.md` section 5.1; `docs/design/detection.md` sections 5.5, 9 and 10), from the spike that modeled it: the
//! candidates of an ambiguous detection checked in their rank, each by its format's check, which the formats of one
//! check share, the first that validates used and those behind it outranked, never the first that has a check; an
//! identified entry with a check, or the ISO family, whose walker does not depend on the type, used without one; the
//! entries with a check that a limit or the pinned prefix keeps waiting beside the candidate used, where their highest
//! level could rank them ahead of it (section 5.5); `UnsupportedFormat` for a detect-only entry or the RIFF family, or
//! `FormatNotDetermined` beside an entry with a check that waits; `FormatNotDetermined` where no candidate validated
//! and one could not be checked, beside every entry with a check that waits, at any rank, with where reading stopped
//! for the strongest of their causes, as detection's ending of too few bytes gives it, a limit, then the input's end,
//! then the pinned prefix, as the maintainer chose on 2026-12-07, after the second review of plan Phase 3, task 18's
//! fourth part, which read a media data box of 16 bytes in an input of 8 end without that offset; and
//! `UnknownFormat` where every check rejected its candidate.
//!
//! No format of this build has a walker yet (plan Phase 3, task 18), so a probe that uses a candidate ends with
//! `UnsupportedFormat` naming it, as the maintainer chose on 2026-12-07, before the task's fourth part, carrying what a
//! report's diagnostic will list once the formats' walkers come: an ambiguous detection's candidates in their rank,
//! those ahead of the one used rejected or not checkable with their causes, the one used validated and those behind it
//! outranked, and each entry with a check that waits beside it and could rank ahead, not checkable at the confidence 50
//! with its cause, ahead of the candidate used. An entry that waits at 50 cannot stand ahead of a validated candidate
//! of a higher confidence in an error's candidates, whose confidence never rises (`api.md` section 5.1); no input of
//! `0.1.0`'s inventory gives one, since an ambiguous detection whose candidate above 50 validates holds a certain
//! signature at the input's first byte that rules every other entry with a check out or decides it, and such an entry
//! is left out of the list.

use super::checks::{Check, State};
use super::classify::{Classified, Hints, Named, rank_key};
use super::constants::common::{INVENTORY_LENGTH, RULE_COUNT};
use super::evaluation::Evaluation;
use super::held::{Cut, Held};
use super::judgment::judge_entry;
use super::level::Level;
use super::slots::put;
use crate::model::SupportLevel;

/// A format that a probe's ending lists, at a level, in a state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
  /// The entry or family.
  pub(crate) named: Named,
  /// The level at which detection matched it, or `Medium` for an entry that waits, which detection did not decide.
  pub(crate) level: Level,
  /// Its state.
  pub(crate) state: State,
}

impl Listed {
  /// The entry at `entry`, which waits for `cause`, not checkable at `Medium` (sections 4 and 5.5).
  fn waiting(entry: usize, cause: Cut) -> Listed {
    let (named, state) = (Named::Entry(entry), State::NotCheckable(Some(cause)));
    Listed {
      named,
      level: Level::Medium,
      state,
    }
  }
}

/// The formats that a probe's ending lists, in their order, held without a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Listing {
  list: [Listed; RULE_COUNT],
  count: usize,
}

impl Listing {
  /// No format.
  fn new() -> Listing {
    let nothing = Listed {
      named: Named::Entry(0),
      level: Level::Low,
      state: State::Outranked,
    };
    Listing {
      list: [nothing; RULE_COUNT],
      count: 0,
    }
  }

  /// Lists `listed` after the others.
  fn push(&mut self, listed: Listed) {
    let pushed = put(&mut self.list, self.count, listed);
    self.count = self.count.saturating_add(usize::from(pushed));
  }

  /// The formats listed, in their order.
  pub(crate) fn as_slice(&self) -> &[Listed] {
    self.list.get(..self.count).unwrap_or_default()
  }

  /// Where reading stopped for the strongest cause of the formats listed, over `held` (`Held::stop`), where one has a
  /// cause and detection knows where (`api.md` section 10.1).
  fn stop(&self, held: &Held) -> Option<u64> {
    let causes = self.as_slice().iter().filter_map(|listed| listed.state.cause());
    causes.reduce(Cut::stronger).and_then(|cause| held.stop(cause))
  }

  /// Puts the formats listed in their rank with `hints`, each at the level at which it is listed.
  fn rank(&mut self, hints: &Hints) {
    if let Some(list) = self.list.get_mut(..self.count) {
      list.sort_by_key(|listed| rank_key(listed.named, listed.level, hints));
    }
  }
}

/// How a probe ends, as far as detection and the validation checks decide it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
  /// The probe uses the format named, with what it lists beside it: an ambiguous detection's other candidates in
  /// their states, the one used validated among them, and the entries with a check that wait and could rank ahead.
  Uses(Named, Listing),
  /// `UnsupportedFormat`, naming a detect-only entry or the RIFF family, whose walker depends on the type.
  Unsupported(Named),
  /// `FormatNotDetermined`, with its candidates, each not checkable, in their rank, and where reading stopped, where
  /// detection knows it.
  NotDetermined(Listing, Option<u64>),
  /// `UnknownFormat`, with the candidates that every check rejected, in their rank, each at the level at which
  /// detection matched it.
  Rejected(Listing),
}

/// The candidates of a detection that identified a format, a family or several candidates, each at its level with its
/// state where it is settled, and the entries with a check that wait, held without a buffer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Procedure {
  candidates: [(Named, Level, Option<State>); RULE_COUNT],
  count: usize,
  ambiguous: bool,
  waiters: [Option<Cut>; INVENTORY_LENGTH],
}

/// The check of `named` and the highest level of its rule, where this release probes it: none for a family.
fn check_of(named: Named) -> Option<(Check, Level)> {
  match named {
    Named::Entry(_) => Check::of(&named.format()),
    Named::Family(_) => None,
  }
}

/// Whether a probe can walk `named` where detection identified it alone: an entry that this release probes, or a
/// family whose walker does not depend on the type.
fn usable(named: Named) -> bool {
  named.format().support() == Some(SupportLevel::Probed)
}

/// What keeps the entry at `index` waiting over `held`, a limit or the pinned prefix, where it has a check: none where
/// it has none, where its rule decided, and where only the input's end keeps it, since no longer input is there to
/// decide it (section 5.5).
fn waits(index: usize, held: &Held) -> Option<Cut> {
  check_of(Named::Entry(index))?;
  let judgment = judge_entry(index, held)?;
  let waiting = matches!(judgment.evaluation, Evaluation::Pending(_)) && judgment.reason != Cut::InputEnd;
  waiting.then_some(judgment.reason)
}

impl Procedure {
  /// The procedure of `classified`, detection's outcome over `held`, with `hints`: none for an outcome that names no
  /// candidate, insufficient data, a hint or nothing, whose ending detection gives alone.
  pub(crate) fn new(classified: &Classified, held: &Held, hints: &Hints) -> Option<Procedure> {
    let mut procedure = Procedure {
      candidates: [(Named::Entry(0), Level::Low, None); RULE_COUNT],
      count: 0,
      ambiguous: false,
      waiters: [None; INVENTORY_LENGTH],
    };
    match classified {
      Classified::Identified((entry, level)) => procedure.push(Named::Entry(*entry), *level),
      Classified::Ambiguous(matched) => {
        procedure.ambiguous = true;
        for (entry, level) in matched.ranked(hints).as_slice() {
          procedure.push(Named::Entry(*entry), *level);
        }
      }
      Classified::FamilyOnly(family) => procedure.push(Named::Family(*family), Level::Medium),
      Classified::Insufficient { .. } | Classified::HintOnly(_) | Classified::Unknown => return None,
    }
    for (index, slot) in procedure.waiters.iter_mut().enumerate() {
      *slot = waits(index, held);
    }
    Some(procedure)
  }

  /// Adds the candidate `named` at `level`, after the others, not settled yet.
  fn push(&mut self, named: Named, level: Level) {
    let pushed = put(&mut self.candidates, self.count, (named, level, None));
    self.count = self.count.saturating_add(usize::from(pushed));
  }

  /// The candidate at `slot`, at its level.
  fn candidate(&self, slot: usize) -> (Named, Level) {
    let found = self.candidates.get(slot);
    found.map_or((Named::Entry(0), Level::Low), |(named, level, _)| (*named, *level))
  }

  /// The state of the candidate at `slot`, where it is settled.
  fn state(&self, slot: usize) -> Option<State> {
    self.candidates.get(slot).and_then(|(.., state)| *state)
  }

  /// Settles the candidate at `slot` with `state`, which its check gave.
  pub(crate) fn settle(&mut self, slot: usize, state: State) {
    let (named, level) = self.candidate(slot);
    put(&mut self.candidates, slot, (named, level, Some(state)));
  }

  /// The next candidate in rank whose check must run, with that check, after settling each before it that needs none:
  /// one behind a candidate that validated is outranked; a single candidate is used where a probe can walk it and not
  /// checkable without a cause otherwise; an ambiguous detection's candidate without a check is not checkable without
  /// a cause; and one whose check an earlier candidate's ran has that candidate's state, so that the formats of one
  /// check, the ISO family's, run it once. None once every candidate is settled.
  pub(crate) fn next(&mut self) -> Option<(usize, Check)> {
    let mut won = false;
    for slot in 0..self.count {
      if self.state(slot).is_none() {
        let state = if won {
          State::Outranked
        } else {
          match self.without_check(slot) {
            Ok(state) => state,
            Err(check) => return Some((slot, check)),
          }
        };
        self.settle(slot, state);
      }
      won |= self.state(slot) == Some(State::Validated);
    }
    None
  }

  /// The state of the candidate at `slot` where no check of its own needs to run, or else its check.
  fn without_check(&self, slot: usize) -> Result<State, Check> {
    let (named, _) = self.candidate(slot);
    if !self.ambiguous {
      return Ok(if usable(named) {
        State::Validated
      } else {
        State::NotCheckable(None)
      });
    }
    let Some((check, _)) = check_of(named) else {
      return Ok(State::NotCheckable(None));
    };
    let same = |earlier: &usize| check_of(self.candidate(*earlier).0).is_some_and(|(known, _)| known == check);
    let ran = (0..slot).find(same);
    ran.and_then(|earlier| self.state(earlier)).ok_or(check)
  }

  /// The candidate at `slot`, listed in its state.
  fn listed(&self, slot: usize) -> Listed {
    let (named, level) = self.candidate(slot);
    let state = self.state(slot).unwrap_or(State::NotCheckable(None));
    Listed { named, level, state }
  }

  /// The candidates settled so far, in their rank, each in its state: those whose checks finished before a read of a
  /// later check failed.
  pub(crate) fn settled(&self) -> Listing {
    let mut listing = Listing::new();
    for slot in (0..self.count).filter(|slot| self.state(*slot).is_some()) {
      listing.push(self.listed(slot));
    }
    listing
  }

  /// The entries with a check that wait, with their causes, in the inventory's order.
  fn waiting(&self) -> impl Iterator<Item = (usize, Cut)> + '_ {
    let each = self.waiters.iter().enumerate();
    each.filter_map(|(index, cause)| cause.map(|cause| (index, cause)))
  }

  /// How the probe ends with `hints`, over the bytes `held`, once every candidate is settled.
  pub(crate) fn ending(&self, hints: &Hints, held: &Held) -> Ending {
    match (0..self.count).find(|slot| self.state(*slot) == Some(State::Validated)) {
      Some(used) => self.uses(used, hints),
      None => self.unused(hints, held),
    }
  }

  /// The ending that uses the candidate at `used`: the candidates ahead of it in their states and the entries that
  /// wait and could rank ahead of it, by their highest level, at `Medium`, in their rank, then, for an ambiguous
  /// detection, the one used validated and those behind it outranked.
  fn uses(&self, used: usize, hints: &Hints) -> Ending {
    let (named, level) = self.candidate(used);
    let rank = rank_key(named, level, hints);
    let mut listing = Listing::new();
    for slot in 0..used {
      listing.push(self.listed(slot));
    }
    if !self.ambiguous || level <= Level::Medium {
      let ahead = |(entry, _): &(usize, Cut)| {
        check_of(Named::Entry(*entry)).is_some_and(|(_, highest)| rank_key(Named::Entry(*entry), highest, hints) < rank)
      };
      for (entry, cause) in self.waiting().filter(ahead) {
        listing.push(Listed::waiting(entry, cause));
      }
    }
    listing.rank(hints);
    if self.ambiguous {
      for slot in used..self.count {
        listing.push(self.listed(slot));
      }
    }
    Ending::Uses(named, listing)
  }

  /// The ending where no candidate validated: every entry with a check that waits, at any rank, at `Medium`, beside
  /// the candidates that were not checkable, at the levels at which detection matched them, in their rank;
  /// `UnsupportedFormat` for a single candidate that nothing waits beside; and the candidates that every check
  /// rejected otherwise. Where it is not determined, reading stopped for the strongest of their causes over `held`.
  fn unused(&self, hints: &Hints, held: &Held) -> Ending {
    let mut listing = Listing::new();
    for (entry, cause) in self.waiting() {
      listing.push(Listed::waiting(entry, cause));
    }
    if !self.ambiguous && listing.as_slice().is_empty() {
      return Ending::Unsupported(self.candidate(0).0);
    }
    for slot in 0..self.count {
      let listed = self.listed(slot);
      if let State::NotCheckable(_) = listed.state {
        listing.push(listed);
      }
    }
    if listing.as_slice().is_empty() {
      for slot in 0..self.count {
        listing.push(self.listed(slot));
      }
      return Ending::Rejected(listing);
    }
    listing.rank(hints);
    let stop = listing.stop(held);
    Ending::NotDetermined(listing, stop)
  }
}
