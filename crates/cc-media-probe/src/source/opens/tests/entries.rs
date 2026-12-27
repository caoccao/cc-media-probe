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

//! What the entries and the usage say, against a search over everything that they leave open.

use super::support::{Again, entry, every, usage};
use crate::source::SourceEntry;
use crate::source::opens::{LastRequest, Need, Told, lookup_counted, opens_explain};

/// What can have become of a companion.
#[derive(Clone, Copy, Debug)]
struct Companion {
  outcome: &'static str,
  /// Whether its source was opened, where that is known.
  opened: Option<bool>,
  /// Whether a header can have been searched for in it.
  is_searched: bool,
  /// Whether it gave a byte, where its entry says so.
  gave: Option<bool>,
}

/// The companion of that outcome.
const fn companion(outcome: &'static str, opened: Option<bool>, is_searched: bool, gave: Option<bool>) -> Companion {
  Companion {
    outcome,
    opened,
    is_searched,
    gave,
  }
}

const COMPANIONS: [Companion; 9] = [
  companion("opened", Some(true), true, None),
  companion("opened_empty", Some(true), true, Some(false)),
  companion("opened_full", Some(true), true, Some(true)),
  companion("not_found", Some(false), false, Some(false)),
  companion("token", Some(true), false, Some(false)),
  companion("bytes_read", Some(false), false, Some(false)),
  companion("failed", None, true, None),
  companion("failed_empty", None, true, Some(false)),
  companion("future_limit", None, true, None),
];

/// Which companions were opened and which gave a byte.
type World = (Vec<bool>, Vec<bool>);

/// Whether the companions can have been opened and read as `world` says, beside what is told: the one of which a
/// place is `named` was opened to be read, each one that was `read` gave a byte, the last one was opened where the
/// end of lookup needs it, and one serves a header's search.
fn allows(companions: &[Companion], (opened, gave): &World, told: &Told, named: Option<usize>, read: u8) -> bool {
  let serves = |gives: bool| {
    let mut places = 0..companions.len();
    places.any(|place| opened[place] && companions[place].is_searched && (!gives || gave[place]))
  };
  let has_failed = |place: usize| companions[place].outcome.starts_with("failed");
  let last = companions.len().checked_sub(1);
  let is_answered = last.is_none_or(|last| match told.last {
    LastRequest::Any => true,
    LastRequest::Answered => opened[last] || !has_failed(last),
    LastRequest::Opened => opened[last],
  });
  let is_met = match told.need {
    Need::Nothing => true,
    Need::Searched => serves(false),
    Need::Part => serves(true),
  };
  named.is_none_or(|place| opened[place] && companions[place].is_searched)
    && (0..companions.len()).all(|place| read >> place & 1 == 0 || gave[place])
    && is_answered
    && is_met
}

/// Whether the flags are those that are known.
fn fits(known: impl Iterator<Item = Option<bool>>, flags: &[bool]) -> bool {
  known
    .zip(flags)
    .all(|(known, flag)| known.is_none_or(|known| known == *flag))
}

