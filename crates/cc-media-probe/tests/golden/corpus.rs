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

//! The tests of the corpus that the seed check writes (`common/corpus.rs`, `docs/design/test-kit.md` section 6.4):
//! each seed's file name, the fuzzer's inputs kept, two seeds of one file and a name that no file system holds
//! refused before anything is removed, a symbolic link never followed, writers that run at once on one corpus, an
//! unreadable folder named, and an operation that Windows refuses tried again. Each test writes into a folder of its
//! own, which no concurrent run shares, as the review of plan Phase 3, task 20, asked, which read four runs at a time
//! delete each other's corpus; its second review found that writers on one corpus, as two fuzz runs' seed checks are,
//! failed each other, and the gate review of revision 156 found them fail each other on Windows.

use std::fs;
use std::io;
use std::panic::{self, UnwindSafe};
use std::path::Path;
use std::sync::Barrier;
use std::thread;

use crate::common::corpus::{self, Checked, file_name};
use crate::folder::case_folder;

/// A seed of `target` named `name`, whose input is its name.
fn seed(target: &'static str, name: &str) -> Checked {
  Checked {
    target,
    name: name.to_owned(),
    input: name.as_bytes().to_vec(),
  }
}

/// The message of the panic that `call` ends with.
fn panic_message(call: impl FnOnce() + UnwindSafe) -> String {
  let payload = panic::catch_unwind(call).unwrap_err();
  payload.downcast::<String>().map_or_default(|message| *message)
}

/// The names of the entries of `folder`, sorted.
fn listed(folder: &Path) -> Vec<String> {
  let mut names: Vec<String> = fs::read_dir(folder)
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect();
  names.sort();
  names
}

#[test]
fn the_corpus_names_each_seed_once_and_keeps_the_fuzzers_inputs() {
  assert_eq!(file_name("test/sample#1"), "seed.test.sample.1");
  assert_eq!(file_name("test/sample-1"), "seed.test.sample-1");
  let folder = case_folder();
  let corpus = folder.path.join("corpus");
  corpus::write(&corpus, &[seed("toy", "test/old"), seed("toy", "test/sample#1")]);
  let found = corpus.join("toy").join("0123456789abcdef0123456789abcdef01234567");
  fs::write(&found, b"found").unwrap();
  fs::write(corpus.join("stray-file"), b"kept").unwrap();
  fs::write(corpus.join("toy").join("seed.test.sample.1"), b"older").unwrap();
  corpus::write(&corpus, &[seed("toy", "test/sample#1"), seed("toy", "test/sample-1")]);
  assert_eq!(
    listed(&corpus.join("toy")),
    [
      "0123456789abcdef0123456789abcdef01234567",
      "seed.test.sample-1",
      "seed.test.sample.1"
    ]
  );
  assert_eq!(
    fs::read(corpus.join("toy").join("seed.test.sample.1")).unwrap(),
    b"test/sample#1"
  );
  assert!(corpus.join("stray-file").is_file());
  assert_eq!(listed(&corpus), ["stray-file", "toy"]);
}

#[test]
fn writers_that_run_at_once_on_one_corpus_each_publish_whole_seeds() {
  let folder = case_folder();
  let corpus = folder.path.join("corpus");
  let stale: Vec<_> = (0..50)
    .map(|index| corpus.join("toy").join(format!("seed.test.stale-{index}")))
    .collect();
  fs::create_dir_all(corpus.join("toy")).unwrap();
  let seeds: Vec<Checked> = (0..40)
    .map(|index| {
      seed(
        if index % 2 == 0 { "toy" } else { "probe" },
        &format!("test/sample#{index}"),
      )
    })
    .collect();
  // Eight writers start together and write the same seeds ten times each, as eight fuzz runs' seed checks would,
  // each after fifty stale seeds that every writer removes, so that two writers remove one file. A stale seed is
  // written as the writer waits for a removal that is pending, which Windows refuses until it ends, as the gate
  // review of revision 156 read seven of eight writers fail there.
  let writers = 8;
  let start = Barrier::new(writers);
  let finished: Vec<bool> = thread::scope(|scope| {
    let handles: Vec<_> = (0..writers)
      .map(|_| {
        scope.spawn(|| {
          start.wait();
          for _ in 0..10 {
            for path in &stale {
              corpus::settled(|| fs::write(path, b"stale")).unwrap();
            }
            corpus::write(&corpus, &seeds);
          }
        })
      })
      .collect();
    handles.into_iter().map(|handle| handle.join().is_ok()).collect()
  });
  assert_eq!(finished, [true; 8]);
  corpus::write(&corpus, &seeds);
  assert!(stale.iter().all(|path| !path.exists()));
  for seed in &seeds {
    let path = corpus.join(seed.target).join(file_name(&seed.name));
    assert_eq!(fs::read(&path).unwrap(), seed.input, "{}", path.display());
  }
  assert_eq!(listed(&corpus), ["probe", "toy"]);
  assert_eq!(listed(&corpus.join("toy")).len(), 20);
}

