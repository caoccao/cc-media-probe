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

//! Help and the version (`docs/design/cli.md` section 5): the help text in either mode, and the version as text or,
//! in JSON mode, as the document of no results, whose generator carries it. Each gives the status 0 once written and
//! flushed, and 1 when standard output fails.

use std::iter;

use cc_media_probe::document::{Document, DocumentEntry};
use serde_json::Serializer;

use super::document::{generator, write_document};
use super::environment::Environment;
use super::flush::flush_output;
use super::status::Status;
use super::terminal::after_output;
use crate::constants::messages::HELP_TEXT;
use crate::constants::program::{PROGRAM_NAME, VERSION};

/// Writes the help text.
pub(super) fn help(environment: &mut Environment<'_>) -> Status {
  let output = &mut *environment.output;
  let written = output
    .write_all(HELP_TEXT.as_bytes())
    .and_then(|()| flush_output(output));
  after_output(written, Status::SUCCESS, &mut *environment.errors)
}

/// Writes the version: the program's name, a space and the version, or in JSON mode the document of no results.
pub(super) fn version(json: bool, environment: &mut Environment<'_>) -> Status {
  let output = &mut *environment.output;
  let written = if json {
    write_document(output, |output| {
      Document::serialize_results(
        &generator(),
        iter::empty::<DocumentEntry>(),
        &mut Serializer::pretty(output),
      )
    })
  } else {
    writeln!(output, "{PROGRAM_NAME} {VERSION}").and_then(|()| flush_output(output))
  };
  after_output(written, Status::SUCCESS, &mut *environment.errors)
}
