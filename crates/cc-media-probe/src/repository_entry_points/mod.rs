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

//! The repository-only entry points (plan section 7.1; `docs/design/test-kit.md` section 7), compiled under the
//! repository marker alone, so that integration tests and benchmarks may use what they list and nothing else that
//! is private. A published build and a fuzz build have no marker, so the module is absent there and is no part of
//! the public API.
//!
//! Plan Phase 3, task 6, adds both entry points with the I/O layer: `with_toy_format`, which adds the toy format to
//! a prober's detection, and `with_source_counter`, which counts the reads of every source that the library opens
//! itself. Plan revision 359 adds `Consistent`, which checks that a probe of this version gives a record.

mod prober;
mod source_counter;

#[cfg(feature = "serde")]
pub use crate::consistency::Consistent;
pub use prober::{with_source_counter, with_toy_format};
pub use source_counter::{SourceCounter, SourceCounts};