/// The checks against a search over everything that the entries leave open: each companion opened or not and read or
/// not, as far as its entry tells, with as many opened as the usage counts and no more bytes than it counts, beside
/// every need, each set of companions that gave a byte, and a place named in one or in none.
#[test]
fn says_what_a_search_over_every_combination_finds() {
  let mut checked = 0;
  for count in 0..=3_u32 {
    for number in 0..COMPANIONS.len().pow(count) {
      let digits = (0..count).map(|place| number / COMPANIONS.len().pow(place) % COMPANIONS.len());
      let companions: Vec<Companion> = digits.map(|digit| COMPANIONS[digit]).collect();
      let entries: Vec<SourceEntry> = companions
        .iter()
        .zip(1..)
        .map(|(one, identifier)| entry(identifier, one.outcome))
        .collect();
      let full = companions.iter().filter(|one| one.gave == Some(true)).count();
      for (total, left) in (0..=companions.len()).flat_map(|total| (0..=2).map(move |left| (total, left))) {
        let is_counted = |flags: &[bool], most: usize| flags.iter().filter(|flag| **flag).count() <= most;
        // One that failed ahead of another request failed after its opening.
        let failed_later =
          |place: usize| place + 1 < companions.len() && companions[place].outcome.starts_with("failed");
        let known = |place: usize| companions[place].opened.or(failed_later(place).then_some(true));
        let opens = every(companions.len())
          .filter(|opened| fits((0..companions.len()).map(known), opened))
          .filter(|opened| opened.iter().filter(|opened| **opened).count() == total);
        let counted: Vec<World> = opens
          .flat_map(|opened| every(companions.len()).map(move |gave| (opened.clone(), gave)))
          .filter(|(opened, gave)| gave.iter().zip(opened).all(|(gave, opened)| *opened || !gave))
          .filter(|(_, gave)| fits(companions.iter().map(|one| one.gave), gave) && is_counted(gave, full + left))
          .collect();
        let usage = usage(companions.len(), total, full + left);
        let case = format!("{companions:?} {total} {left}");
        assert_eq!(lookup_counted(&entries, &usage), !counted.is_empty(), "{case}");
        // A count that the table rules out is refused before anything else is asked of it.
        if counted.is_empty() {
          continue;
        }
        let named = || std::iter::once(None).chain((0..companions.len()).map(Some));
        let needs = || [Need::Nothing, Need::Searched, Need::Part].into_iter();
        let needs = [LastRequest::Any, LastRequest::Answered, LastRequest::Opened]
          .into_iter()
          .flat_map(|last| needs().map(move |need| (last, need)));
        for (needs, read) in needs.flat_map(|needs| (0..1_u8 << companions.len()).map(move |read| (needs, read))) {
          for named in named() {
            let mut told = Told {
              last: needs.0,
              need: needs.1,
              ..Told::default()
            };
            let expected = counted
              .iter()
              .any(|world| allows(&companions, world, &told, named, read));
            // What was read in a source says that it was opened, as a reason of a structure in it does.
            let of_the_read = (0..companions.len()).filter(|place| read >> place & 1 == 1);
            for place in of_the_read {
              told.add_read(entries[place].identifier());
              told.add_opened(entries[place].identifier());
            }
            if let Some(place) = named {
              told.add_opened(entries[place].identifier());
            }
            assert_eq!(opens_explain(&entries, &usage, &told), expected, "{case} {told:?}");
            checked += 1;
          }
        }
      }
    }
  }
  assert!(checked > 100_000, "{checked}");
}

/// More companions than there are pairs of to try, which say two things in turn, so that they are of no one row: where
/// none was opened, or where nothing can have given a byte, no header was read (the review of plan revision 300).
#[test]
fn needs_an_open_however_many_can_have_been() {
  const COUNT: usize = 1_000;
  let entries: Vec<SourceEntry> = (1..=COUNT)
    .map(|source| Again::of("future_outcome", (source % 2 == 0).then_some(0), None).entry(source))
    .collect();
  for (need, opened, bytes, expected) in [
    (Need::Nothing, 0, 0, true),
    (Need::Searched, 0, 1, false),
    (Need::Searched, 1, 0, true),
    (Need::Part, 0, 1, false),
    (Need::Part, 1, 0, false),
    (Need::Part, 1, 1, true),
    (Need::Part, COUNT, 1, true),
  ] {
    let told = Told {
      need,
      ..Told::default()
    };
    let is_explained = opens_explain(&entries, &usage(COUNT, opened, bytes), &told);
    assert_eq!(is_explained, expected, "{need:?} {opened} {bytes}");
  }
  // Each second one is an alias of the one ahead of it and gave nothing of its own.
  let entries: Vec<SourceEntry> = (1..=COUNT)
    .map(|source| match source % 2 {
      0 => Again::of("future_outcome", Some(0), source.checked_sub(2)).entry(source),
      _ => Again::of("future_outcome", None, None).entry(source),
    })
    .collect();
  let told = Told {
    need: Need::Part,
    ..Told::default()
  };
  for (opened, bytes, expected) in [(0, 1, false), (1, 0, false), (2, 0, false), (1, 1, true), (2, 1, true)] {
    let is_explained = opens_explain(&entries, &usage(COUNT, opened, bytes), &told);
    assert_eq!(is_explained, expected, "aliases {opened} {bytes}");
  }
}
