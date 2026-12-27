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

//! The recording of a probe's parts that every format's walk shares (plan section 8.3; `api.md` section 5.3), as the
//! maintainer chose at plan Phase 3, task 13, on 2026-12-01: `Shortfalls`, the reasons that each part fell short with
//! the limits that stopped one and what was counted and not kept; the status of every part, from those reasons and
//! the `Baseline` that a format states; the completeness and the fixed-size record that a report or an error keeps;
//! and what a probe records of detection, with the same recorder.
//!
//! The toy format's walker is its first caller, and detection, whose errors keep what it recorded, the first in the
//! published build, from plan Phase 3, task 18; what only the toy walker records stays compiled for repository builds
//! and fuzzing alone until a format of the published build walks a file. A part, a state
//! or an ending that no walk of this build reaches joins with its first caller, as the maintainer chose the same day:
//! the reasons of a stream and the header states other than `identified` with the header assembler of task 16, and
//! the companions that a resolver completes or cuts short with plan Phase 14.

mod building;
mod charging;
mod detection;
mod recorded;
mod shortfalls;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod statuses;
mod stream_reasons;

pub(crate) use detection::insufficient_reason;
pub(crate) use recorded::{Listing, RecordedReason};
pub(crate) use shortfalls::Shortfalls;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use statuses::Baseline;

#[cfg(test)]
mod tests;
