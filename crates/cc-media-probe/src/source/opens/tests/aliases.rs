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

//! The same for companions that are aliases of another, whose source can have given what was read of them.

use serde_json::json;

use super::support::{Again, entry, every, usage};
use crate::source::SourceEntry;
use crate::source::opens::{LastRequest, Need, Told, lookup_counted, opens_explain};

/// A source that two aliases name gave one byte for both, and the probed file can have given what an alias of it was
/// read for.
#[test]
fn counts_the_bytes_of_the_source_that_an_alias_names() {
  let alias = |identifier: usize, first: &str| {
    let mut alias = serde_json::to_value(entry(identifier, "opened")).unwrap();
    alias["alias_of"] = json!(first);
    serde_json::from_value::<SourceEntry>(alias).unwrap()
  };
  let told_of = |read: &[&SourceEntry]| {
    let mut told = Told::default();
    for entry in read {
      told.add_read(entry.identifier());
      told.add_opened(entry.identifier());
    }
    told
  };
  let entries = [entry(1, "opened"), alias(2, "1"), alias(3, "1"), entry(4, "opened")];
  for (read, fewest) in [
    (&[][..], 0),
    (&[0], 1),
    (&[1, 2], 1),
    (&[0, 1, 2], 1),
    (&[3], 1),
    (&[2, 3], 2),
    (&[0, 1, 2, 3], 2),
  ] {
    let read: Vec<&SourceEntry> = read.iter().map(|place| &entries[*place]).collect();
    for bytes in 0..=3 {
      let is_explained = opens_explain(&entries, &usage(4, 4, bytes), &told_of(&read));
      assert_eq!(is_explained, bytes >= fewest, "{read:?} {bytes}");
    }
  }
  for (bytes, expected) in [(0, false), (1, true)] {
    let entries = [SourceEntry::sample_of(bytes), alias(1, "0")];
    let told = told_of(&[&entries[1]]);
    assert_eq!(opens_explain(&entries, &usage(1, 1, 1), &told), expected, "{bytes}");
  }
}

/// An alias of an outcome of a newer version can have given bytes of its own or through the source that it names, and
/// says nothing of that one, since only that version knows (the review of plan revision 293).
#[test]
fn leaves_an_alias_of_a_newer_outcome_to_its_version() {
  let newer = |bytes: Option<u64>| {
    let mut alias = serde_json::to_value(entry(2, "future_outcome")).unwrap();
    alias["alias_of"] = json!("1");
    if let Some(bytes) = bytes {
      alias["bytes_read"] = json!(bytes);
    }
    serde_json::from_value::<SourceEntry>(alias).unwrap()
  };
  let mut told = Told::default();
  for source in [1, 2] {
    told.add_opened(entry(source, "opened").identifier());
  }
  told.add_read(entry(2, "opened").identifier());
  for (first, own, bytes, expected) in [
    ("opened", None, 0, false),
    ("opened", None, 1, true),
    ("opened", Some(0), 1, true),
    ("opened_empty", Some(0), 1, false),
    ("opened_empty", None, 1, true),
    ("opened_empty", Some(1), 1, true),
    ("opened_full", Some(0), 1, true),
  ] {
    let entries = [entry(1, first), newer(own)];
    let is_explained = opens_explain(&entries, &usage(2, 2, bytes), &told);
    assert_eq!(is_explained, expected, "{first} {own:?} {bytes}");
  }
  // A source that was not opened, or closed again, gave none, whether or not its entry says so, as the review of
  // revision 294 asked.
  let mut told = Told::default();
  told.add_opened(entry(2, "opened").identifier());
  told.add_read(entry(2, "opened").identifier());
  for (first, opened) in [("not_found", 1), ("bytes_read", 1), ("token", 2)] {
    for (own, expected) in [(Some(0), false), (None, true), (Some(1), true)] {
      let told_none = entry(1, first);
      let mut tells_none = serde_json::to_value(&told_none).unwrap();
      tells_none["bytes_read"] = json!(0);
      for first in [told_none, serde_json::from_value(tells_none).unwrap()] {
        let entries = [first, newer(own)];
        let is_explained = opens_explain(&entries, &usage(2, opened, 1), &told);
        assert_eq!(is_explained, expected, "{entries:?}");
      }
    }
  }
  // It does not say that the source it names was opened, or how that one ended.
  for outcome in ["failed", "not_found"] {
    let entries = [entry(1, outcome), newer(None)];
    let counts = [0, 1, 2].map(|opened| lookup_counted(&entries, &usage(2, opened, 0)));
    let expected = if outcome == "failed" {
      [false, true, true]
    } else {
      [true, true, false]
    };
    assert_eq!(counts, expected, "{outcome}");
  }
}

/// An alias names a source that was open when a later request led to it again.
#[test]
fn takes_the_source_that_an_alias_names_as_opened() {
  let mut alias = serde_json::to_value(entry(2, "opened")).unwrap();
  alias["alias_of"] = json!("1");
  let alias: SourceEntry = serde_json::from_value(alias).unwrap();
  for outcome in ["failed", "future_outcome"] {
    let entries = [entry(1, outcome), alias.clone()];
    let counts = [0, 1, 2, 3].map(|opened| lookup_counted(&entries, &usage(2, opened, 0)));
    assert_eq!(counts, [false, false, true, false], "{outcome}");
    let told = Told {
      last: LastRequest::Opened,
      need: Need::Searched,
      ..Told::default()
    };
    assert!(opens_explain(&entries, &usage(2, 2, 0), &told), "{outcome}");
  }
}

