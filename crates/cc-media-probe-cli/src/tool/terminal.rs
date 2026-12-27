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

//! The lines of standard error (`docs/design/cli.md` sections 4, 8.6 and 9): each escaped for the terminal and ended
//! by a line feed. A failure to write standard error changes nothing, in either mode and for every line, so its
//! result is ignored and the status stays what the results and standard output decide.

use std::io::{self, Write};

use cc_media_probe::document::DeriveOutcomeError;

use super::Status;
use crate::constants::messages::OUTPUT_FAILED;
use crate::constants::program::PROGRAM_NAME;
use crate::text::escaped_line;

/// Writes each of `lines` to `errors`, escaped.
pub(super) fn write_lines(errors: &mut dyn Write, lines: &[String]) {
  for line in lines {
    let _ignored = errors.write_all(escaped_line(line).as_bytes());
  }
}

/// Writes the line of an output failure: the program's name, `standard output failed` and the error's message.
pub(super) fn report_output_failure(errors: &mut dyn Write, failure: &io::Error) {
  write_lines(errors, &[format!("{PROGRAM_NAME}: {OUTPUT_FAILED}: {failure}")]);
}

/// The status of a run whose results require `status` once its output was `written`: 1 after an output failure,
/// whose line goes to `errors`, whatever the results require (`cli.md` section 9).
pub(super) fn after_output(written: io::Result<()>, status: Status, errors: &mut dyn Write) -> Status {
  match written {
    Ok(()) => status,
    Err(failure) => {
      report_output_failure(errors, &failure);
      Status::FAILURE
    }
  }
}

/// Writes the line of a result whose outcome this version could not derive, which ends the run with the status 1.
/// The library's own probe never gives one (`api.md` section 12).
pub(super) fn report_refusal(errors: &mut dyn Write, refused: &DeriveOutcomeError) {
  write_lines(
    errors,
    &[format!("{PROGRAM_NAME}: {}: {refused}", refused.input().display())],
  );
}
