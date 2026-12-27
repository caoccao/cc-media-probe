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

//! The snapshots of the tests in process, in `tests/snapshots/<kind>/<case>/`, which hold what the binary's
//! snapshots hold: `standard-output`, `standard-error` and, for a run, `status`, each compared byte for byte, an
//! absent output file standing for an empty output, and the platform's text as placeholders that the tests fill from
//! errors that they make themselves (`docs/design/cli.md` section 10). With `CC_MEDIA_PROBE_WRITE_SNAPSHOTS` set,
//! the tests write each case's files instead, with the placeholders put back, and the diff is then reviewed.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The variable that writes the snapshots instead of comparing them.
const WRITE_VARIABLE: &str = "CC_MEDIA_PROBE_WRITE_SNAPSHOTS";

/// A placeholder of a snapshot, and the text that it stands for on this platform and in this version.
pub(crate) type Placeholder = (String, String);

/// The placeholder of the package's version.
pub(crate) fn version() -> Placeholder {
  ("{{version}}".to_owned(), env!("CARGO_PKG_VERSION").to_owned())
}

/// The placeholders of `error`, the error of a missing input: its message, and its code in the error record.
pub(crate) fn not_found(error: &io::Error) -> Vec<Placeholder> {
  vec![
    ("{{not_found}}".to_owned(), error.to_string()),
    (
      "\"operating_system_error_code\": \"{{not_found_code}}\"".to_owned(),
      format!("\"operating_system_error_code\": \"{}\"", error.raw_os_error().unwrap()),
    ),
  ]
}

/// The folder of the snapshots of `kind`.
pub(crate) fn folder(kind: &str) -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("tests")
    .join("snapshots")
    .join(kind)
}

/// Compares each of `parts`, a file's name and the text of the run, with the snapshot `case` of `kind`, which
/// `cases` lists, after the `placeholders` and the version are filled, or writes it where the variable asks.
pub(crate) fn check(kind: &str, cases: &[&str], case: &str, parts: &[(&str, String)], placeholders: Vec<Placeholder>) {
  assert!(
    cases.contains(&case),
    "{kind}/{case}: a snapshot that its tests do not list"
  );
  let mut placeholders = placeholders;
  placeholders.push(version());
  let case_folder = folder(kind).join(case);
  let writes = env::var_os(WRITE_VARIABLE).is_some();
  for (part, actual) in parts {
    let path = case_folder.join(part);
    if writes {
      write(&path, actual, &placeholders);
      continue;
    }
    let expected = match fs::read_to_string(&path) {
      Ok(text) => text,
      Err(error) if error.kind() == io::ErrorKind::NotFound && *part != "status" => String::new(),
      Err(error) => panic!("{kind}/{case}/{part}: {error}; set {WRITE_VARIABLE} to write it"),
    };
    let filled = substitute(&expected, &pairs(&placeholders, false));
    assert_eq!(*actual, filled, "{kind}/{case}/{part}");
  }
}

/// Asserts that the snapshot folders of `kind` are exactly the `cases`.
pub(crate) fn assert_every_case_listed(kind: &str, cases: &[&str]) {
  // The cases that a run writes may not exist yet while it lists them.
  if env::var_os(WRITE_VARIABLE).is_some() {
    return;
  }
  let mut found: Vec<String> = fs::read_dir(folder(kind))
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect();
  found.sort();
  let mut listed: Vec<String> = cases.iter().map(|case| (*case).to_owned()).collect();
  listed.sort();
  assert_eq!(found, listed);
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
    .map(|(pattern, value)| {
      if back {
        (value.as_str(), pattern.as_str())
      } else {
        (pattern.as_str(), value.as_str())
      }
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
    "/tmp/{{version}}/missing.toy".to_owned(),
    format!("/tmp/{version}/missing.toy"),
  ] {
    let placeholders = [("{{missing_input}}".to_owned(), path.clone()), self::version()];
    let template = "{{missing_input}}: {{version}}";
    let filled = substitute(template, &pairs(&placeholders, false));
    assert_eq!(filled, format!("{path}: {version}"));
    assert_eq!(substitute(&filled, &pairs(&placeholders, true)), template);
  }
}
