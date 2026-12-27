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

//! The truncation and mutation sweeps of plan section 9.2 (`sweep.rs`), a test binary without a test harness, since
//! the measured peak's allocator counts globally, as the measured peak's own binary does. The fixtures' prober and the
//! toy format exist in repository builds alone, so each module is compiled there alone, and another build runs
//! nothing. A test target is compiled with `cfg(test)` with or without the harness, so the modules are test code,
//! which may unwrap and panic, as the lint configuration allows tests. `node scripts/check.ts` runs it in release,
//! since `test = false` keeps it out of every run that does not name it (plan Phase 3, task 19).

#[cfg(test)]
mod checks;
#[cfg(test)]
mod conditions;
#[cfg(test)]
mod panics;
#[cfg(test)]
mod probes;
#[cfg(test)]
mod sweep;
#[cfg(test)]
mod watchdog;

fn main() {
  #[cfg(cc_media_probe_repository)]
  sweep::run();
}
