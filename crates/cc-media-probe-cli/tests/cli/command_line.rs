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

//! The reading of the command line through the binary (`docs/design/cli.md` sections 3 and 4, plan section 8.9):
//! standard input named twice and no input, each in both modes; an unknown option beside `--json`, and a
//! misspelled `--json`; `--help` beside an unknown option and beside a repeated `-`; values given to options;
//! abbreviated options and a group of short letters; unknown long options with values, in both modes; an unknown
//! option with control characters, escaped on standard error and unescaped in the document; an option after an
//! input; a repeated option; `-` and `--json` after `--`; an empty argument; and the version beside an input and
//! beside a repeated `-`.

use std::ffi::OsString;

use crate::common::{Folder, Placeholder, Wiring, check, run, run_with};

/// Runs `arguments` in a folder of no inputs and compares the run with the snapshot `case`.
fn case(case: &str, arguments: &[&str]) {
  let folder = Folder::new(case);
  check(case, &run(&folder, arguments), Vec::new());
}

#[test]
fn standard_input_named_twice_and_no_input() {
  case("standard-input-twice", &["-", "-"]);
  case("standard-input-twice-json", &["--json", "-", "-"]);
  case("no-input", &[]);
  case("no-input-json", &["--json"]);
}

#[test]
fn an_unknown_option_and_a_misspelled_json() {
  case("unknown-option-json", &["--json", "--jsno"]);
  case("misspelled-json", &["--jsno"]);
}

#[test]
fn help_comes_before_every_other_step() {
  case("help-beside-unknown-option", &["--help", "--bogus"]);
  case("help-beside-standard-input-twice", &["--help", "-", "-"]);
}

#[test]
fn an_option_takes_no_value_and_is_never_abbreviated() {
  case("help-with-value", &["--help=1"]);
  case("help-with-value-json", &["--json", "--help=1"]);
  case("json-with-value", &["--json=yes"]);
  case("abbreviated-option", &["--js"]);
  case("short-group", &["-json"]);
}

#[test]
fn an_unknown_long_option_is_named_as_written() {
  case("unknown-option-with-value", &["--bogus=value"]);
  case("unknown-option-with-value-json", &["--json", "--bogus=value"]);
  case("unknown-option-with-empty-value", &["--bogus="]);
  case("unknown-option-with-empty-value-json", &["--json", "--bogus="]);
  case("separator-with-value", &["--=x"]);
  case("separator-with-value-json", &["--json", "--=x"]);
}

#[test]
fn an_unknown_option_is_escaped_on_standard_error_only() {
  case("unknown-option-with-controls", &["--bo\ngus\u{1b}[31m"]);
  case("unknown-option-with-controls-json", &["--json", "--bo\ngus\u{1b}[31m"]);
}

#[test]
fn options_and_inputs_in_any_order() {
  let folder = Folder::new("option-after-input");
  let missing = Placeholder::not_found(&folder.missing("missing.mkv"));
  check("option-after-input", &run(&folder, &["missing.mkv", "--json"]), missing);
  let folder = Folder::new("repeated-option").with("movie.mkv", &crate::detection::matroska());
  let arguments = ["--json", "--detect", "--json", "--detect", "movie.mkv"];
  check("repeated-option", &run(&folder, &arguments), Vec::new());
}

#[test]
fn every_argument_after_the_separator_is_an_input() {
  let folder = Folder::new("standard-input-after-separator");
  let outputs = run_with(&folder, &["--", "-"], b"not a media file", Wiring::Apart);
  check("standard-input-after-separator", &outputs, Vec::new());
  let folder = Folder::new("json-after-separator");
  let missing = Placeholder::not_found(&folder.missing("--json"));
  check("json-after-separator", &run(&folder, &["--", "--json"]), missing);
  let folder = Folder::new("empty-argument");
  // An empty path names no file wherever the tool runs.
  let missing = Placeholder::not_found(&std::fs::File::open("").unwrap_err());
  check("empty-argument", &run(&folder, &[OsString::new()]), missing);
}

#[test]
fn the_version_needs_no_input_and_follows_the_usage_errors() {
  // The input is not opened: the folder holds no such file, and nothing reports one.
  case("version-with-input", &["--version", "missing.mkv"]);
  case("version-beside-standard-input-twice", &["--version", "-", "-"]);
}
