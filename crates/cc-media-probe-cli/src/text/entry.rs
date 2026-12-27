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

//! The text of one entry (`docs/design/cli.md` sections 8.5 to 8.7): the block of its report, of its detection or
//! of its error's partial report on standard output, and its lines on standard error. An error without a partial
//! report has no block; the warnings of its observations follow its lines, with the count of the error's record.

use cc_media_probe::document::DocumentEntry;
use cc_media_probe::error::ErrorRecord;

use super::detection::detection_block;
use super::messages::{detection_error_lines, error_lines, warning_lines};
use super::name::name;
use super::report::report_block;

/// The text of one entry, unescaped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rendered {
  /// The lines of the block on standard output, empty for an input that has nothing to show there.
  pub(crate) block: Vec<String>,
  /// The lines on standard error.
  pub(crate) messages: Vec<String>,
}

/// The text of `entry`.
pub(crate) fn render(entry: &DocumentEntry) -> Rendered {
  let name = name(entry.input());
  if let Some(report) = entry.report() {
    let omitted = report.completeness().record().omitted_diagnostics();
    return Rendered {
      block: report_block(&name, report, None),
      messages: warning_lines(&name, report.diagnostics(), omitted),
    };
  }
  if let Some(detection) = entry.detection() {
    return Rendered {
      block: detection_block(&name, detection),
      messages: detection_error_lines(&name, detection),
    };
  }
  entry
    .error()
    .map_or_else(Rendered::default, |record| error(&name, record))
}

/// The text of an error: the partial report's block, headed by the error, where it carries one.
fn error(name: &str, record: &ErrorRecord) -> Rendered {
  let mut messages = error_lines(name, record);
  let omitted = record.record().omitted_diagnostics();
  let (block, diagnostics) = match record.partial_report() {
    Some(report) => (report_block(name, report, Some(record.kind())), report.diagnostics()),
    None => (
      Vec::new(),
      record
        .observations()
        .map_or(&[][..], |observations| observations.diagnostics()),
    ),
  };
  messages.extend(warning_lines(name, diagnostics, omitted));
  Rendered { block, messages }
}