#[test]
fn a_refusal_is_tried_again_on_windows_alone() {
  // Two refusals, then success: Windows takes each refusal for another writer's removal that is pending, while
  // elsewhere the first refusal is the result.
  let mut calls = 0;
  let result = corpus::settled(|| {
    calls += 1;
    if calls <= 2 {
      Err(io::Error::from(io::ErrorKind::PermissionDenied))
    } else {
      Ok(calls)
    }
  });
  if cfg!(windows) {
    assert_eq!(result.unwrap(), 3);
  } else {
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(calls, 1);
  }
  // Any other error is the result at once, on every platform.
  let mut calls = 0;
  let result: io::Result<()> = corpus::settled(|| {
    calls += 1;
    Err(io::Error::from(io::ErrorKind::NotFound))
  });
  assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
  assert_eq!(calls, 1);
}

#[test]
fn two_seeds_of_one_file_are_refused_before_anything_is_written() {
  let folder = case_folder();
  let corpus = folder.path.join("corpus");
  let message = panic_message(|| corpus::write(&corpus, &[seed("toy", "test/sample"), seed("toy", "test/sample")]));
  assert!(message.ends_with("two seeds write it"), "{message}");
  assert!(!corpus.exists());
}

#[test]
fn a_name_that_no_file_system_holds_fails_the_writer_before_anything_is_removed() {
  let folder = case_folder();
  let corpus = folder.path.join("corpus");
  let old = corpus.join("detection").join("seed.test.old");
  fs::create_dir_all(old.parent().unwrap()).unwrap();
  fs::write(&old, b"old").unwrap();
  // A fixture stem of 240 bytes fits its expectations' files, `<stem>.adapters.json` of 254 bytes, while its first
  // region's file, `seed.matroska.<stem>.1`, has 256, as the review of plan Phase 3, task 20, found.
  let long = format!("matroska/{}#1", "a".repeat(240));
  assert_eq!(file_name(&long).len(), 256);
  let seeds = [seed("probe", "test/new"), seed("detection", &long)];
  let message = panic_message(|| corpus::write(&corpus, &seeds));
  assert!(message.contains("a name of 256 bytes, beyond the 255"), "{message}");
  assert!(old.is_file());
  assert!(!corpus.join("probe").exists());
  let fits = format!("matroska/{}#1", "a".repeat(239));
  assert_eq!(corpus::planned(&corpus, &[seed("detection", &fits)]).len(), 1);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_in_the_corpus_is_never_followed() {
  use std::os::unix::fs::symlink;

  let folder = case_folder();
  let outside = folder.path.join("outside");
  let kept = outside.join("kept");
  fs::create_dir_all(&outside).unwrap();
  fs::write(&kept, b"kept").unwrap();
  let seeds = [seed("toy", "test/new"), seed("probe", "test/sample")];
  // A target's folder that links elsewhere fails the writer before it removes or writes anything.
  let linked_folder = folder.path.join("linked-folder");
  let old = linked_folder.join("probe").join("seed.test.old");
  fs::create_dir_all(old.parent().unwrap()).unwrap();
  fs::write(&old, b"old").unwrap();
  symlink(&outside, linked_folder.join("toy")).unwrap();
  let message = panic_message(|| corpus::write(&linked_folder, &seeds));
  assert!(message.contains("never a symbolic link"), "{message}");
  assert!(old.is_file());
  // So does a corpus that links elsewhere.
  let linked_corpus = folder.path.join("linked-corpus");
  symlink(&outside, &linked_corpus).unwrap();
  let message = panic_message(|| corpus::write(&linked_corpus, &seeds));
  assert!(message.contains("never a symbolic link"), "{message}");
  assert_eq!(listed(&outside), ["kept"]);
  // A seed's file that links elsewhere is replaced by the seed, and the file that it named keeps its bytes.
  let linked_file = folder.path.join("linked-file");
  let sample = linked_file.join("probe").join("seed.test.sample");
  fs::create_dir_all(sample.parent().unwrap()).unwrap();
  symlink(&kept, &sample).unwrap();
  corpus::write(&linked_file, &seeds);
  assert!(fs::symlink_metadata(&sample).unwrap().is_file());
  assert_eq!(fs::read(&sample).unwrap(), b"test/sample");
  assert_eq!(fs::read(&kept).unwrap(), b"kept");
  assert_eq!(listed(&outside), ["kept"]);
}

#[cfg(unix)]
#[test]
fn an_unreadable_folder_of_the_corpus_fails_the_writer_with_its_path() {
  use std::os::unix::fs::PermissionsExt;

  let folder = case_folder();
  let corpus = folder.path.join("corpus");
  let old = corpus.join("toy");
  fs::create_dir_all(&old).unwrap();
  fs::write(old.join("seed.test.old"), b"old").unwrap();
  fs::set_permissions(&old, fs::Permissions::from_mode(0o300)).unwrap();
  let readable = fs::read_dir(&old).is_ok();
  let seeds = [seed("probe", "test/new")];
  let written = panic::catch_unwind(|| corpus::write(&corpus, &seeds));
  fs::set_permissions(&old, fs::Permissions::from_mode(0o755)).unwrap();
  if readable {
    // A user who may read every folder, such as root, cannot make the fault.
    return;
  }
  let message = written.unwrap_err().downcast::<String>().unwrap();
  assert!(message.starts_with(&old.display().to_string()), "{message}");
}
