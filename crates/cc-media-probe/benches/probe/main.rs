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

//! The benchmark of plan section 9.2: the probe's cost per format on input in memory, a group for each format that
//! the library walks, of which plan Phase 3, task 20, adds the toy format's (`toy.rs`), as the maintainer chose on
//! 2026-12-08; each format's phase adds its own group. It runs with Criterion, `cargo bench --bench probe`, with one
//! codegen unit in the bench profile, as the I/O spike chose. The toy format exists in repository builds alone, so
//! its module is compiled there alone, and another build runs nothing. A bench target is compiled with `cfg(test)`
//! without the test harness too, so the module is test code, which may unwrap, as the lint configuration allows
//! tests.

#[cfg(test)]
mod toy;

fn main() {
  #[cfg(all(test, cc_media_probe_repository))]
  toy::run();
}
