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

//! Runs in JSON mode whose standard input stays open after a first input (plan section 8.9; `docs/design/cli.md`
//! sections 7 and 9): the document's opening and the first entry reach standard output whole before the tool waits
//! on standard input, and a standard output closed before the tool starts ends the run without that wait.

use crate::common::{Folder, Placeholder, Wiring, check, closed_pipe_error, run_holding_input};

/// A detection of a file that does not exist, then of standard input.
const ARGUMENTS: [&str; 4] = ["--json", "--detect", "missing.mkv", "-"];

/// The end of an entry of the results: its closing brace at the indentation of the results' elements, deeper than
/// the document's own members and shallower than every member inside an entry.
const ENTRY_END: &[u8] = b"\n    }";

/// The bytes of `document` up to the end of its first entry.
fn through_first_entry(document: &[u8]) -> &[u8] {
  let start = document
    .windows(ENTRY_END.len())
    .position(|window| window == ENTRY_END)
    .unwrap();
  &document[..start.checked_add(ENTRY_END.len()).unwrap()]
}

#[test]
fn each_entry_reaches_standard_output_before_the_next_input_is_taken() {
  let case = "json-entry-before-next-input";
  let folder = Folder::new(case);
  let held = run_holding_input(&folder, &ARGUMENTS, Wiring::Apart, |received| {
    received.ends_with(ENTRY_END)
  });
  assert!(!held.ended_while_open);
  // The document's opening and the first entry, whole, and nothing of the second.
  assert_eq!(
    String::from_utf8_lossy(&held.before_input_closed),
    String::from_utf8_lossy(through_first_entry(&held.outputs.output))
  );
  check(
    case,
    &held.outputs,
    Placeholder::not_found(&folder.missing("missing.mkv")),
  );
}

#[test]
fn a_closed_standard_output_ends_the_run_before_the_next_input_is_taken() {
  let case = "json-output-closed-before-input";
  let folder = Folder::new(case);
  let held = run_holding_input(&folder, &ARGUMENTS, Wiring::ClosedOutput, |_| false);
  assert!(held.ended_while_open, "the tool waited for standard input");
  check(
    case,
    &held.outputs,
    vec![Placeholder::closed_pipe(&closed_pipe_error())],
  );
}
