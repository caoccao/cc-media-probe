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

//! A usage error (`docs/design/cli.md` section 4): in JSON mode its document on standard output, with an empty
//! `results` array and the message unescaped, then in either mode three lines on standard error, the message escaped
//! there. The status is 2, also when the document cannot be written, whose failure comes first on standard error.

use cc_media_probe::document::{Document, UsageError};

use super::document::{generator, write_document};
use super::environment::Environment;
use super::status::Status;
use super::terminal::{report_output_failure, write_lines};
use crate::constants::messages::{TRY_HELP_LINE, USAGE_LINE};
use crate::constants::program::PROGRAM_NAME;

/// Writes the usage error of `message` and gives the status 2.
pub(super) fn usage_error(json: bool, message: &str, environment: &mut Environment<'_>) -> Status {
  if json {
    let document = Document::from_usage_error(generator(), UsageError::new(message));
    let written = write_document(&mut *environment.output, |output| {
      serde_json::to_writer_pretty(output, &document)
    });
    if let Err(failure) = written {
      report_output_failure(&mut *environment.errors, &failure);
    }
  }
  write_lines(
    &mut *environment.errors,
    &[
      format!("{PROGRAM_NAME}: {message}"),
      USAGE_LINE.to_owned(),
      TRY_HELP_LINE.to_owned(),
    ],
  );
  Status::USAGE
}
