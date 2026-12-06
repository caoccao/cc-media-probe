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

//! Every fixture, the other representations included, is identified as its entry, alone, at its level, from bytes in
//! memory, from a seekable reader and from a forward-only reader, which reads the fixture within its pinned prefix; and
//! no other rule matches a fixture, whether the input's end or a limit ends it, the matrix of every fixture against
//! every other rule (plan Phase 3, task 18).

use super::fixtures::{all, primary};
use super::support::{detected, forward, identified, seekable};
use crate::Format;
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Held;
use crate::detect::inventory::{FAMILIES, INVENTORY};
use crate::detect::judgment::{judge_entry, judge_family};

#[test]
fn identifies_every_fixture_as_its_entry_alone_through_every_reader() {
  for fixture in all() {
    let expected = Some((fixture.format.clone(), fixture.confidence));
    let label = format!("{} ({})", fixture.format, fixture.label);
    assert_eq!(identified(&detected(&fixture.bytes)), expected, "{label}");
    assert_eq!(identified(&seekable(&fixture.bytes)), expected, "{label} seekable");
    assert_eq!(identified(&forward(&fixture.bytes)), expected, "{label} forward-only");
  }
}

#[test]
fn has_a_fixture_for_every_entry_with_a_rule() {
  let with_rules: Vec<&Format> = INVENTORY
    .iter()
    .filter(|entry| entry.rule.is_some())
    .map(|entry| &entry.format)
    .collect();
  let fixtures: Vec<Format> = primary().into_iter().map(|fixture| fixture.format).collect();
  assert_eq!(fixtures.iter().collect::<Vec<_>>(), with_rules);
  assert_eq!(with_rules.len(), 43);
}

#[test]
fn reads_each_fixture_once_from_bytes_in_memory() {
  for fixture in all() {
    let detection = detected(&fixture.bytes);
    let read = detection.usage().bytes_read();
    assert!(
      read <= u64::try_from(fixture.bytes.len()).unwrap(),
      "{} ({}) read {read}",
      fixture.format,
      fixture.label
    );
  }
}

#[test]
fn finds_no_fixture_that_another_rule_matches_whether_the_input_ends_or_a_limit_cuts_it() {
  let mut crossings = Vec::new();
  for fixture in all() {
    let length = fixture.bytes.len();
    for held in [
      Held::holding(&fixture.bytes, Some(length), None),
      Held::holding(&fixture.bytes, None, None),
    ] {
      for other in (0..INVENTORY.len()).filter(|other| *other != fixture.entry()) {
        let judged = judge_entry(other, &held).map(|judgment| judgment.evaluation);
        if matches!(judged, Some(Evaluation::Match(_))) {
          crossings.push(format!(
            "{} ({}): {}",
            fixture.format, fixture.label, INVENTORY[other].format
          ));
        }
      }
      for (index, family) in FAMILIES.iter().enumerate() {
        let judged = judge_family(index, &held).map(|judgment| judgment.evaluation);
        if matches!(judged, Some(Evaluation::Family(_))) {
          crossings.push(format!("{} ({}): {:?}", fixture.format, fixture.label, family.family));
        }
      }
    }
  }
  assert_eq!(crossings, Vec::<String>::new());
}
