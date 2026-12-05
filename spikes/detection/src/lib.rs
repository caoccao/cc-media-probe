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

//! A disposable model of the detection inventory proposed for gate G3.5 (`docs/design/detection.md`): every entry's
//! rule over the bytes that detection reads, the four confidence levels, the outcomes of the prefix classes, the
//! file-name hints and the rank of the candidates. Its tests hold a minimal fixture of every entry, near misses, every
//! cut length of each fixture and the matrix of every fixture against every rule, which lists the pairs that tie.

mod bits;
mod check;
mod classify;
mod constants;
mod ebml_string;
mod entry;
mod evaluation;
mod fields;
mod id3v2;
mod input;
mod inventory;
mod level;
mod outcome;
mod probe;
mod progress;
mod reading;
mod rules;
mod run;
mod source;
mod view;

#[cfg(test)]
mod tests;

pub use check::{Check, Checked, Enclosing, Position, State, iso};
pub use classify::{
  Judgment, classify, entry_of_file_name, evaluate_entry, evaluate_family, judge_entry, judge_family, rank, rank_key,
};
pub use entry::{Entry, FamilyEntry, Rule};
pub use evaluation::Evaluation;
pub use input::{Counter, Cut, Hints, Input};
pub use inventory::{FAMILIES, INVENTORY};
pub use level::Level;
pub use outcome::{Candidate, Family, Format, Hint, HintOrigin, Outcome, Reason};
pub use probe::{Beside, Ending, Unchecked, Waiter, beside, check_of, concluded, ending, pinned_candidates, probed};
pub use progress::{Progress, RuleKey, Walker};
pub use reading::{detect, probe_source};
pub use source::{Kind, Read, Source};
pub use view::Miss;
