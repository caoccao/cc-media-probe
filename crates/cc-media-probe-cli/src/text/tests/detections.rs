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

//! The block of a detection (`docs/design/cli.md` section 8.5): each outcome, among them an ambiguous one with two
//! candidates of equal confidence and insufficient data with the bytes needed as a total and a limit as its reason,
//! with the error's line on standard error for insufficient data and an unknown format; and the marker of a path
//! that is not valid Unicode on each outcome's block and on every line of an error without a partial report that
//! begins a message, the cause chain's lines without it, beside a name that holds a real U+FFFD.

use serde_json::{Value, json};

use super::builders::{document, entry, error_record, lossy, usage};
use super::harness::check_document;

/// A detection of that outcome with those other members.
fn detection(outcome: &str, members: Value) -> Value {
  let mut detection = json!({ "schema_version": "1.0", "outcome": outcome, "candidates": [], "usage": usage() });
  if let (Value::Object(detection), Value::Object(members)) = (&mut detection, members) {
    detection.extend(members);
  }
  detection
}

/// The entries of each detection outcome, in the order of `cli.md` section 8.5, for inputs of that name.
fn every_outcome(name: &str) -> Vec<Value> {
  let candidates = json!([{ "format": "mp4", "confidence": 50 }, { "format": "quicktime", "confidence": 50 }]);
  let shortfall = json!({ "kind": "limit_exhausted", "limit": "bytes_read" });
  vec![
    entry(
      name,
      "ok",
      "detection",
      detection("identified", json!({ "format": "matroska", "confidence": 100 })),
    ),
    entry(
      name,
      "partial",
      "detection",
      detection("family_only", json!({ "format": "riff" })),
    ),
    entry(
      name,
      "partial",
      "detection",
      detection("ambiguous", json!({ "candidates": candidates })),
    ),
    entry(
      name,
      "partial",
      "detection",
      detection(
        "hint_only",
        json!({ "hint": { "format": "matroska", "origin": "file_name" } }),
      ),
    ),
    entry(
      name,
      "error",
      "detection",
      detection(
        "insufficient_data",
        json!({ "bytes_needed": 8, "insufficient_reason": shortfall }),
      ),
    ),
    entry(name, "error", "detection", detection("unknown", json!({}))),
  ]
}

#[test]
fn each_outcome_of_a_detection() {
  check_document("detections", &document("1.0", every_outcome("movie.mkv")));
}

#[test]
fn a_lossy_path_carries_its_marker_on_every_line_that_begins_a_message() {
  let mut entries: Vec<Value> = every_outcome("caf\u{fffd}.mkv").into_iter().map(lossy).collect();
  let missing = error_record(&["No such file or directory (os error 2)", "the volume is gone"]);
  entries.push(lossy(entry("caf\u{fffd}.mkv", "error", "error", missing.clone())));
  entries.push(entry("caf\u{fffd}.mkv", "error", "error", missing));
  let identified = detection("identified", json!({ "format": "matroska", "confidence": 100 }));
  entries.push(entry("caf\u{fffd}.mkv", "ok", "detection", identified));
  check_document("lossy-inputs", &document("1.0", entries));
}
