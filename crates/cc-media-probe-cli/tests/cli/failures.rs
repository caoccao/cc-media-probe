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

//! Outputs that fail, through the binary (`docs/design/cli.md` sections 4, 8.6 and 9): a standard output whose read
//! end is closed before the tool starts, which fails the first write wherever buffering puts it, for a detection,
//! the version, `--json --help` and a JSON usage error, which keeps its status 2 with the failure's line before its
//! own three; a closed standard error, which changes nothing; and both outputs on one pipe, where the flush before an
//! input's lines on standard error puts its block first.

use crate::common::{Folder, Placeholder, Wiring, check, closed_pipe_error, run_with};
use crate::detection::matroska;

/// Runs `arguments` in a folder with a Matroska file, wired as `wiring` says, and compares with the snapshot `case`.
fn case(case: &str, arguments: &[&str], wiring: Wiring) {
  let folder = Folder::new(case)
    .with("movie.mkv", &matroska())
    .with("notes.txt", b"not a media file")
    .with("cut.mkv", b"\x1a\x45\xdf");
  let outputs = run_with(&folder, arguments, b"", wiring);
  check(case, &outputs, vec![Placeholder::closed_pipe(&closed_pipe_error())]);
}

#[test]
fn a_standard_output_closed_before_the_start_fails_the_first_write() {
  case(
    "output-closed-detection",
    &["--detect", "movie.mkv"],
    Wiring::ClosedOutput,
  );
  case("output-closed-version", &["--version"], Wiring::ClosedOutput);
  case("output-closed-help-json", &["--json", "--help"], Wiring::ClosedOutput);
  case(
    "output-closed-usage-error-json",
    &["--json", "--jsno"],
    Wiring::ClosedOutput,
  );
}

#[test]
fn a_closed_standard_error_changes_nothing() {
  case("errors-closed-usage-error", &["--jsno"], Wiring::ClosedErrors);
  case(
    "errors-closed-usage-error-json",
    &["--json", "--jsno"],
    Wiring::ClosedErrors,
  );
  case(
    "errors-closed-detection",
    &["--detect", "notes.txt"],
    Wiring::ClosedErrors,
  );
}

#[test]
fn each_block_comes_before_its_lines_on_standard_error() {
  case(
    "outputs-on-one-pipe",
    &["--detect", "cut.mkv", "notes.txt"],
    Wiring::Together,
  );
}
