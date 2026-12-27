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

//! Inputs through the binary (`docs/design/cli.md` sections 6 and 7): a path that does not exist among other
//! inputs, in both modes; standard input; and standard input after inputs whose errors fill standard error's pipe.
//! No format of this build has a walker, so a format that detection identifies ends with the error of kind
//! `unsupported_format`.

use crate::common::{Folder, Placeholder, Wiring, check, run, run_with};
use crate::detection::matroska;

#[test]
fn a_path_that_does_not_exist_among_other_inputs() {
  let folder = Folder::new("mixed-inputs")
    .with("notes.txt", b"not a media file")
    .with("movie.mkv", &matroska());
  let missing = || Placeholder::not_found(&folder.missing("missing.mkv"));
  let inputs = ["notes.txt", "missing.mkv", "movie.mkv"];
  check("mixed-inputs", &run(&folder, &inputs), missing());
  let arguments = [&["--json"][..], &inputs].concat();
  check("mixed-inputs-json", &run(&folder, &arguments), missing());
}

#[test]
fn standard_input_is_probed_as_a_stream() {
  let folder = Folder::new("standard-input-probe");
  let outputs = run_with(&folder, &["-"], &matroska(), Wiring::Apart);
  check("standard-input-probe", &outputs, Vec::new());
}

#[test]
fn standard_input_after_inputs_whose_errors_fill_a_pipe() {
  // The errors of the missing inputs fill standard error's pipe before the tool reads standard input, whose bytes
  // fill its own pipe: the run ends only because the test reads the outputs while it writes the input.
  let folder = Folder::new("errors-before-standard-input");
  let missing: Vec<String> = (0..1_000).map(|number| format!("missing-{number}.mkv")).collect();
  let arguments: Vec<&str> = ["--detect"]
    .into_iter()
    .chain(missing.iter().map(String::as_str))
    .chain(["-"])
    .collect();
  let outputs = run_with(&folder, &arguments, &vec![0; 1 << 20], Wiring::Apart);
  let errors = String::from_utf8(outputs.errors).unwrap();
  assert_eq!(errors.matches(": error: source_failed: ").count(), missing.len());
  assert!(outputs.output.starts_with(b"-\n  outcome      "));
  assert_eq!(outputs.status, 1);
}
