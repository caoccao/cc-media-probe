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

//! The order in which the requests of companion lookup were made and answered (`api.md` section 13; `json-output.md`
//! section 7.2), as the review of plan revision 292 asked. Requests take their identifiers in order, and each is
//! answered, its reason recorded, before the next is made:
//!
//! - **A request's reason follows none that names a later source.** The review read the reason of request 2 ahead of
//!   that of request 1.
//! - **The first reason of the companions follows no request that gave none,** whose own reason came earlier, though it
//!   was only counted.
//! - **A request that ended at one limit did not end at another,** a limit of a newer version among them, so an
//!   exhausted limit of lookup that no request met refused a companion for good. The review read such a report whose
//!   last request had opened nothing.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::Completeness;
use cc_media_probe::error::ErrorRecord;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::companion_lookup::{LOOKUP, completeness_of, reads_or_says, refused};
use crate::fixtures::{companion_source, error_record, failed_primary, observing, primary_source, with, with_sources};
use crate::later_formats::{object_file, report_of};

/// Whether the value reads, where nothing but what it says of lookup keeps it from being read.
fn in_order<Type: DeserializeOwned>(value: &Value) -> bool {
  reads_or_says::<Type>(value, LOOKUP)
}

/// The reason of that part and kind that names a source.
fn of(part: &str, source: &str, kind: &str) -> Value {
  let mut reason = json!({ "part": part, "source_identifier": source, "reason": { "kind": kind } });
  if part == "headers" {
    reason["stream"] = json!(0);
  }
  if kind == "companion_limited" {
    reason["reason"]["limit"] = json!("bytes_read");
  }
  reason
}

#[test]
fn the_reasons_of_the_requests_stand_in_their_order() {
  let missing = |source: &str| of("companions", source, "companion_not_found");
  let declined = |source: &str| of("companions", source, "companion_declined");
  let cut = |source: &str| of("companions", source, "truncated_input");
  let newer = |source: &str| of("companions", source, "future_kind");
  for (reasons, expected) in [
    (vec![missing("1"), missing("2")], true),
    // The review's case.
    (vec![missing("2"), missing("1")], false),
    (vec![missing("2"), declined("1")], false),
    (vec![refused("working_memory"), missing("2"), missing("1")], false),
    // What lies in a later companion was read after every earlier request was answered, and one that was opened before
    // is read on.
    (vec![cut("2"), missing("1")], false),
    (vec![missing("2"), cut("1")], true),
    (vec![cut("1"), missing("2"), cut("1")], true),
    // One that is repeated contradicts nothing, and when one of a newer version came, only that version knows.
    (vec![missing("1"), missing("2"), missing("1")], true),
    (vec![newer("2"), missing("1")], true),
    (vec![missing("2"), newer("1")], true),
  ] {
    let completeness = completeness_of("cut_short", &reasons);
    assert_eq!(in_order::<Completeness>(&completeness), expected, "{reasons:?}");
    // The first one tells it alone where it was not kept.
    let mut unkept = completeness;
    unkept["reasons"] = json!(reasons[1..]);
    unkept["record"]["omitted_reasons"] = json!("1");
    let exhausted = unkept["record"]["exhausted"].as_array_mut().unwrap();
    exhausted.push(json!("retained_data"));
    // The first reason is not repeated where it was not kept.
    if reasons.first() != reasons.last() {
      assert_eq!(in_order::<Completeness>(&unkept), expected, "{reasons:?}");
    }
  }
  // A reason of a header that names a later source came after the answers too, where the list keeps both.
  for (source, expected) in [("1", true), ("3", false)] {
    let header = of("headers", source, "truncated_input");
    let mut short = completeness_of("cut_short", &[refused("working_memory"), missing("2")]);
    short["headers"] = json!("incomplete");
    short["reasons"] = json!([refused("working_memory"), header, missing("2")]);
    short["record"]["first_reasons"] = json!([header, refused("working_memory")]);
    assert_eq!(in_order::<Completeness>(&short), expected, "{source}");
  }
}

