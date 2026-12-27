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

//! The truncation and mutation harness of plan section 9.2 (plan Phase 3, task 19; `docs/design/test-kit.md`
//! section 5): the places of a fixture's bytes that it sweeps, and at each place the variants of the bytes, a cut
//! there, each of the byte's eight bits flipped, and the byte set to each of nine values, the boundaries of 8-bit
//! arithmetic, other than its own. The kit gives bytes alone; the library's `robustness` test target probes each
//! variant, as the maintainer chose on 2026-12-07.

mod constants;
mod places;
mod variant;

pub use places::places;
pub use variant::{Applied, Variant, variants};
