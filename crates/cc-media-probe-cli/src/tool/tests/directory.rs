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

//! A directory that a test creates in the system's temporary directory and removes when it ends. It is created only
//! where nothing exists yet, as `std::env::temp_dir` asks of a directory that others may share, so nothing that
//! another run or another user left there can stand in it: a name inside it names no file until the test writes
//! one, wherever the tests run from.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

/// The number of the next directory that this process tries.
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

/// A directory of the test's own, removed when it is dropped.
pub(super) struct TemporaryDirectory {
  path: PathBuf,
}

impl TemporaryDirectory {
  /// A new, empty directory.
  pub(super) fn new() -> TemporaryDirectory {
    loop {
      let number = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
      let path = env::temp_dir().join(format!("cc-media-probe-cli-test-{}-{number}", process::id()));
      match fs::create_dir(&path) {
        Ok(()) => return TemporaryDirectory { path },
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => panic!("{}: {error}", path.display()),
      }
    }
  }

  /// The path of `name` inside the directory.
  pub(super) fn join(&self, name: impl AsRef<Path>) -> PathBuf {
    self.path.join(name)
  }
}

impl Drop for TemporaryDirectory {
  fn drop(&mut self) {
    // A directory that cannot be removed stays behind and fails no test: the next run takes another name.
    let _ignored = fs::remove_dir_all(&self.path);
  }
}
