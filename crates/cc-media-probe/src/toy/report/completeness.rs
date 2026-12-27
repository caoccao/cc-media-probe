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

//! The completeness of a toy report (`docs/design/toy-format.md` section 5), which the recording that every format's
//! walk shares builds (`completeness::Shortfalls`) from what the walk recorded and what the toy format states: the
//! tags complete where nothing cut them short, the chapters, the attachments and the timing not applicable, since
//! the format has none, and the companions not enabled as soon as the file expects one. Detection is complete. The
//! headers follow the streams' header states, each final until the header assembler of plan Phase 3, task 16, but
//! that of a `TCOD` stream whose packets are compressed, `compression_unavailable` without the `zlib` feature, which
//! leaves the headers incomplete, as the second review of task 14 found this said otherwise. A section that the
//! caller skipped is not requested (`api.md` section 4.3).

use crate::completeness::{Baseline, Completeness, LimitRecord, SectionStatus, TimingStatus};
use crate::model::Stream;
use crate::toy::walker::Walk;

/// The completeness of `walk`, whose report keeps the list of reasons and `streams`.
pub(crate) fn completeness(walk: &mut Walk, streams: &[Stream]) -> Completeness {
  let baseline = Baseline {
    tags: SectionStatus::Complete,
    chapters: SectionStatus::NotApplicable,
    attachments: SectionStatus::NotApplicable,
    timing: TimingStatus::NotApplicable,
    companions_expected: !walk.catalog.is_empty(),
  };
  let statuses = walk.shortfalls.statuses(baseline, streams);
  let omitted_diagnostics = walk.findings.omitted();
  walk
    .shortfalls
    .completeness(&mut walk.budget, statuses, omitted_diagnostics)
}

/// The record of `walk`, whose probe ends with an error before its stream inventory: the error keeps the record
/// alone, and the walk forwent each reason before the inventory, neither charged nor counted, as the review of plan
/// Phase 3, task 7, asked (`api.md` section 10.2).
pub(crate) fn error_record(walk: &Walk) -> LimitRecord {
  walk.shortfalls.record(&walk.budget, walk.findings.omitted())
}
