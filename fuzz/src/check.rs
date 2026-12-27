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

//! `check`, which runs an input through its target's entry point. cargo-fuzz passes `--cfg fuzzing` in `RUSTFLAGS`,
//! which Cargo takes in place of the repository marker of the root `.cargo/config.toml`, so the check asserts the
//! configuration on every input, as the fixture spike of G3.2 did. A panic of the library is a crash that libFuzzer
//! reports by itself; the outcome `mismatch` of a target that checks the code against a model of it is made one here
//! (`docs/design/test-kit.md` section 6.3).

use cc_media_probe::fuzzing_entry_points::{Target, configuration, run};

use crate::constants::{MISMATCH_FOUND, NOT_A_FUZZ_BUILD};

/// Runs `input`, in `target`'s input encoding, through the target's entry point.
///
/// # Panics
///
/// Panics in a build that is not a fuzz build, and where the target's code and its model disagree on the input,
/// which libFuzzer reports as a crash with the input that gave it.
pub fn check(target: Target, input: &[u8]) {
  let built = configuration();
  assert!(built.is_fuzz_build(), "{NOT_A_FUZZ_BUILD}: {built:?}");
  let reached = run(target, input);
  assert!(!reached.is_mismatch(), "{MISMATCH_FOUND}: {target:?}, {reached:?}");
}
