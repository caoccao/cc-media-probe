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

//! The toy format's results through standard input, in text mode and in JSON mode (`docs/design/cli.md` sections 7
//! and 8): a complete report; an incomplete one with its warning, with and without `--strict`; an error that carries
//! a partial report; a report beside an input that does not exist, whose path each output writes in its own form;
//! and a detection.

use std::ffi::{OsStr, OsString};
use std::fmt::Write;
use std::fs::File;
use std::io;

use cc_media_probe::source::PortablePath;
use cc_media_probe_testkit::readers::FaultingReader;

use super::directory::TemporaryDirectory;
use super::harness::{check, fixture, run_captured};
use crate::tests::snapshots::{Placeholder, not_found};
use crate::text::{escaped_line, name};

/// The placeholders of an input that does not exist: the operating system's error, and the input's path as the
/// output writes it.
fn missing_input(error: &io::Error, written: String) -> Vec<Placeholder> {
  let mut placeholders = not_found(error);
  placeholders.push(("{{missing_input}}".to_owned(), written));
  placeholders
}

/// The path `input` as text mode writes it at the start of a line of standard error: its name, with the marker of a
/// path that is not valid Unicode, escaped (`docs/design/cli.md` section 8.1).
fn text_form(input: &PortablePath) -> String {
  escaped_line(&name(input)).strip_suffix('\n').unwrap().to_owned()
}

/// The path `input` as an entry of a document writes it after `"input": `: its display string as a JSON string, and
/// for a path that is not valid Unicode, its flag and its raw form beside it (`docs/guide/json-output.md` section
/// 5.8).
fn json_form(input: &PortablePath) -> String {
  let mut members = serde_json::to_string(input.display()).unwrap();
  if input.is_lossy() {
    members.push_str(",\n      \"input_lossy\": true");
  }
  if let Some(raw) = input.raw() {
    let encoding = raw.encoding().as_str();
    let data = raw.data();
    write!(
      members,
      ",\n      \"input_raw\": {{\n        \"encoding\": \"{encoding}\",\n        \"data\": \"{data}\"\n      }}"
    )
    .unwrap();
  }
  members
}

/// A name that both outputs escape and that is not valid Unicode, on Unix: a tab and the byte 0xe9 of Latin-1.
#[cfg(unix)]
fn awkward_name() -> OsString {
  use std::os::unix::ffi::OsStringExt;
  OsString::from_vec(b"missing\t\xe9.toy".to_vec())
}

/// A name that text mode escapes and that is not valid Unicode, on Windows, which allows no tab in a name: a
/// bidirectional control and an unpaired surrogate.
#[cfg(windows)]
fn awkward_name() -> OsString {
  use std::os::windows::ffi::OsStringExt;
  let units: Vec<u16> = "missing"
    .encode_utf16()
    .chain([0x202e, 0xd800])
    .chain(".toy".encode_utf16())
    .collect();
  OsString::from_wide(&units)
}

/// The bytes of a complete toy file: one stream whose header fills one packet.
fn complete() -> Vec<u8> {
  fixture("toy/setup-and-parameters")
}

/// The bytes of an incomplete toy file through a forward-only input: a title reference that the window no longer
/// holds, which leaves the tags incomplete with the warning `toy.range_unavailable`.
fn incomplete() -> Vec<u8> {
  fixture("toy/reference-behind-window")
}

#[test]
fn a_complete_report() {
  let bytes = complete();
  check(
    "toy-complete-report",
    &run_captured(&["-"], &mut &bytes[..]),
    Vec::new(),
  );
  check(
    "toy-complete-report-json",
    &run_captured(&["--json", "-"], &mut &bytes[..]),
    Vec::new(),
  );
}

#[test]
fn an_incomplete_report_with_and_without_strict() {
  let bytes = incomplete();
  check(
    "toy-incomplete-report",
    &run_captured(&["-"], &mut &bytes[..]),
    Vec::new(),
  );
  check(
    "toy-incomplete-report-strict",
    &run_captured(&["--strict", "-"], &mut &bytes[..]),
    Vec::new(),
  );
  check(
    "toy-incomplete-report-json",
    &run_captured(&["--json", "-"], &mut &bytes[..]),
    Vec::new(),
  );
}

#[test]
fn an_error_that_carries_a_partial_report() {
  let bytes = complete();
  // The stream's declaration ends at byte 31, so the walk has its inventory when the read of the packet fails.
  let failing = || FaultingReader::new(&bytes[..]).with_error_at(40, io::ErrorKind::Other);
  check(
    "toy-error-with-partial-report",
    &run_captured(&["-"], &mut failing()),
    Vec::new(),
  );
  check(
    "toy-error-with-partial-report-json",
    &run_captured(&["--json", "-"], &mut failing()),
    Vec::new(),
  );
}

#[test]
fn a_report_beside_an_input_that_does_not_exist() {
  let bytes = complete();
  // A directory of the test's own holds no such file, wherever the tests run from. Its path is the system's, which
  // may hold any character or none that is valid Unicode, so each expectation holds the path in the form of its
  // output, as the name that both outputs escape shows on every run. A relative temporary directory may start it
  // with `-`, so it follows the separator, after which every argument is an input.
  let directory = TemporaryDirectory::new();
  for file_name in [OsString::from("missing.toy"), awkward_name()] {
    let path = directory.join(&file_name);
    let missing = File::open(&path).unwrap_err();
    let input = PortablePath::from_path(&path);
    let arguments = [OsStr::new("-"), OsStr::new("--"), path.as_os_str()];
    check(
      "toy-and-missing-input",
      &run_captured(&arguments, &mut &bytes[..]),
      missing_input(&missing, text_form(&input)),
    );
    let arguments = [
      OsStr::new("--json"),
      OsStr::new("-"),
      OsStr::new("--"),
      path.as_os_str(),
    ];
    check(
      "toy-and-missing-input-json",
      &run_captured(&arguments, &mut &bytes[..]),
      missing_input(&missing, json_form(&input)),
    );
  }
}

#[test]
fn a_detection_of_the_toy_format() {
  let bytes = complete();
  check(
    "toy-detection",
    &run_captured(&["--detect", "-"], &mut &bytes[..]),
    Vec::new(),
  );
  check(
    "toy-detection-json",
    &run_captured(&["--detect", "--json", "-"], &mut &bytes[..]),
    Vec::new(),
  );
}
