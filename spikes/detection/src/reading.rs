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
//! source's reader and the allowance decide which it gets. A probe over a source then runs the validation checks that
//! an ambiguous detection's candidates reach, each of which asks the source for the bytes that it lacks in the same way.

use crate::check::{Check, Position, State};
use crate::classify::{Judgment, classify, judge_entry, judge_family};
use crate::evaluation::Evaluation;
use crate::input::{Hints, Input};
use crate::inventory::{FAMILIES, INVENTORY};
use crate::outcome::Outcome;
use crate::probe::{Ending, concluded};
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

/// The check `check` over `source`, from its start, which asks the source for the bytes of each structure that it
/// lacks, within the limits, as the rules ask for theirs, and resumes at that structure once it holds them, with what
/// it found of the structure that encloses it, until a read learns nothing.
fn checked(source: &mut Source, check: Check) -> State {
  let mut position = Position::default();
  loop {
    let checked = check.run(&source.input(), position);
    position = checked.position();
    match checked.lacked {
      Some((from, to)) if source.read(from, to) => {}
      Some(_) | None => return checked.state,
    }
  }
}

/// How a probe of `source` with `hints` ends: detection, then the checks that an ambiguous detection's candidates
/// reach, which read only what a source can give again: wherever its bytes lie on a seekable source or in memory,
/// and the pinned prefix of a forward-only source (plan section 8.3).
pub fn probe_source(source: &mut Source, hints: &Hints) -> Ending {
  detect(source, hints);
  let detected = source.input();
  concluded(&detected, hints, &mut |check| checked(source, check))
}
