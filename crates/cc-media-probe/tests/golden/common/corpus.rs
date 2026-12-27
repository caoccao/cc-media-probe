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

//! The corpus that the seed check writes when the environment variable `CC_MEDIA_PROBE_WRITE_CORPUS` asks for it,
//! after every seed passed (plan section 9.5, `docs/design/test-kit.md` section 6.4): each seed in its target's input
//! encoding, in `fuzz/corpus/<target>/`, as `seed.<format>.<name>` for a whole fixture and
//! `seed.<format>.<name>.<region>` for a region. Fixture names never hold `.`, so no two seeds share a file.
//!
//! Before it removes or writes anything, the writer checks every file that the seeds give: no two seeds share one,
//! and each name has at most the 255 bytes that most file systems allow, which a fixture's name that fits its
//! expectations' files can pass by its region's number, as the review of plan Phase 3, task 20, found; the corpus and
//! each target's folder are real folders or none yet, never a symbolic link, which would take the writer out of the
//! corpus. A file that starts with `seed.` is the writer's: one that no seed writes any more is removed, and every
//! other file, such as the inputs that the fuzzer found, is kept. A corpus that does not exist yet is empty; any other
//! error of the listing fails the writer with its path, so that an unreadable folder never keeps stale seeds unseen.
//!
//! Each seed is written whole to a new file of this process in the corpus's root, which no target reads, and then
//! renamed over the entry at its path, which replaces a symbolic link there rather than following it (POSIX
//! `rename`), and which every reader sees as the old entry or the new file, never as none. So writers that run at
//! once, as two fuzz runs' seed checks do, each publish whole files, and a file that another writer removed first is
//! removed: the second review of plan Phase 3, task 20, found that one writer created a seed's file between another's
//! removal of it and its creation, and the maintainer chose on 2026-12-08 to publish atomically rather than take a
//! lock. A writer that stops midway can leave its file in the root, where no target reads it.
//!
//! Windows removes a file only once the last handle to it closes, and refuses to open, remove or replace the file
//! until then (the remarks of `DeleteFileW`), which the standard library's `remove_file` calls there. So a writer
//! that removes a stale seed while another writer's removal of it is pending, or that renames over a seed that another
//! writer is replacing, is refused there, as the gate review of revision 156 read seven of eight writers fail on both
//! Windows runners. On Windows, a refusal is taken for such a pending removal and the operation is tried again until
//! it succeeds or the file is gone, for at most ten seconds, after which the refusal fails the writer with its path.

use std::collections::BTreeSet;
use std::fs::{self, DirEntry, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// The variable that makes the seed check write the corpus.
pub const WRITE_CORPUS: &str = "CC_MEDIA_PROBE_WRITE_CORPUS";
/// The most bytes of a file's name that most file systems allow.
pub const LONGEST_FILE_NAME: usize = 255;
/// The prefix of the files that the writer owns.
const PREFIX: &str = "seed.";
/// The prefix of the file that a writer writes a seed to before it renames it into place, which is no seed's, so
/// that no writer removes another's, and which this process's number and a count of its files follow.
const WRITING_PREFIX: &str = ".writing.";

/// How long an operation on a file is tried again while Windows refuses it for a removal that is pending.
const PENDING_REMOVAL: Duration = Duration::from_secs(10);
/// The pause before an operation that Windows refused is tried again.
const RETRY_PAUSE: Duration = Duration::from_millis(1);

/// The files that this process wrote, which number the next.
static WRITTEN: AtomicUsize = AtomicUsize::new(0);

/// A checked seed: its target's name, its own name and its input.
pub struct Checked {
  /// The target's name, the folder of the seed.
  pub target: &'static str,
  /// The seed's name, such as `toy/setup-and-parameters#1`.
  pub name: String,
  /// The input, in the target's encoding.
  pub input: Vec<u8>,
}

/// Whether the corpus is written in this run.
pub fn writing() -> bool {
  std::env::var_os(WRITE_CORPUS).is_some()
}

/// The fuzz workspace, `fuzz/` at the repository's root.
pub fn fuzz_workspace() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("fuzz")
}

/// The file name of the seed `name`: `seed.` and the name with `.` in place of `/` and `#`.
pub fn file_name(name: &str) -> String {
  format!("{PREFIX}{}", name.replace(['/', '#'], "."))
}

