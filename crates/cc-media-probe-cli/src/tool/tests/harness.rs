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

//! What the tests in process share: the prober that knows the toy format, the toy fixtures' bytes, a run with its
//! outputs captured, and the snapshots of `tests/snapshots/in-process/`.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};

use cc_media_probe::Prober;
use cc_media_probe::repository_entry_points::with_toy_format;
use cc_media_probe_testkit::fixture::Fixture;

use crate::tests::snapshots::{self, Placeholder, assert_every_case_listed};
use crate::tool::{Environment, Status, run};

/// The kind of the snapshots of the runs in process.
const KIND: &str = "in-process";

/// Every case of the runs in process, one folder of `tests/snapshots/in-process/` each.
const CASES: &[&str] = &[
  "toy-complete-report",
  "toy-complete-report-json",
  "toy-incomplete-report",
  "toy-incomplete-report-json",
  "toy-incomplete-report-strict",
  "toy-error-with-partial-report",
  "toy-error-with-partial-report-json",
  "toy-and-missing-input",
  "toy-and-missing-input-json",
  "toy-detection",
  "toy-detection-json",
];

/// What a run wrote, and its status.
pub(super) struct Recorded {
  /// The exit status.
  pub(super) status: Status,
  /// Standard output.
  pub(super) output: String,
  /// Standard error.
  pub(super) errors: String,
}

/// The prober of the default options with the toy format added, which only repository builds have.
pub(super) fn toy_prober() -> Prober {
  with_toy_format(Prober::new())
}

/// The bytes of the fixture `name`.
pub(super) fn fixture(name: &str) -> Vec<u8> {
  Fixture::load(name).unwrap().body.bytes
}

/// The command line of `arguments`.
pub(super) fn arguments_of(arguments: &[impl AsRef<OsStr>]) -> Vec<OsString> {
  arguments.iter().map(|argument| argument.as_ref().to_owned()).collect()
}

/// Runs `arguments` with the toy prober, `standard_input`, and captured outputs.
pub(super) fn run_captured(arguments: &[impl AsRef<OsStr>], standard_input: &mut dyn Read) -> Recorded {
  let mut output = Vec::new();
  let mut errors = Vec::new();
  let status = run_into(arguments, standard_input, &mut output, &mut errors);
  Recorded {
    status,
    output: String::from_utf8(output).unwrap(),
    errors: String::from_utf8(errors).unwrap(),
  }
}

/// Runs `arguments` with the toy prober, `standard_input`, and the outputs given.
pub(super) fn run_into(
  arguments: &[impl AsRef<OsStr>],
  standard_input: &mut dyn Read,
  output: &mut dyn Write,
  errors: &mut dyn Write,
) -> Status {
  let prober = toy_prober();
  let mut environment = Environment {
    prober: &prober,
    standard_input,
    output,
    errors,
  };
  run(&arguments_of(arguments), &mut environment)
}

/// Compares a run with the snapshot `case`, after its `placeholders` are filled.
pub(super) fn check(case: &str, recorded: &Recorded, placeholders: Vec<Placeholder>) {
  let parts = [
    ("standard-output", recorded.output.clone()),
    ("standard-error", recorded.errors.clone()),
    ("status", format!("{}\n", recorded.status.code())),
  ];
  snapshots::check(KIND, CASES, case, &parts, placeholders);
}

#[test]
fn every_snapshot_has_its_case() {
  assert_every_case_listed(KIND, CASES);
}
