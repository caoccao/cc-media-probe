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

//! Output failures at the positions that no pipe can choose (`docs/design/cli.md` sections 9 and 10): inside an
//! entry, which leaves the next input untaken; at the final line feed, after every input was taken; and at a flush,
//! which in JSON mode comes before each input is taken and leaves the document open. Each gives the status 1 and the
//! failure's line on the standard error given. A usage error keeps its status 2, help and the version give 1, and a
//! standard error that fails changes nothing.

use std::cell::RefCell;
use std::ffi::OsString;

use super::directory::TemporaryDirectory;
use super::harness::{arguments_of, fixture, run_into, toy_prober};
use super::writers::{ClosedErrors, FailingOutput};
use crate::arguments::Settings;
use crate::tool::{Environment, Status, run_inputs};

/// The line of an output failure whose error is a closed pipe that the test made.
const BROKEN_PIPE_LINE: &str = "cc-media-probe: standard output failed: broken pipe\n";

/// The names of the files that do not exist among the inputs of a run.
const MISSING: [&str; 2] = ["second.toy", "third.toy"];

/// The inputs of a run: standard input, which holds a complete toy file, and the files of `MISSING` in a directory
/// of the test's own, which holds no such file wherever the tests run from. The directory lives as long as the
/// test keeps it.
fn inputs() -> (TemporaryDirectory, Vec<OsString>) {
  let directory = TemporaryDirectory::new();
  let mut inputs = vec![OsString::from("-")];
  inputs.extend(MISSING.iter().map(|name| directory.join(name).into_os_string()));
  (directory, inputs)
}

/// What a run of `inputs` with `settings` into `output` gave: its status, the inputs taken, and standard error.
fn run_recorded(settings: Settings, inputs: &[OsString], output: &mut FailingOutput) -> (Status, Vec<String>, String) {
  let prober = toy_prober();
  let bytes = fixture("toy/setup-and-parameters");
  let mut errors = Vec::new();
  let taken = RefCell::new(Vec::new());
  let inputs = inputs
    .iter()
    .map(OsString::as_os_str)
    .inspect(|input| taken.borrow_mut().push(input.to_string_lossy().into_owned()));
  let mut environment = Environment {
    prober: &prober,
    standard_input: &mut &bytes[..],
    output,
    errors: &mut errors,
  };
  let status = run_inputs(settings, inputs, &mut environment);
  (status, taken.into_inner(), String::from_utf8(errors).unwrap())
}

/// The settings of a run in JSON mode or in text mode.
fn settings(json: bool) -> Settings {
  Settings {
    json,
    detect: false,
    strict: false,
  }
}

/// The bytes that a run of `inputs` with `settings` writes to an output that never fails.
fn whole(settings: Settings, inputs: &[OsString]) -> Vec<u8> {
  let mut output = FailingOutput::failing_at(usize::MAX);
  run_recorded(settings, inputs, &mut output);
  output.taken
}

#[test]
fn a_failure_inside_an_entry_leaves_the_next_input_untaken() {
  let (_directory, inputs) = inputs();
  for json in [true, false] {
    // The first entry's bytes start before byte 200 and end after it, in both modes.
    let mut output = FailingOutput::failing_at(200);
    let (status, taken, errors) = run_recorded(settings(json), &inputs, &mut output);
    assert_eq!(
      (status, taken, errors.as_str()),
      (Status::FAILURE, vec!["-".to_owned()], BROKEN_PIPE_LINE)
    );
    assert_eq!(output.taken, whole(settings(json), &inputs)[..200]);
  }
}

#[test]
fn a_failure_at_the_final_line_feed_comes_after_every_input() {
  let (_directory, inputs) = inputs();
  let document = whole(settings(true), &inputs);
  let mut output = FailingOutput::failing_at(document.len().saturating_sub(1));
  let (status, taken, errors) = run_recorded(settings(true), &inputs, &mut output);
  assert_eq!(
    (status, taken.len(), errors.as_str()),
    (Status::FAILURE, inputs.len(), BROKEN_PIPE_LINE)
  );
  // The whole document reached the reader, which parses it, and the status is 1 all the same.
  assert_eq!(output.taken, document[..document.len().saturating_sub(1)]);
  assert!(serde_json::from_slice::<serde_json::Value>(&output.taken).is_ok());
}

#[test]
fn a_flush_that_fails_fails_as_a_write_does() {
  // JSON mode flushes the document's opening before it takes the first input, and text mode each block, so the
  // first flush fails before any input is taken in JSON mode and after the first in text mode.
  let (_directory, inputs) = inputs();
  for (json, inputs_taken) in [(true, 0), (false, 1)] {
    let mut output = FailingOutput::failing_flush();
    let (status, taken, errors) = run_recorded(settings(json), &inputs, &mut output);
    let line = "cc-media-probe: standard output failed: no storage space\n";
    assert_eq!(
      (status, taken.len(), errors.as_str()),
      (Status::FAILURE, inputs_taken, line)
    );
  }
}

