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

//! The truncation and mutation harness (plan section 9.2, plan Phase 3, task 19): the places that it sweeps, every
//! byte of a fixture of at most 64 KiB and the bytes outside the repeats and at each repeat's first and last
//! repetition of a longer one, and the variants at each place, a cut, eight bit flips and nine values but the
//! byte's own, as the maintainer chose on 2026-12-07. Each fixture is held to the rule itself, so the corpus can grow,
//! as the review of plan Phase 3, task 19, asked.

use std::panic;

use cc_media_probe_testkit::fixture::{Fixture, names};
use cc_media_probe_testkit::sweep::{Variant, places, variants};
use cc_media_probe_testkit::syntax::{Body, parse};

const LONGEST_SWEPT_WHOLE: usize = 65_536;
const VALUES: [u8; 9] = [0x00, 0x01, 0x10, 0x20, 0x40, 0x64, 0x7f, 0x80, 0xff];

/// A fixture of `before` bytes of text, a repeat of `item` `count` times, and `after` bytes of text, the text
/// written out rather than repeated.
fn padded(before: usize, item: &str, count: usize, after: usize) -> String {
  let (before, after) = ("a".repeat(before), "z".repeat(after));
  format!(
    "description: padding\nsource: a section\ntarget: toy\noutcome: report\n---\n## A section\n\
     \"{before}\" # before\n{item} * {count} # the padding\n\"{after}\" # after\n"
  )
}

/// The places of `body` by the harness's rule, worked out apart from it: every byte of a body of at most 64 KiB,
/// and of a longer one every byte but those of the repetitions between each repeat's first and its last.
fn expected_places(body: &Body) -> Vec<usize> {
  let mut swept = vec![true; body.bytes.len()];
  if body.bytes.len() > LONGEST_SWEPT_WHOLE {
    for repeat in &body.repeats {
      swept[repeat.start.saturating_add(repeat.item_length)..repeat.end().saturating_sub(repeat.item_length)]
        .fill(false);
    }
  }
  (0..swept.len()).filter(|offset| swept[*offset]).collect()
}

#[test]
fn a_fixture_of_at_most_64_kib_is_swept_at_every_byte() {
  let at_bound = parse(&padded(1, "00", LONGEST_SWEPT_WHOLE - 2, 1)).unwrap().body;
  assert_eq!(at_bound.bytes.len(), LONGEST_SWEPT_WHOLE);
  assert_eq!(places(&at_bound), (0..LONGEST_SWEPT_WHOLE).collect::<Vec<usize>>());
  assert_eq!(places(&at_bound), expected_places(&at_bound));
}

#[test]
fn a_longer_fixture_is_swept_outside_its_repeats_and_at_each_ones_first_and_last_repetition() {
  let past_bound = parse(&padded(3, "00", LONGEST_SWEPT_WHOLE - 5, 3)).unwrap().body;
  assert_eq!(past_bound.bytes.len(), LONGEST_SWEPT_WHOLE + 1);
  assert_eq!(places(&past_bound), [0, 1, 2, 3, 65_533, 65_534, 65_535, 65_536]);
  let items = parse(&padded(1, "\"xyz\"", 30_000, 1)).unwrap().body;
  assert_eq!(places(&items), [0, 1, 2, 3, 89_998, 89_999, 90_000, 90_001]);
  let twice = parse(&padded(2, "\"ab\"", 33_000, 2)).unwrap().body;
  assert_eq!(places(&twice), [0, 1, 2, 3, 66_000, 66_001, 66_002, 66_003]);
  for body in [past_bound, items, twice] {
    assert_eq!(places(&body), expected_places(&body));
  }
}

#[test]
fn a_longer_fixture_is_swept_at_every_byte_of_its_structure_however_many() {
  let structure = "\"structure\" ".repeat(200);
  let text = format!(
    "description: two runs\nsource: a section\ntarget: toy\noutcome: report\n---\n## A section\n\
     01 * 40000 # the first run\n{structure}# the structure\n\"ab\" * 20000 # the second run\n{structure}# more\n"
  );
  let body = parse(&text).unwrap().body;
  assert_eq!(body.repeats.len(), 2);
  let swept = places(&body);
  assert_eq!(swept, expected_places(&body));
  assert_eq!(swept.len(), 1 + 1 + 1_800 + 2 + 2 + 1_800);
  assert_eq!(&swept[..3], [0, 39_999, 40_000]);
}

