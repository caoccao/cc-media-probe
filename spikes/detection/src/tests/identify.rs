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

//! Every fixture, the other representations included, is identified as its entry, alone, at its promised level.

use super::fixtures::{all, primary};
use super::support::{detect, entry};
use crate::{INVENTORY, Outcome};

#[test]
fn identifies_every_fixture_as_its_entry_alone() {
  for fixture in all() {
    let expected = Outcome::Identified {
      entry: entry(fixture.name),
      level: fixture.level,
    };
    assert_eq!(detect(&fixture.bytes), expected, "{} ({})", fixture.name, fixture.label);
  }
}

#[test]
fn has_a_primary_fixture_for_every_entry_with_a_rule() {
  let with_rules: Vec<&str> = INVENTORY
    .iter()
    .filter(|item| item.rule.is_some())
    .map(|item| item.name)
    .collect();
  let fixtures: Vec<&str> = primary().iter().map(|fixture| fixture.name).collect();
  assert_eq!(fixtures, with_rules);
  assert_eq!(with_rules.len(), 49);
}

#[test]
fn counts_the_cuts_that_the_prefix_classes_try() {
  let fixtures = all();
  let cuts: usize = fixtures.iter().map(|fixture| fixture.bytes.len()).sum();
  println!("{} fixtures, {cuts} cuts in each of the three classes", fixtures.len());
  assert!(cuts > 10_000);
}
