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

//! Detection (plan section 8.6; `api.md` section 8), from the inventory that G3.5 approved on 2026-12-06
//! (`docs/design/detection.md`): the bytes that detection holds and the reason for each that it lacks, the view of a
//! rule over them, the rules of the inventory's entries and of the families, the judgment of each rule and the outcome
//! of them all, with the hints and the rank, the reads over the internal source until a pass learns nothing, and what
//! detection gives `detect_*` and a probe. Plan Phase 3, task 18, writes it in four parts, as the maintainer chose at
//! G3.5: the first part has the engine and the certain signatures, the second the runs of the weak signatures, the
//! third the text rules, and the fourth the validation checks of the probed formats with the procedure of a probe's
//! candidates.

mod bits;
mod checks;
mod classify;
mod constants;
mod ebml_string;
mod entry;
mod evaluation;
mod fields;
mod held;
mod id3v2;
mod inventory;
mod judgment;
mod level;
mod outcome;
mod procedure;
mod progress;
mod reading;
mod refusals;
mod rules;
mod run;
mod slots;
mod view;

pub(crate) use classify::Hints;
pub(crate) use outcome::{detection_of, probe_ending};
pub(crate) use reading::{detect, probe_detection};

#[cfg(test)]
mod tests;
