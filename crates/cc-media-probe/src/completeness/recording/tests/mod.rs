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

//! The recording that every format's walk shares, on its own: the reasons against the parts that a walk finds, the
//! limits that stopped one, the statuses from the reasons, a format's baseline and the streams' header states, and
//! the completeness and the record built from them (plan section 8.3; `api.md` section 5.3). Each completeness and
//! record that a test builds reads back through the strict reader with `serde`, as the review of plan Phase 3, task
//! 13, asked, which found tests that passed with records that reading refuses. A reason's detail is held only where a
//! counter pays for it, as its second review asked.

mod listing;
mod optional_memory;
mod records;
mod statuses;
mod streams;
mod support;
mod texts;
mod waiting_streams;
