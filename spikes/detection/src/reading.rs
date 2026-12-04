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

//! Detection over a source (section 5.1 of the proposal): every rule judged over the bytes held, the ranges that the
//! rules that wait lacked asked for, in the inventory's order and then the families', and the rules judged again,
//! until a pass learns nothing; then the outcome of the bytes held. A rule reads its bytes wherever they lie, and the
//! source's reader and the allowance decide which it gets.

use crate::classify::{Judgment, classify, judge_entry, judge_family};
use crate::evaluation::Evaluation;
use crate::input::{Hints, Input};
use crate::inventory::{FAMILIES, INVENTORY};
use crate::outcome::Outcome;
use crate::source::Source;

/// The ranges that a judgment that waits lacked, a range read on to the length that it waits for; where the rule
/// kept no miss, the bytes from the first that it lacks to that length.
fn wanted(judgment: &Judgment) -> Vec<(usize, usize)> {
  let Evaluation::Pending(length) = judgment.evaluation else {
    return Vec::new();
  };
  let length = usize::try_from(length).unwrap_or(usize::MAX);
  let range = |from: usize, to: Option<usize>| (from, to.unwrap_or(length).max(from.saturating_add(1)));
  if judgment.misses.is_empty() {
    return vec![range(judgment.frontier, None)];
  }
  judgment.misses.iter().map(|miss| range(miss.from, miss.to)).collect()
}

/// The ranges that the rules that wait over `input` lacked, in the inventory's order and then the families'.
fn requests(input: &Input) -> Vec<(usize, usize)> {
  let entries = (0..INVENTORY.len()).filter_map(|index| judge_entry(index, input));
  let families = (0..FAMILIES.len()).filter_map(|index| judge_family(index, input));
  entries.chain(families).flat_map(|judgment| wanted(&judgment)).collect()
}

/// The outcome of detection over `source` with `hints`.
pub fn detect(source: &mut Source, hints: &Hints) -> Outcome {
  loop {
    let requests = requests(&source.input());
    let mut learned = false;
    for (from, to) in requests {
      learned |= source.read(from, to);
    }
    if !learned {
      return classify(&source.input(), hints);
    }
  }
}