/// A report and what an error observed beside two requests that gave no companion, of whose reasons the record keeps
/// that of the first alone.
#[test]
fn the_first_reason_is_that_of_the_first_request_that_gave_no_companion() {
  let entry = |source: &str, outcome: &str| {
    let entry = companion_source(source, outcome);
    match outcome {
      "not_found" => with(entry, "reason", json!({ "kind": "companion_not_found" })),
      "limit_reached" => with(
        entry,
        "reason",
        json!({ "kind": "companion_limited", "limit": "future_limit" }),
      ),
      _ => entry,
    }
  };
  for (outcome, named, expected) in [
    ("not_found", "1", true),
    ("not_found", "2", false),
    ("opened", "2", true),
    ("future_outcome", "2", true),
    // What a limit of a newer version stops, it can stop later.
    ("limit_reached", "2", true),
  ] {
    let entries = [entry("1", outcome), entry("2", "not_found")];
    let first = of("companions", named, "companion_not_found");
    let mut report = report_of("dvd_video");
    report["completeness"] = completeness_of("cut_short", std::slice::from_ref(&first));
    let record = &mut report["completeness"]["record"];
    record["omitted_reasons"] = json!("2");
    record["exhausted"] = json!(["retained_data"]);
    if outcome == "limit_reached" {
      record["exhausted"] = json!(["retained_data", "future_limit"]);
      record["first_stopped"] = json!([{ "limit": "future_limit", "part": "companions" }]);
    }
    let sources = |first: Value| json!([first, entries[0], entries[1]]);
    let report = with_sources(report, sources(primary_source()));
    assert_eq!(in_order::<MediaReport>(&report), expected, "{outcome} {named}");
    let mut error = observing(error_record("1.0"), &sources(failed_primary()));
    error["format"] = json!("dvd_video");
    error["record"] = report["completeness"]["record"].clone();
    assert_eq!(in_order::<ErrorRecord>(&error), expected, "{outcome} {named}");
  }
}

/// The review's case: the last request ended at a limit of a newer version, which is not that of the sources opened, so
/// that one refused a companion after it, and the request had opened the source that reached it.
#[test]
fn a_request_that_ended_at_another_limit_did_not_exhaust_that_of_the_sources() {
  let limited = |limit: &str| json!({ "kind": "companion_limited", "limit": limit });
  for (own, opens, expected) in [
    (limited("future_limit"), 0, false),
    (limited("future_limit"), 1, true),
    (limited("bytes_read"), 0, false),
    // A resolver answered with that limit, which so refused none, and a reason of a newer kind can be of any.
    (limited("sources_opened"), 0, true),
    (json!({ "kind": "future_kind" }), 0, true),
  ] {
    let first = json!({ "part": "companions", "source_identifier": "1", "reason": own });
    let mut report = report_of("dvd_video");
    report["completeness"] = completeness_of("cut_short", std::slice::from_ref(&first));
    let limits: Vec<&str> = ["bytes_read", "sources_opened", "future_limit"]
      .into_iter()
      .filter(|limit| *limit == "sources_opened" || own["limit"] == **limit)
      .collect();
    let record = &mut report["completeness"]["record"];
    let pair = |limit: &&str| json!({ "limit": limit, "part": "companions" });
    record["first_stopped"] = limits.iter().map(pair).collect();
    let mut exhausted = limits;
    exhausted.insert(usize::from(exhausted.contains(&"bytes_read")), "retained_data");
    record["exhausted"] = json!(exhausted);
    record["omitted_reasons"] = json!("1");
    report["external_references"] = json!([object_file("VTS_01_9.VOB", &Value::Null)]);
    let refuses = own["limit"] != "sources_opened" && own["kind"] != "future_kind";
    if !refuses {
      report["external_references"] = json!([]);
    }
    let entry = with(companion_source("1", "limit_reached"), "reason", own.clone());
    let mut report = with_sources(report, json!([primary_source(), entry]));
    report["usage"]["sources_opened"] = json!(opens);
    assert_eq!(in_order::<MediaReport>(&report), expected, "{own} {opens}");
  }
}
