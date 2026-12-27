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

//! Which configuration names the build had, so that a fuzz target can tell a fuzz build from a repository build
//! (`docs/design/test-kit.md` section 6.3). cargo-fuzz passes `--cfg fuzzing` in `RUSTFLAGS`, which Cargo takes in
//! place of the repository marker of the root `.cargo/config.toml`, so a fuzz build has `fuzzing` and no marker.
//! Plan Phase 3, task 20, adds it.

/// The configuration names of a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration {
  fuzzing: bool,
  repository: bool,
}

impl Configuration {
  /// Whether `cfg(fuzzing)` was set, as cargo-fuzz sets it for every crate that it builds.
  #[must_use]
  pub fn fuzzing(self) -> bool {
    self.fuzzing
  }

  /// Whether the repository marker was set, as the root `.cargo/config.toml` sets it.
  #[must_use]
  pub fn repository(self) -> bool {
    self.repository
  }

  /// Whether this is a fuzz build: `fuzzing` without the repository marker.
  #[must_use]
  pub fn is_fuzz_build(self) -> bool {
    self.fuzzing && !self.repository
  }
}

/// The configuration names of this build.
#[must_use]
pub fn configuration() -> Configuration {
  Configuration {
    fuzzing: cfg!(fuzzing),
    repository: cfg!(cc_media_probe_repository),
  }
}

#[cfg(test)]
mod tests {
  use super::{Configuration, configuration};

  #[test]
  fn a_repository_build_has_the_marker_and_no_fuzzing() {
    let built = configuration();
    assert_eq!((built.fuzzing(), built.repository()), (false, true));
    assert!(!built.is_fuzz_build());
    let fuzz = Configuration {
      fuzzing: true,
      repository: false,
    };
    assert!(fuzz.is_fuzz_build());
  }
}
