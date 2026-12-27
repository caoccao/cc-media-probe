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

//! `Place`, how far a course of `super::timeline` came, and the steps of lookup from one to the next.

use super::fates::Fate;
use super::terms::{Cause, LASTING, is_a_later_limit};

/// A place in a course.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Place {
  /// How many of the kept reasons were recorded.
  pub(super) kept: usize,
  /// What became of each of the entries that were requested so far.
  pub(super) fates: Vec<Fate>,
  /// Whether the last of them gave no companion, and the companions no reason for it so far.
  pub(super) is_unanswered: bool,
  /// The reasons recorded that the report counts.
  pub(super) counted: Vec<Cause>,
  /// The limit that ended lookup.
  pub(super) ended: Option<&'static str>,
  /// The number of the source that failed.
  pub(super) failed: Option<usize>,
  /// Whether a limit that can have room again refused a companion since the last request, and since the last open.
  pub(super) passed: (bool, bool),
  /// Whether a companion was refused that no listed one followed, and one that can be such a one.
  pub(super) refused: (bool, bool),
}

impl Place {
  /// How many sources were opened.
  pub(super) fn opens(&self) -> usize {
    self.fates.iter().filter(|fate| fate.was_opened()).count()
  }

  /// The companions' reasons of the requests that a limit of a newer version stopped.
  pub(super) fn of_the_limited(&self) -> impl Iterator<Item = Cause> {
    let fates = (1..).zip(&self.fates);
    fates.filter_map(|(source, fate)| match fate {
      Fate::Limited(limit, _) => Some(("companions", Some(source), "companion_limited", Some(*limit))),
      _ => None,
    })
  }

  /// The number of the source whose fate is that one.
  pub(super) fn source_with(&self, fate: Fate) -> Option<usize> {
    let place = self.fates.iter().position(|own| *own == fate);
    place.map(|place| place.saturating_add(1))
  }
}

/// The place after the limit refused a companion before its request (`api.md` section 13).
pub(super) fn refusing(place: &Place, limit: &'static str) -> Option<Place> {
  // When a limit of a newer version is checked, only that version knows, and what it leaves of lookup as little. But
  // the companion has its reference all the same, that of one which was requested later or never.
  if is_a_later_limit(limit) {
    let mut next = place.clone();
    next.refused.0 = true;
    return Some(next);
  }
  let last_opened = place.fates.last().is_none_or(|last| last.was_opened());
  let can_be_reached = match limit {
    "companion_requests" => !place.passed.0,
    "sources_opened" => !place.passed.1 && last_opened,
    _ => false,
  };
  let is_lasting = LASTING.contains(&limit);
  let fits = match place.ended {
    Some(ended) => ended == limit,
    None => !is_lasting || can_be_reached,
  };
  if place.failed.is_some() || place.is_unanswered || !fits {
    return None;
  }
  let mut next = place.clone();
  if is_lasting {
    next.ended = Some(limit);
  } else {
    next.passed = (true, true);
  }
  next.refused.0 = true;
  Some(next)
}

/// The place after the last companion requested gave none for that reason.
pub(super) fn answering(place: &Place, source: usize, reason: (&'static str, Option<&'static str>)) -> Option<Place> {
  let gave_it = place.fates.last().is_some_and(|fate| fate.gave(reason));
  let is_the_last = place.is_unanswered && source == place.fates.len() && gave_it;
  is_the_last.then(|| Place {
    is_unanswered: false,
    ..place.clone()
  })
}
