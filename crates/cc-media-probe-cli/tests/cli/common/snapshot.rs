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

//! The snapshots of the binary's runs, in `tests/snapshots/binary/<case>/`: `standard-output`, `standard-error`
//! and `status`, each compared byte for byte, an absent output file standing for an empty output. Where the bytes
//! hold text that the platform supplies, the file holds a placeholder that the test fills from an error that it
//! makes itself the same way, so that every byte is still compared (`docs/design/cli.md` section 10). With
//! `CC_MEDIA_PROBE_WRITE_SNAPSHOTS` set, the tests write each case's files instead of comparing them, with the
//! placeholders put back, and the diff is then reviewed.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::Outputs;
use super::cases::CASES;

/// The variable that writes the snapshots instead of comparing them.
const WRITE_VARIABLE: &str = "CC_MEDIA_PROBE_WRITE_SNAPSHOTS";

/// A placeholder of a snapshot and the text that it stands for on this platform and in this version.
pub(crate) struct Placeholder {
  /// The text of the snapshot.
  pattern: String,
  /// The text of the run.
  text: String,
}

impl Placeholder {
  /// The package's version, which every document's generator and `--version` carry.
  pub(crate) fn version() -> Placeholder {
    Placeholder::new("{{version}}", env!("CARGO_PKG_VERSION"))
  }

  /// The message of `error`, an error of a missing input, as the cause chain and standard error show it.
  pub(crate) fn not_found(error: &io::Error) -> Vec<Placeholder> {
    vec![
      Placeholder::new("{{not_found}}", error.to_string()),
      Placeholder::new(
        "\"operating_system_error_code\": \"{{not_found_code}}\"",
        format!("\"operating_system_error_code\": \"{}\"", error.raw_os_error().unwrap()),
      ),
    ]
  }

  /// The message of `error`, the error of a write to a closed pipe, as the line of an output failure shows it.
  pub(crate) fn closed_pipe(error: &io::Error) -> Placeholder {
    Placeholder::new("{{closed_pipe}}", error.to_string())
  }

  /// The placeholder `pattern` of `text`.
  pub(crate) fn new(pattern: &str, text: impl Into<String>) -> Placeholder {
    Placeholder {
      pattern: pattern.to_owned(),
      text: text.into(),
    }
  }
}

/// Compares the outputs and the status of a run with the snapshot `case`, after its `placeholders` and the version
/// are filled, or writes the snapshot where the variable asks.
pub(crate) fn check(case: &str, outputs: &Outputs, placeholders: Vec<Placeholder>) {
  assert!(
    CASES.contains(&case),
    "{case}: a snapshot that `common::cases` does not list"
  );
  let mut placeholders = placeholders;
  placeholders.push(Placeholder::version());
  let folder = folder().join(case);
  let parts = [
    ("standard-output", String::from_utf8(outputs.output.clone()).unwrap()),
    ("standard-error", String::from_utf8(outputs.errors.clone()).unwrap()),
    ("status", format!("{}\n", outputs.status)),
  ];
  let writes = env::var_os(WRITE_VARIABLE).is_some();
  for (part, actual) in parts {
    let path = folder.join(part);
    if writes {
      write(&path, &actual, &placeholders);
      continue;
    }
    let expected = match fs::read_to_string(&path) {
      Ok(text) => text,
      Err(error) if error.kind() == io::ErrorKind::NotFound && part != "status" => String::new(),
      Err(error) => panic!("{case}/{part}: {error}; set {WRITE_VARIABLE} to write it"),
    };
    let filled = substitute(&expected, &pairs(&placeholders, false));
    assert_eq!(actual, filled, "{case}/{part}");
  }
}

/// The folder of the binary's snapshots.
pub(crate) fn folder() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("tests")
    .join("snapshots")
    .join("binary")
}

/// Writes `actual` to `path` with the placeholders put back, or removes the file of an empty output.
fn write(path: &Path, actual: &str, placeholders: &[Placeholder]) {
  if actual.is_empty() {
    if path.exists() {
      fs::remove_file(path).unwrap();
    }
    return;
  }
  let template = substitute(actual, &pairs(placeholders, true));
  fs::create_dir_all(path.parent().unwrap()).unwrap();
  fs::write(path, template).unwrap();
}

/// The pairs of `placeholders` to fill, each placeholder with its text, or to put back, each text with its
/// placeholder.
fn pairs(placeholders: &[Placeholder], back: bool) -> Vec<(&str, &str)> {
  placeholders
    .iter()
    .map(|placeholder| {
      let (pattern, text) = (placeholder.pattern.as_str(), placeholder.text.as_str());
      if back { (text, pattern) } else { (pattern, text) }
    })
    .collect()
}

/// `text` with each first text of `pairs` replaced by its second, in one pass from the left that never reads again
/// what it put in, so that a placeholder's text stays as it is even where it holds a placeholder or another's text.
/// Where several start at the same place, the longest is replaced.
fn substitute(text: &str, pairs: &[(&str, &str)]) -> String {
  let mut result = String::with_capacity(text.len());
  let mut rest = text;
  while let Some(character) = rest.chars().next() {
    let found = pairs
      .iter()
      .filter(|(from, _)| !from.is_empty() && rest.starts_with(from))
      .max_by_key(|(from, _)| from.len());
    let (length, put) = match found {
      Some((from, to)) => (from.len(), *to),
      None => (character.len_utf8(), &rest[..character.len_utf8()]),
    };
    result.push_str(put);
    rest = &rest[length..];
  }
  result
}

#[test]
fn a_placeholder_is_filled_and_put_back_in_one_pass() {
  let version = env!("CARGO_PKG_VERSION");
  // A text that holds a placeholder stays as it is, and a text that holds another's text is put back whole.
  for path in [
    "/tmp/{{version}}/missing.mkv".to_owned(),
    format!("/tmp/{version}/missing.mkv"),
  ] {
    let placeholders = [Placeholder::new("{{missing}}", path.as_str()), Placeholder::version()];
    let template = "{{missing}}: {{version}}";
    let filled = substitute(template, &pairs(&placeholders, false));
    assert_eq!(filled, format!("{path}: {version}"));
    assert_eq!(substitute(&filled, &pairs(&placeholders, true)), template);
  }
}

#[test]
fn every_snapshot_has_its_case() {
  // The cases that a run writes may not exist yet while it lists them.
  if env::var_os(WRITE_VARIABLE).is_some() {
    return;
  }
  let mut found: Vec<String> = fs::read_dir(folder())
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect();
  found.sort();
  let mut listed: Vec<String> = CASES.iter().map(|case| (*case).to_owned()).collect();
  listed.sort();
  assert_eq!(found, listed);
}
