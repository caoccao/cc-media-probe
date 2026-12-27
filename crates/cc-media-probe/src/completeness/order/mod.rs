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

//! The order in which a probe recorded the reasons that a result gives, and what it tells of companion lookup, whose
//! requests are made one after another (`api.md` sections 5.3 and 13).
//!
//! The reviews of plan revisions 286 to 295 found, one by one, results whose order no probe can have, each by a chain
//! of events that no rule of two of them told. So there is one check of the order. `course` takes every event that a
//! result tells of, and of each two of which one must have come first, which one. `graph` says whether all of that can
//! hold at once, which it can unless a chain of them leads back to its start. `headers` adds those of the headers, and
//! `ends` what ended lookup. `stops` adds the parts that each limit stopped, `settle` says which of them only a reason
//! more explains that was counted, `spots` where that one can stand, and `tries` how much of all that is tried.

mod course;
mod ends;
mod graph;
mod headers;
mod settle;
mod spots;
mod stops;
mod tries;

pub(crate) use course::{Course, Evidence, Streams};
pub(crate) use settle::Counted;
pub(crate) use tries::Tries;
