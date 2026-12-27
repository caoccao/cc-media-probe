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

//! The lines of an input on standard error in text mode (`docs/design/cli.md` section 8.6): its error, with each
//! message of the cause chain on a line of its own that continues it; its warnings, the diagnostics of the severity
//! `error` or `warning` in their order, each with the parts of its location that it has; and the count of the
//! diagnostics that were counted and not kept. Every line that begins a message starts with the input's name.

use cc_media_probe::Detection;
use cc_media_probe::diagnostics::{Diagnostic, Severity};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::model::DetectionOutcome;

use crate::constants::layout::{
  BYTE_WORD, CAUSED_BY, ERROR_WORD, INDENT, LIST_SEPARATOR, LOGICAL_BYTE_WORDS, MORE_DIAGNOSTICS, ONE_MORE_DIAGNOSTIC,
  SOURCE_WORD, STREAM_WORD, WARNING_WORD,
};

/// The error's line, the input's `name`, `error`, the error's kind and its message, and a line for each message of
/// its cause chain, which carries neither the name nor its marker.
pub(super) fn error_lines(name: &str, record: &ErrorRecord) -> Vec<String> {
  let mut lines = vec![format!(
    "{name}: {ERROR_WORD}: {}: {}",
    record.kind().as_str(),
    record.message()
  )];
  lines.extend(
    record
      .cause_messages()
      .iter()
      .map(|cause| format!("{INDENT}{CAUSED_BY}: {cause}")),
  );
  lines
}

/// The error's line of a detection of insufficient data or of an unknown format, whose outcome is `error`.
pub(super) fn detection_error_lines(name: &str, detection: &Detection) -> Vec<String> {
  match detection.outcome() {
    outcome @ (DetectionOutcome::InsufficientData | DetectionOutcome::Unknown) => {
      vec![format!("{name}: {ERROR_WORD}: {}", outcome.as_str())]
    }
    _ => Vec::new(),
  }
}

/// The warnings of `diagnostics`, followed by the count line of the `omitted` diagnostics where there are any.
pub(super) fn warning_lines(name: &str, diagnostics: &[Diagnostic], omitted: u64) -> Vec<String> {
  let mut lines: Vec<String> = diagnostics
    .iter()
    .filter(|diagnostic| matches!(diagnostic.severity(), Severity::Error | Severity::Warning))
    .map(|diagnostic| warning(name, diagnostic))
    .collect();
  match omitted {
    0 => {}
    1 => lines.push(format!("{name}: {WARNING_WORD}: {ONE_MORE_DIAGNOSTIC}")),
    count => lines.push(format!("{name}: {WARNING_WORD}: {count} {MORE_DIAGNOSTICS}")),
  }
  lines
}

/// The line of one diagnostic: the input's name, the severity, the code and the message, then in parentheses the
/// parts of its location that it has: its stream, its source where it is not the primary input, its offset in that
/// source and its logical offset.
fn warning(name: &str, diagnostic: &Diagnostic) -> String {
  let mut location = Vec::new();
  if let Some(stream) = diagnostic.stream() {
    location.push(format!("{STREAM_WORD} {stream}"));
  }
  let source = diagnostic.source_identifier();
  if source.value() != 0 {
    location.push(format!("{SOURCE_WORD} {source}"));
  }
  if let Some(offset) = diagnostic.offset() {
    location.push(format!("{BYTE_WORD} {offset}"));
  }
  if let Some(offset) = diagnostic.logical_offset() {
    location.push(format!("{LOGICAL_BYTE_WORDS} {offset}"));
  }
  let line = format!(
    "{name}: {}: {}: {}",
    diagnostic.severity().as_str(),
    diagnostic.code().as_str(),
    diagnostic.message()
  );
  if location.is_empty() {
    line
  } else {
    format!("{line} ({})", location.join(LIST_SEPARATOR))
  }
}
