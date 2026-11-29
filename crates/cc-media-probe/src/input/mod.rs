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

//! The input layer (plan section 7.2): the internal positional source that every walker reads, the same for every
//! input (D8), the executor that drives an async walker over a source that never waits, and the probe's budget (D16,
//! plan section 7.5).
//!
//! Plan Phase 3, task 5, holds bytes in memory as the one source, which the toy walker reads, and the counters that
//! bound a walk. Task 6 adds the adapters of every input of the public API, the block cache and the forward-only
//! window, and task 7 the rest of the budget. Until task 6 connects the public entry points, only the toy walker
//! reads the layer, so it is compiled in repository builds and for fuzzing alone, as the walker is.

mod budget;
mod constants;
mod fill;
mod internal;
mod memory;
mod poll_once;

pub(crate) use budget::Budget;
pub(crate) use fill::{Filled, Progress, fill, fill_now, fill_rest};
pub(crate) use internal::InternalSource;
pub(crate) use memory::Memory;
pub(crate) use poll_once::poll_once;