#[test]
fn a_document_whose_flush_fails_stays_open() {
  // Closing it would make a whole value of a document that holds none of the inputs' results.
  let (_directory, inputs) = inputs();
  let mut output = FailingOutput::failing_flush();
  run_recorded(settings(true), &inputs, &mut output);
  let written = String::from_utf8(output.taken).unwrap();
  assert!(written.ends_with("\"results\": ["), "{written}");
  assert!(serde_json::from_str::<serde_json::Value>(&written).is_err());
}

#[test]
fn an_interrupted_flush_is_tried_again() {
  // Each flush is interrupted once before it is done. JSON mode flushes before each of the three inputs, before it
  // finds no fourth and after the document; text mode after the first input's block and at the end.
  let (_directory, inputs) = inputs();
  for (json, flushes) in [(true, 5), (false, 2)] {
    let mut steady = FailingOutput::failing_at(usize::MAX);
    let expected = run_recorded(settings(json), &inputs, &mut steady);
    let mut output = FailingOutput::interrupting_flushes();
    let recorded = run_recorded(settings(json), &inputs, &mut output);
    // Every input is taken, the inputs that do not exist give the status 1, and no output failure is reported.
    assert_eq!(expected.1.len(), inputs.len());
    assert_eq!(recorded, expected);
    assert_eq!((output.taken, output.interruptions), (steady.taken, flushes));
  }
}

#[test]
fn an_interrupted_flush_of_help_the_version_or_a_usage_error_is_tried_again() {
  for arguments in [
    &["--help"][..],
    &["--json", "--help"],
    &["--version"],
    &["--json", "--version"],
    &["--json", "--jsno"],
  ] {
    let mut steady = Vec::new();
    let mut steady_errors = Vec::new();
    let expected = run_into(arguments, &mut &b""[..], &mut steady, &mut steady_errors);
    let mut output = FailingOutput::interrupting_flushes();
    let mut errors = Vec::new();
    let status = run_into(arguments, &mut &b""[..], &mut output, &mut errors);
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    assert_eq!(
      (status, text(output.taken), text(errors), output.interruptions),
      (expected, text(steady), text(steady_errors), 1),
      "{arguments:?}"
    );
  }
}

#[test]
fn help_and_the_version_give_1_when_their_text_cannot_be_written() {
  for arguments in [
    &["--help"][..],
    &["--json", "--help"],
    &["--version"],
    &["--json", "--version"],
  ] {
    let mut output = FailingOutput::failing_at(0);
    let mut errors = Vec::new();
    let status = run_into(arguments, &mut &b""[..], &mut output, &mut errors);
    assert_eq!(
      (status, String::from_utf8(errors).unwrap()),
      (Status::FAILURE, BROKEN_PIPE_LINE.to_owned())
    );
    let mut flushing = FailingOutput::failing_flush();
    assert_eq!(
      run_into(arguments, &mut &b""[..], &mut flushing, &mut Vec::new()),
      Status::FAILURE
    );
  }
}

#[test]
fn a_usage_error_whose_document_cannot_be_written_keeps_its_status() {
  let mut output = FailingOutput::failing_at(10);
  let mut errors = Vec::new();
  let status = run_into(&["--json", "--jsno"], &mut &b""[..], &mut output, &mut errors);
  let expected = format!(
    "{BROKEN_PIPE_LINE}cc-media-probe: unknown option: --jsno\nUsage: cc-media-probe [OPTIONS] <INPUT>...\n\
     Try 'cc-media-probe --help' for more information.\n"
  );
  assert_eq!((status, String::from_utf8(errors).unwrap()), (Status::USAGE, expected));
}

#[test]
fn a_standard_error_that_fails_changes_nothing() {
  let incomplete = fixture("toy/reference-behind-window");
  let cases: [(&[&str], &[u8], Status); 4] = [
    (&["--jsno"], b"", Status::USAGE),
    (&["--json", "--jsno"], b"", Status::USAGE),
    (&["-"], &incomplete, Status::SUCCESS),
    (&["--strict", "-"], &incomplete, Status::FAILURE),
  ];
  for (arguments, mut standard_input, expected) in cases {
    let mut output = Vec::new();
    let status = run_into(arguments, &mut standard_input, &mut output, &mut ClosedErrors);
    assert_eq!(status, expected, "{:?}", arguments_of(arguments));
    // The results still reach standard output: the document of a JSON usage error, and the report's block.
    assert_eq!(output.is_empty(), arguments == ["--jsno"]);
  }
}