/// The same with aliases of the first companion, whose bytes came from their own source or from that one, by an outcome
/// of a newer version, and from that one alone by one of this version. The source that gave a byte was opened.
#[test]
fn says_what_a_search_over_the_aliases_finds() {
  const NEWER: &str = "future_outcome";
  let mut checked = 0;
  let first = [None, Some(0), Some(1)].map(|bytes| Again::of(NEWER, bytes, None));
  let known = [("opened", None), ("not_found", None), ("failed", None)];
  let first = first
    .into_iter()
    .chain(known.map(|(outcome, bytes)| Again::of(outcome, bytes, None)));
  let behind = [
    Again::of(NEWER, None, None),
    Again::of(NEWER, None, Some(0)),
    Again::of(NEWER, Some(0), Some(0)),
    Again::of(NEWER, Some(1), Some(0)),
    Again::of("opened", None, Some(0)),
  ];
  let tables = first.flat_map(|first| behind.map(|second| (first, second)));
  let tables = tables.flat_map(|(first, second)| behind.map(|third| [first, second, third]));
  for companions in tables.filter(|all| all[0].outcome != "not_found" || !all.iter().any(|one| one.is_read_through())) {
    let entries: Vec<SourceEntry> = (1..).zip(companions).map(|(source, one)| one.entry(source)).collect();
    let told: u64 = companions.iter().filter_map(|one| one.bytes).sum();
    let is_named = companions.iter().any(|one| one.is_read_through());
    for (total, left, read, need) in (0..=3_usize)
      .flat_map(|total| (0..=2_u64).map(move |left| (total, left)))
      .flat_map(|(total, left)| (0..8_u8).map(move |read| (total, left, read)))
      .flat_map(|(total, left, read)| {
        [Need::Nothing, Need::Searched, Need::Part].map(move |need| (total, left, read, need))
      })
    {
      let is_read = |place: usize| read >> place & 1 == 1;
      let mut known = Told {
        need,
        ..Told::default()
      };
      for place in (0..3).filter(|place| is_read(*place)) {
        known.add_read(entries[place].identifier());
        known.add_opened(entries[place].identifier());
      }
      let worlds = every(3).flat_map(|opened| every(3).map(move |gave| (opened.clone(), gave)));
      let expected = worlds
        .filter(|(opened, gave)| {
          let is_possible = |place: usize| {
            let one = companions[place];
            let was_opened = match one.outcome {
              "not_found" => Some(false),
              "opened" | "failed" => Some(true),
              _ => (one.bytes > Some(0) || (place == 0 && is_named)).then_some(true),
            };
            let gave_one = one
              .bytes
              .map(|bytes| bytes > 0)
              .or(one.is_read_through().then_some(false));
            was_opened.is_none_or(|own| own == opened[place])
              && gave_one.is_none_or(|own| own == gave[place])
              && (opened[place] || !gave[place])
          };
          let more = (0..3)
            .filter(|place| gave[*place] && companions[*place].bytes.is_none())
            .count();
          (0..3).all(is_possible)
            && opened.iter().filter(|opened| **opened).count() == total
            && u64::try_from(more).unwrap() <= left
        })
        .any(|(opened, gave)| {
          let gives = |place: usize| gave[place] || companions[place].alias_of.is_some_and(|first| gave[first]);
          let serves = |needs_a_byte: bool| (0..3).any(|place| opened[place] && (!needs_a_byte || gives(place)));
          let is_met = match need {
            Need::Nothing => true,
            Need::Searched => serves(false),
            Need::Part => serves(true),
          };
          is_met
            && (0..3)
              .filter(|place| is_read(*place))
              .all(|place| opened[place] && gives(place))
        });
      let bytes = usize::try_from(told + left).unwrap();
      let is_explained = opens_explain(&entries, &usage(3, total, bytes), &known);
      let is_counted = lookup_counted(&entries, &usage(3, total, bytes));
      assert_eq!(
        is_explained && is_counted,
        expected,
        "{companions:?} {total} {left} {read:#b} {need:?}"
      );
      checked += 1;
    }
  }
  assert!(checked > 40_000, "{checked}");
}

/// More aliases of one source than can be compared with one another in a moment, of which each was read, and as many
/// bytes as aliases: a byte of its own for each, or one of the source that they name (the review of plan revision 300).
#[test]
fn reads_many_aliases_of_one_source_as_fast_as_their_entries() {
  const COUNT: usize = 100_000;
  let again = Again::of("future_outcome", None, Some(0));
  let aliases = (2..=COUNT).map(|source| again.entry(source));
  let first = Again::of("future_outcome", None, None).entry(1);
  let entries: Vec<SourceEntry> = std::iter::once(first).chain(aliases).collect();
  let mut told = Told {
    need: Need::Part,
    ..Told::default()
  };
  for entry in &entries[1..] {
    told.add_read(entry.identifier());
    told.add_opened(entry.identifier());
  }
  for (opened, bytes, expected) in [
    (COUNT - 1, COUNT - 1, true),
    (COUNT - 1, COUNT - 2, false),
    (COUNT, 1, true),
    (COUNT, 0, false),
  ] {
    let is_explained = opens_explain(&entries, &usage(COUNT, opened, bytes), &told);
    assert_eq!(is_explained, expected, "{opened} {bytes}");
  }
}
