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

//! The result of one input (`docs/design/cli.md` section 6.2): a path through `probe_file` or `detect_file`, and
//! standard input through `probe_stream` or `detect_stream`, with the prober's options. A failure, an input that
//! cannot be opened included, is the entry's error record (section 6.4).

use std::ffi::OsStr;
use std::io::Read;
use std::path::Path;

use cc_media_probe::document::{DeriveOutcomeError, DocumentEntry};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::source::PortablePath;
use cc_media_probe::{Error, Prober};

use crate::arguments::Settings;
use crate::constants::command_line::STANDARD_INPUT;

/// The entry of `input`, probed or detected as `settings` ask, the input `-` from `standard_input`.
///
/// # Errors
///
/// The refusal of a report or a detection whose outcome only a value of a newer version decides, which the
/// library's own probe never gives (`api.md` section 12).
pub(super) fn entry(
  input: &OsStr,
  settings: Settings,
  prober: &Prober,
  standard_input: &mut dyn Read,
) -> Result<DocumentEntry, DeriveOutcomeError> {
  let name = PortablePath::from_path(Path::new(input));
  let reads_standard_input = input == STANDARD_INPUT;
  if settings.detect {
    let detected = if reads_standard_input {
      prober.detect_stream(standard_input)
    } else {
      prober.detect_file(input)
    };
    return entry_of(name, detected, DocumentEntry::from_detection);
  }
  let reported = if reads_standard_input {
    prober.probe_stream(standard_input)
  } else {
    prober.probe_file(input)
  };
  entry_of(name, reported, DocumentEntry::from_report)
}

/// The entry of the input `name` whose result is `result`: built from its record by `build`, or from its error.
fn entry_of<Record>(
  name: PortablePath,
  result: Result<Record, Error>,
  build: impl FnOnce(PortablePath, Record) -> Result<DocumentEntry, DeriveOutcomeError>,
) -> Result<DocumentEntry, DeriveOutcomeError> {
  match result {
    Ok(record) => build(name, record),
    Err(error) => Ok(DocumentEntry::from_error(name, ErrorRecord::from(error))),
  }
}
