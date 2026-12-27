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

//! A folder of inputs for one test, below Cargo's temporary folder of the integration tests, whose content Cargo
//! leaves to the tests. Each folder is new: its name holds the test's name, the process's identifier and a number
//! that the process counts, and it is created only where nothing exists yet, so that concurrent runs of the tests
//! never share a folder or remove another's. A test removes its own folder when it ends, and no other. The binary
//! runs in it, so that the tests name their inputs by relative ASCII paths, which display alike on every platform
//! (`docs/design/cli.md` section 10).

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

/// The number of the next folder that this process tries.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// The folder of one test, removed when the test ends.
pub(crate) struct Folder {
  path: PathBuf,
}

impl Folder {
  /// A new, empty folder for the test `name`.
  pub(crate) fn new(name: &str) -> Folder {
    let parent = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli");
    fs::create_dir_all(&parent).unwrap();
    loop {
      let number = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
      let path = parent.join(format!("{name}-{}-{number}", process::id()));
      match fs::create_dir(&path) {
        Ok(()) => return Folder { path },
        // A run that ended before it could remove its folder left this name taken; the next number is tried.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => panic!("{}: {error}", path.display()),
      }
    }
  }

  /// The folder's path.
  pub(crate) fn path(&self) -> &Path {
    &self.path
  }

  /// Writes the file `name` with `bytes`, and gives the folder back.
  pub(crate) fn with(self, name: &str, bytes: &[u8]) -> Folder {
    fs::write(self.path.join(name), bytes).unwrap();
    self
  }

  /// The error of opening `name`, which does not exist in the folder: the operating system's own message and code,
  /// which the snapshot of a missing input holds as placeholders.
  pub(crate) fn missing(&self, name: &str) -> io::Error {
    self.missing_os(OsStr::new(name))
  }

  /// The error of opening `name`, which does not exist in the folder, for a name that need not be valid Unicode.
  pub(crate) fn missing_os(&self, name: &OsStr) -> io::Error {
    fs::File::open(self.path.join(name)).unwrap_err()
  }
}

impl Drop for Folder {
  fn drop(&mut self) {
    // A folder that cannot be removed stays behind and fails no test: the next run takes another name.
    let _ignored = fs::remove_dir_all(&self.path);
  }
}