#[test]
fn every_fixture_is_swept_at_the_places_of_the_rule_and_its_repeats_are_its_bytes() {
  for name in names().unwrap() {
    let body = Fixture::load(&name).unwrap().body;
    for repeat in &body.repeats {
      let run = &body.bytes[repeat.start..repeat.end()];
      let item = &run[..repeat.item_length];
      assert!(run.chunks(repeat.item_length).all(|chunk| chunk == item), "{name}");
      assert!(repeat.count > 1, "{name}");
    }
    assert_eq!(places(&body), expected_places(&body), "{name}");
  }
}

#[test]
fn each_place_gives_its_cut_its_eight_flips_and_each_value_but_its_own_in_that_order() {
  let bytes = [0x00, 0x5a];
  let all: Vec<Variant> = variants(&bytes, &[0, 1]).collect();
  assert_eq!(all.len(), 17 + 18);
  assert_eq!(all[0], Variant::Cut { at: 0 });
  for bit in 0..8 {
    assert_eq!(all[1 + bit as usize], Variant::BitFlip { at: 0, bit });
  }
  let values_at = |at: usize| -> Vec<u8> {
    all
      .iter()
      .filter_map(|variant| match variant {
        Variant::Value { at: place, value } if *place == at => Some(*value),
        _ => None,
      })
      .collect()
  };
  let mut first = values_at(0);
  first.sort_unstable();
  assert_eq!(first, VALUES[1..]);
  let mut second = values_at(1);
  second.sort_unstable();
  assert_eq!(second, VALUES);
  assert_eq!(all[17], Variant::Cut { at: 1 });
  assert_eq!(variants(&bytes, &[]).count(), 0);
  assert_eq!(variants(&bytes, &[2]).count(), 0);
}

#[test]
fn a_variant_applies_to_one_copy_which_it_gives_back_and_names_itself() {
  let original = [0x10, 0x20, 0x30];
  let mut bytes = original;
  assert_eq!(*Variant::Cut { at: 0 }.apply(&mut bytes), []);
  assert_eq!(*Variant::Cut { at: 3 }.apply(&mut bytes), original);
  assert_eq!(*Variant::Cut { at: 4 }.apply(&mut bytes), original);
  assert_eq!(
    *Variant::BitFlip { at: 1, bit: 7 }.apply(&mut bytes),
    [0x10, 0xa0, 0x30]
  );
  assert_eq!(bytes, original);
  {
    let applied = Variant::Value { at: 2, value: 0x64 }.apply(&mut bytes);
    assert_eq!(*applied, [0x10, 0x20, 0x64]);
    assert_eq!(applied.len(), 3);
  }
  assert_eq!(bytes, original);
  assert_eq!(*Variant::Value { at: 3, value: 0x64 }.apply(&mut bytes), original);
  assert_eq!(*Variant::BitFlip { at: 3, bit: 0 }.apply(&mut bytes), original);
  assert_eq!(bytes, original);
  assert_eq!(Variant::Cut { at: 12 }.to_string(), "cut at 12");
  assert_eq!(Variant::BitFlip { at: 12, bit: 3 }.to_string(), "flip of bit 3 at 12");
  assert_eq!(Variant::Value { at: 12, value: 1 }.to_string(), "value 0x01 at 12");
}

#[test]
fn a_mutation_gives_its_byte_back_when_a_probe_of_it_panics() {
  let mut bytes = vec![0x00; 4];
  let unwound = panic::catch_unwind(panic::AssertUnwindSafe(|| {
    let applied = Variant::Value { at: 2, value: 0xff }.apply(&mut bytes);
    assert_eq!(*applied, [0x00, 0x00, 0xff, 0x00]);
    panic!("a probe that panics");
  }));
  assert!(unwound.is_err());
  assert_eq!(bytes, [0x00; 4]);
}
