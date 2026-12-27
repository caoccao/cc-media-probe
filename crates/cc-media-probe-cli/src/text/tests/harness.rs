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

//! What the formatter's tests share: a document read back as text mode lays it out, and the snapshots of
//! `tests/snapshots/formatter/`, which hold its standard output and standard error.

use cc_media_probe::document::Document;
use serde_json::Value;

use crate::tests::snapshots::{assert_every_case_listed, check};
use crate::text::{escaped_line, render};

/// The kind of the formatter's snapshots.
const KIND: &str = "formatter";

/// Every case of the formatter, one folder of `tests/snapshots/formatter/` each.
const CASES: &[&str] = &[
  "codecs",
  "companion",
  "detections",
  "diagnostics",
  "discovery-of-stream",
  "errors",
  "escaping",
  "estimates",
  "every-value",
  "kept-and-record-reasons",
  "lossy-inputs",
  "no-streams",
  "one-more-reason",
  "reasons-from-the-record",
  "section-statuses",
  "single-reason-not-kept",
];

/// Reads `document` as a `Document`, lays out each entry as text mode does, and compares standard output and
/// standard error with the snapshot `case`.
pub(super) fn check_document(case: &str, document: &Value) {
  let document: Document = match serde_json::from_value(document.clone()) {
    Ok(document) => document,
    Err(error) => panic!("{case}: {error}"),
  };
  let mut output = String::new();
  let mut errors = String::new();
  for entry in document.results() {
    let rendered = render(entry);
    if !rendered.block.is_empty() {
      if !output.is_empty() {
        output.push('\n');
      }
      rendered
        .block
        .iter()
        .for_each(|line| output.push_str(&escaped_line(line)));
    }
    rendered
      .messages
      .iter()
      .for_each(|line| errors.push_str(&escaped_line(line)));
  }
  let parts = [("standard-output", output), ("standard-error", errors)];
  check(KIND, CASES, case, &parts, Vec::new());
}

#[test]
fn every_snapshot_has_its_case() {
  assert_every_case_listed(KIND, CASES);
}