/// The files that `seeds` give below `corpus`, each checked: no two seeds share one, and no name is longer than a
/// file system allows. The seed check calls it whether or not it writes, so that a fixture's name that no corpus can
/// hold fails every run.
pub fn planned(corpus: &Path, seeds: &[Checked]) -> BTreeSet<PathBuf> {
  let mut paths = BTreeSet::new();
  for seed in seeds {
    let name = file_name(&seed.name);
    let path = corpus.join(seed.target).join(&name);
    assert!(
      name.len() <= LONGEST_FILE_NAME,
      "{}: a name of {} bytes, beyond the {LONGEST_FILE_NAME} that most file systems allow; the seed {} needs a \
       shorter fixture name",
      path.display(),
      name.len(),
      seed.name
    );
    assert!(paths.insert(path.clone()), "{}: two seeds write it", path.display());
  }
  paths
}

/// Writes `seeds` below `corpus`, and removes each file of the writer that no seed writes, once every file and folder
/// that it would write passed its checks.
pub fn write(corpus: &Path, seeds: &[Checked]) {
  let paths = planned(corpus, seeds);
  real_folder_or_none(corpus);
  let targets: BTreeSet<&str> = seeds.iter().map(|seed| seed.target).collect();
  for target in &targets {
    real_folder_or_none(&corpus.join(target));
  }
  for target in entries(corpus) {
    let is_folder = target
      .file_type()
      .unwrap_or_else(|error| panic!("{}: {error}", target.path().display()))
      .is_dir();
    if !is_folder {
      continue;
    }
    for file in entries(&target.path()) {
      let owned = file.file_name().to_str().is_some_and(|name| name.starts_with(PREFIX));
      if owned && !paths.contains(&file.path()) {
        remove(&file.path());
      }
    }
  }
  for seed in seeds {
    let target = corpus.join(seed.target);
    fs::create_dir_all(&target).unwrap_or_else(|error| panic!("{}: {error}", target.display()));
    publish(corpus, &target.join(file_name(&seed.name)), &seed.input);
  }
}

/// Fails with the path of `folder` unless it is a real folder or does not exist: a symbolic link, even to a folder,
/// or a file fails.
fn real_folder_or_none(folder: &Path) {
  match fs::symlink_metadata(folder) {
    Ok(metadata) => assert!(
      metadata.is_dir(),
      "{}: a folder of the corpus is a real folder, never a symbolic link, which the writer would follow out of \
       the corpus",
      folder.display()
    ),
    Err(error) if error.kind() == ErrorKind::NotFound => {}
    Err(error) => panic!("{}: {error}", folder.display()),
  }
}

/// Writes `input` whole to a new file of this process in `corpus`, and renames it over the entry at `path`: the
/// seed's old file, one that another writer published, or a symbolic link, which is replaced, never followed. A file
/// of the same name that an earlier process of the same number left is removed first, since no writer that runs now
/// has that name.
fn publish(corpus: &Path, path: &Path, input: &[u8]) {
  let count = WRITTEN.fetch_add(1, Ordering::Relaxed);
  let written = corpus.join(format!("{WRITING_PREFIX}{}.{count}", process::id()));
  remove(&written);
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(&written)
    .unwrap_or_else(|error| panic!("{}: {error}", written.display()));
  file
    .write_all(input)
    .unwrap_or_else(|error| panic!("{}: {error}", written.display()));
  drop(file);
  settled(|| fs::rename(&written, path)).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

/// The result of `operation` on a file, tried again on Windows while it is refused, as it is while another writer's
/// removal of the file is pending, until it succeeds, fails otherwise, or has been refused for `PENDING_REMOVAL`.
/// Elsewhere a removal takes the file's name at once (POSIX `unlink`), so a refusal is final.
pub fn settled<Value>(mut operation: impl FnMut() -> io::Result<Value>) -> io::Result<Value> {
  let started = Instant::now();
  loop {
    match operation() {
      Err(error)
        if cfg!(windows) && error.kind() == ErrorKind::PermissionDenied && started.elapsed() < PENDING_REMOVAL =>
      {
        thread::sleep(RETRY_PAUSE);
      }
      result => return result,
    }
  }
}

/// Removes the file at `path`, where one is: another writer may have removed it first, or may be removing it.
fn remove(path: &Path) {
  match settled(|| fs::remove_file(path)) {
    Ok(()) => {}
    Err(error) if error.kind() == ErrorKind::NotFound => {}
    Err(error) => panic!("{}: {error}", path.display()),
  }
}

/// The entries of `folder`, none for a folder that does not exist; any other error fails with the path.
fn entries(folder: &Path) -> Vec<DirEntry> {
  let listing = match fs::read_dir(folder) {
    Ok(listing) => listing,
    Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
    Err(error) => panic!("{}: {error}", folder.display()),
  };
  listing
    .map(|entry| entry.unwrap_or_else(|error| panic!("{}: {error}", folder.display())))
    .collect()
}
