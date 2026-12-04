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

//! The matrix of every fixture against every rule: the pairs of entries whose rules both match one fixture, which are
//! the ties that the inventory's order would break, and the families that a fixture matches.

use super::fixtures::all;
use super::support::{LIMIT, entry};
use crate::{Cut, Evaluation, FAMILIES, INVENTORY, Input, evaluate_entry, evaluate_family};

/// Every entry whose rule matches the fixture of another, as (fixture, entry), and every family that a fixture
/// matches.
fn crossings(cut: Cut) -> Vec<(String, String)> {
  let mut found = Vec::new();
  for fixture in all() {
    let index = entry(fixture.name);
    let input = Input::new(&fixture.bytes, cut);
    for (other, item) in INVENTORY.iter().enumerate() {
      if other != index && matches!(evaluate_entry(other, &input), Some(Evaluation::Match(_))) {
        found.push((INVENTORY[index].name.to_owned(), item.name.to_owned()));
      }
    }
    for (family, known) in FAMILIES.iter().enumerate() {
      if matches!(evaluate_family(family, &input), Some(Evaluation::Family(_))) {
        found.push((INVENTORY[index].name.to_owned(), format!("{:?}", known.family)));
      }
    }
  }
  found
}

#[test]
fn finds_no_fixture_that_another_rule_matches() {
  let found = crossings(Cut::InputEnd);
  println!("crossings of the whole fixtures: {found:?}");
  assert_eq!(found, Vec::<(String, String)>::new());
}

#[test]
fn finds_no_crossing_where_a_limit_ends_the_bytes() {
  assert_eq!(crossings(LIMIT), Vec::<(String, String)>::new());
}
