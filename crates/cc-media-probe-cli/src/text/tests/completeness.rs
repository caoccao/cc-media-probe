/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The completeness lines (`docs/design/cli.md` section 8.4): the record's first reasons of the parts that the kept
//! reasons do not name, in the order of `Part`, with the count of the reasons still unprinted, when the retained
//! data emptied the list; a single reason not kept, which ends with the record's line and no count; one more reason
//! in the singular; a kept reason beside the record's reasons of two parts; and a reason of discovery that names
//! a stream.

use serde_json::{Value, json};

use super::builders::{completeness, document, entry, record, report, stream};
use super::harness::check_document;

/// A part reason of `truncated_input` against that part.
fn truncated(part: &str) -> Value {
  json!({ "part": part, "reason": { "kind": "truncated_input" } })
}

/// A report whose tags and chapters fell short, whose kept reasons are `kept`, and whose record holds
/// `first_reasons`, `omitted` reasons not kept, and the limits `exhausted` with the parts that they stopped first.
fn short_report(kept: Value, first_reasons: Value, omitted: &str, stopped: Value) -> Value {
  let exhausted: Vec<Value> = stopped
    .as_array()
    .unwrap()
    .iter()
    .map(|record| record["limit"].clone())
    .collect();
  let mut fixed = record();
  fixed["exhausted"] = json!(exhausted);
  fixed["first_stopped"] = stopped;
  fixed["first_reasons"] = first_reasons;
  fixed["omitted_reasons"] = json!(omitted);
  let mut statuses = completeness();
  statuses["tags"] = json!("incomplete");
  statuses["chapters"] = json!("incomplete");
  statuses["reasons"] = kept;
  statuses["record"] = fixed;
  let mut short = report();
  short["completeness"] = statuses;
  short
}

/// The record of the retained data, which stopped the tags first.
fn retained_data_stopped_tags() -> Value {
  json!([{ "limit": "retained_data", "part": "tags" }])
}

/// Checks the snapshot `case` of the report `short` of the input `short.mkv`.
fn check_short(case: &str, short: Value) {
  check_document(
    case,
    &document("1.0", vec![entry("short.mkv", "partial", "report", short)]),
  );
}

#[test]
fn the_record_gives_the_reasons_that_the_retained_data_left_out() {
  let first = json!([truncated("tags"), truncated("chapters")]);
  check_short(
    "reasons-from-the-record",
    short_report(json!([]), first, "5", retained_data_stopped_tags()),
  );
}

#[test]
fn a_single_reason_not_kept_ends_with_the_record_line() {
  let mut short = short_report(json!([]), json!([truncated("tags")]), "1", retained_data_stopped_tags());
  short["completeness"]["chapters"] = json!("complete");
  check_short("single-reason-not-kept", short);
}

#[test]
fn one_more_reason_in_the_singular() {
  let mut short = short_report(json!([]), json!([truncated("tags")]), "2", retained_data_stopped_tags());
  short["completeness"]["chapters"] = json!("complete");
  check_short("one-more-reason", short);
}

#[test]
fn a_kept_reason_beside_the_record_reasons_of_two_parts() {
  let streams = json!({ "part": "discovery", "reason": { "kind": "limit_exhausted", "limit": "streams" } });
  let first = json!([streams, truncated("tags"), truncated("chapters")]);
  let stopped = json!([
    { "limit": "retained_data", "part": "tags" },
    { "limit": "streams", "part": "discovery" },
  ]);
  let mut short = short_report(json!([streams]), first, "4", stopped);
  short["completeness"]["discovery"] = json!("incomplete");
  check_short("kept-and-record-reasons", short);
}

#[test]
fn a_reason_of_discovery_names_its_stream() {
  let reason = json!({ "part": "discovery", "stream": 1, "reason": { "kind": "truncated_input" } });
  let mut short = report();
  short["streams"] = json!([stream(0, "video", "h264"), stream(1, "audio", "aac")]);
  short["completeness"]["discovery"] = json!("incomplete");
  short["completeness"]["reasons"] = json!([reason]);
  short["completeness"]["record"]["first_reasons"] = json!([reason]);
  check_short("discovery-of-stream", short);
}
