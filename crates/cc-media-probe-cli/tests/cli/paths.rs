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

//! Paths through the binary (`docs/design/cli.md` sections 7, 8.1 and 10): an input that is not valid Unicode, in
//! both modes, with its marker on the error's line and the cause chain's line without it, and in JSON its flag and
//! the raw form of the platform; beside it, a name that holds a real U+FFFD, shown without the marker; and a name
//! that holds control characters and bidirectional controls, escaped on standard error, a backslash as it is.

use std::ffi::OsString;

use crate::common::{Folder, Placeholder, check, run};

/// A name that is not valid Unicode, as the platform holds it, and its raw form in a document: the byte 0xe9 of
/// Latin-1 on Unix.
#[cfg(unix)]
fn lossy_name() -> (OsString, Vec<Placeholder>) {
  use std::os::unix::ffi::OsStringExt;
  let name = OsString::from_vec(b"caf\xe9.mkv".to_vec());
  (name, raw_form("unix_bytes", "636166e92e6d6b76"))
}

/// A name that is not valid Unicode, as the platform holds it, and its raw form in a document: an unpaired
/// surrogate on Windows.
#[cfg(windows)]
fn lossy_name() -> (OsString, Vec<Placeholder>) {
  use std::os::windows::ffi::OsStringExt;
  let name = OsString::from_wide(&[0x63, 0x61, 0x66, 0xd800, 0x2e, 0x6d, 0x6b, 0x76]);
  (name, raw_form("windows_wide", "006300610066d800002e006d006b0076"))
}

/// The placeholders of a raw form's encoding and data.
fn raw_form(encoding: &str, data: &str) -> Vec<Placeholder> {
  vec![
    Placeholder::new(
      "\"encoding\": \"{{raw_encoding}}\"",
      format!("\"encoding\": \"{encoding}\""),
    ),
    Placeholder::new("\"data\": \"{{raw_data}}\"", format!("\"data\": \"{data}\"")),
  ]
}

#[test]
fn an_input_that_is_not_valid_unicode_carries_its_marker() {
  let folder = Folder::new("lossy-path");
  let (name, raw) = lossy_name();
  let missing = || Placeholder::not_found(&folder.missing_os(&name));
  check("lossy-path", &run(&folder, std::slice::from_ref(&name)), missing());
  let mut placeholders = missing();
  placeholders.extend(raw);
  check(
    "lossy-path-json",
    &run(&folder, &[OsString::from("--json"), name]),
    placeholders,
  );
}

#[test]
fn a_real_replacement_character_has_no_marker() {
  let folder = Folder::new("replacement-character-path");
  let missing = || Placeholder::not_found(&folder.missing("caf\u{fffd}.mkv"));
  check(
    "replacement-character-path",
    &run(&folder, &["caf\u{fffd}.mkv"]),
    missing(),
  );
  let arguments = ["--json", "caf\u{fffd}.mkv"];
  check("replacement-character-path-json", &run(&folder, &arguments), missing());
}

#[test]
fn a_name_with_controls_is_escaped_on_standard_error() {
  let folder = Folder::new("control-characters-in-name");
  let name = "a\u{1b}[2J\u{7}b\u{9b}c\u{202e}d\u{2066}e\\f.mkv";
  check(
    "control-characters-in-name",
    &run(&folder, &[name]),
    Placeholder::not_found(&folder.missing(name)),
  );
}
