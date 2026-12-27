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

//! The test kit of `cc-media-probe` (plan section 7.1). It uses the standard library only and never depends on the
//! library, so it gives bytes and standard-library readers only:
//! - [`syntax`]: the text format of hand-annotated hex fixtures and its assembler (`docs/design/test-kit.md`
//!   section 2);
//! - [`fixture`]: the fixtures read by name from `fixtures/<format>/<name>.hex`, the layout of that folder, and
//!   the places of each fixture's expectations (sections 2 and 4.1);
//! - [`builder`]: the byte and bit writers that specifications' syntax tables are written with, the removal of
//!   start-code emulation from a NAL unit's payload, and the toy format's builders (section 5);
//! - [`readers`]: a reader that counts what it is asked for, and one that cuts its reads at fixed bytes and fails
//!   on purpose (section 5);
//! - [`sweep`]: the truncation and mutation harness, the places of a fixture's bytes that it sweeps and the variants
//!   of the bytes there, which the library's `robustness` test target probes (plan section 9.2);
//! - [`generated`]: the paths of the generated test files below `target/test-files/` and of their recipes (plan
//!   section 9.1, `docs/guide/test-files.md`).
//!
//! Each fixture gives its seeds by name too, which the seed check of plan Phase 3, task 20, runs (section 6.1).
//! Later tasks add the container builders as their formats arrive.

pub mod builder;
pub mod fixture;
pub mod generated;
pub mod readers;
pub mod sweep;
pub mod syntax;
