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

//! What a report says of what lies in a companion, beside whether its source was opened and gave a byte (`api.md`
//! section 5.4), as the review of plan revision 291 asked, which read a header cut inside a companion that was not
//! found and one partly parsed out of a companion that gave no byte. That of revision 292 read one beside a usage whose
//! every byte the probed file had given, one refused for what a newer version said of it, and a companion that was not
//! found named as a source that failed.

use cc_media_probe::MediaReport;
use cc_media_probe::error::ErrorRecord;
use serde_json::{Value, json};

use crate::companion_lookup::{LOOKUP, reads, reads_or_says};
use crate::fixtures::{companion_source, failed_primary, failure_of, primary_source, stream, with, with_sources};
use crate::later_formats::{object_file_entry, opened, report_of, short_of, title_set};

const NOT_FOUND: &str = "not_found_within_budget";
const PARTIAL: &str = "partially_parsed_for_lack_of_bytes";

/// Whether the report reads, where nothing but the sources of its companions keeps it from being read.
fn has_sources(report: &Value) -> bool {
  let message = "a report tells more of what lies in its companions than those that were opened and the bytes read";
  reads_or_says::<MediaReport>(report, message)
}

/// The entry of a title's first object file of that outcome, with those bytes read where any are given.
fn object_file(outcome: &str, bytes: Option<u64>) -> Value {
  let entry = object_file_entry("1", "VTS_01_1.VOB", outcome);
  bytes.map_or(entry.clone(), |bytes| with(entry, "bytes_read", json!(bytes)))
}

/// A header that ends inside a companion says that it was opened, and one that is damaged there that it gave a byte.
#[test]
fn a_header_ends_only_inside_a_companion_that_was_opened() {
  for (state, kind, needs_a_byte) in [
    (NOT_FOUND, "truncated_input", false),
    (PARTIAL, "truncated_input", true),
    ("malformed", "damaged_structure", true),
  ] {
    let report = opened(state, &json!({ "kind": kind }));
    for (outcome, bytes, count, expected) in [
      ("opened", None, 1, true),
      ("opened", Some(9), 1, true),
      ("opened", Some(0), 1, !needs_a_byte),
      ("failed", None, 1, true),
      ("failed", None, 0, false),
      ("failed", Some(0), 1, !needs_a_byte),
      ("failed", Some(0), 0, false),
      ("future_outcome", None, 1, true),
      ("future_outcome", None, 0, false),
    ] {
      let mut report = with_sources(report.clone(), json!([primary_source(), object_file(outcome, bytes)]));
      report["usage"]["sources_opened"] = json!(count);
      assert_eq!(has_sources(&report), expected, "{state} {outcome} {bytes:?} {count}");
    }
    // One that was not found, declined or closed again at once has none, whose own reason stands beside the header's.
    for (outcome, own) in [
      ("not_found", json!({ "kind": "companion_not_found" })),
      ("declined", json!({ "kind": "companion_declined" })),
      (
        "limit_reached",
        json!({ "kind": "companion_limited", "limit": "working_memory" }),
      ),
    ] {
      let entry = with(object_file(outcome, None), "reason", own.clone());
      let mut report = with_sources(report.clone(), json!([primary_source(), entry]));
      let reason = json!({ "part": "companions", "source_identifier": "1", "reason": own });
      report["completeness"]["reasons"].as_array_mut().unwrap().push(reason);
      if own.get("limit").is_some() {
        report["completeness"]["record"]["exhausted"] = json!(["working_memory"]);
        report["completeness"]["record"]["first_stopped"] =
          json!([{ "limit": "working_memory", "part": "companions" }]);
      }
      // The reasons say both of it, so that they contradict each other alone.
      assert!(!reads::<MediaReport>(&report), "{state} {outcome}");
    }
  }
}

/// The review's case: the first object file gave no byte and the second was not found, so nothing of the header was
/// read. A source that an alias names gave what the alias was read through it for.
#[test]
fn a_part_of_a_header_comes_from_a_companion_that_gave_a_byte() {
  let missing = json!({ "kind": "companion_not_found" });
  let last = with(
    object_file_entry("2", "VTS_01_2.VOB", "not_found"),
    "reason",
    missing.clone(),
  );
  for (state, needs_a_byte) in [(NOT_FOUND, false), (PARTIAL, true)] {
    let mut report = title_set(state, "cut_short", &missing, Some("2"));
    let second = json!({ "kind": "expected_companion", "identifier": "01_2", "location": "VTS_01_2.VOB" });
    report["external_references"].as_array_mut().unwrap().push(second);
    for (bytes, expected) in [(None, true), (Some(1), true), (Some(0), !needs_a_byte)] {
      let sources = json!([primary_source(), object_file("opened", bytes), last]);
      let mut report = with_sources(report.clone(), sources);
      report["usage"]["bytes_read"] = json!(8);
      assert_eq!(has_sources(&report), expected, "{state} {bytes:?}");
      let primary = with(primary_source(), "bytes_read", json!(bytes.unwrap_or(1)));
      let alias = with(object_file("opened", None), "alias_of", json!("0"));
      report["sources"] = json!([primary, alias, last]);
      assert_eq!(has_sources(&report), expected, "{state} {bytes:?}");
    }
  }
}

/// The review's cases: the bytes that the usage counts beyond those of the other entries are all that a companion whose
/// entry does not say can have given, one at least for each that something was read in.
#[test]
fn the_companions_gave_no_more_bytes_than_the_usage_counts() {
  let cut = json!({ "kind": "truncated_input" });
  for (primary, total, expected) in [(64, 64, false), (63, 64, true), (0, 0, false), (0, 1, true)] {
    for (state, needs_a_byte) in [(NOT_FOUND, false), (PARTIAL, true)] {
      let given = with(primary_source(), "bytes_read", json!(primary));
      let mut report = with_sources(opened(state, &cut), json!([given, object_file("opened", None)]));
      report["usage"]["bytes_read"] = json!(total);
      assert_eq!(
        has_sources(&report),
        expected || !needs_a_byte,
        "{state} {primary} {total}"
      );
    }
  }
  let damage = |source: &str| json!({ "part": "companions", "source_identifier": source, "reason": { "kind": "damaged_structure" } });
  for (damaged, total, expected) in [
    (vec!["1"], 0, false),
    (vec!["1"], 1, true),
    (vec!["1", "2"], 1, false),
    (vec!["1", "2"], 2, true),
    // Two structures of one companion.
    (vec!["1", "1"], 1, true),
  ] {
    let mut report = report_of("dvd_video");
    report["completeness"]["companions"] = json!("cut_short");
    let reasons: Vec<Value> = damaged.iter().map(|source| damage(source)).collect();
    report["completeness"]["reasons"] = json!(reasons);
    report["completeness"]["record"]["first_reasons"] = json!([reasons[0]]);
    let second = object_file_entry("2", "VTS_01_2.VOB", "opened");
    let mut report = with_sources(report, json!([primary_source(), object_file("opened", None), second]));
    report["usage"]["bytes_read"] = json!(total);
    assert_eq!(has_sources(&report), expected, "{damaged:?} {total}");
  }
}

/// The review's case: a reason of a newer kind, or one that names a limit of a newer version, tells no place of the
/// header, whatever companion it names (`json-output.md` section 7.2).
#[test]
fn a_reason_of_a_newer_version_does_not_say_where_a_header_lies() {
  let cut = json!({ "kind": "truncated_input" });
  let missing = json!({ "kind": "companion_not_found" });
  for (reason, expected) in [
    (json!({ "kind": "future_kind" }), true),
    (json!({ "kind": "limit_exhausted", "limit": "future_limit" }), true),
    (cut.clone(), false),
  ] {
    let mut report = report_of("dvd_video");
    let audio = with(
      stream(0, "audio"),
      "header_status",
      json!({ "state": PARTIAL, "reason": cut }),
    );
    report["streams"] = json!([audio]);
    report["completeness"]["headers"] = json!("incomplete");
    report["completeness"]["companions"] = json!("cut_short");
    let own = json!({ "part": "headers", "stream": 0, "reason": cut });
    let of_the_companion = json!({ "part": "companions", "source_identifier": "1", "reason": missing });
    let mut report = short_of(report, &[own, of_the_companion]);
    let named = json!({ "part": "headers", "stream": 0, "source_identifier": "1", "reason": reason });
    let own_too = reason == cut;
    if own_too {
      report["completeness"]["reasons"][0] = named.clone();
      report["completeness"]["record"]["first_reasons"][0] = named;
    } else {
      report["completeness"]["reasons"].as_array_mut().unwrap().push(named);
    }
    if reason.get("limit").is_some() {
      report["completeness"]["record"]["exhausted"] = json!(["future_limit"]);
      report["completeness"]["record"]["first_stopped"] = json!([{ "limit": "future_limit", "part": "headers" }]);
    }
    let entry = with(object_file("not_found", None), "reason", missing.clone());
    let mut report = with_sources(report, json!([primary_source(), entry]));
    report["usage"]["bytes_read"] = json!(9);
    assert_eq!(reads::<MediaReport>(&report), expected, "{reason}");
  }
}

/// The review's case: `source_failed` names a source that failed (section 5.5), a companion or the probed file, in a
/// report, in the state of a header, which names none, and in what an error observed.
#[test]
fn a_source_that_a_reason_says_failed_did() {
  // A source that gave no companion did not fail either, which its reasons say alone.
  let says = |value: &Value| {
    let messages = [
      "a reason says that a source failed whose entry says that it did not",
      LOOKUP,
    ];
    let read = serde_json::from_value::<MediaReport>(value.clone()).map_err(|error| error.to_string());
    let is_meant = |error: &String| messages.iter().any(|message| error.starts_with(message));
    assert!(read.as_ref().err().is_none_or(is_meant), "{read:?}");
    read.is_ok()
  };
  let failure = json!({ "kind": "source_failed" });
  let missing = json!({ "kind": "companion_not_found" });
  for (outcome, own, expected) in [
    ("failed", None, true),
    ("future_outcome", None, true),
    ("opened", None, false),
    ("not_found", Some(&missing), false),
  ] {
    let entry = object_file(outcome, None);
    let entry = own.map_or(entry.clone(), |own| with(entry, "reason", own.clone()));
    let sources = json!([primary_source(), entry]);
    let of =
      |source: &str, reason: &Value| json!({ "part": "companions", "source_identifier": source, "reason": reason });
    let mut report = report_of("dvd_video");
    report["completeness"]["companions"] = json!("cut_short");
    let reasons: Vec<Value> = own
      .map(|own| of("1", own))
      .into_iter()
      .chain([of("1", &failure)])
      .collect();
    report["completeness"]["reasons"] = json!(reasons);
    report["completeness"]["record"]["first_reasons"] = json!([reasons[0]]);
    let report = with_sources(report, sources.clone());
    assert_eq!(says(&report), expected, "{outcome}");
    // The probed file did not fail beside it.
    let mut of_the_primary = report.clone();
    let last = of_the_primary["completeness"]["reasons"].as_array_mut().unwrap();
    *last.last_mut().unwrap() = json!({ "part": "tags", "source_identifier": "0", "reason": failure });
    let tags = json!({ "part": "tags", "source_identifier": "0", "reason": failure });
    of_the_primary["completeness"]["tags"] = json!("incomplete");
    let companions = &of_the_primary["completeness"]["reasons"].as_array().unwrap()[..reasons.len() - 1];
    let first: Vec<Value> = [tags].into_iter().chain(companions.iter().take(1).cloned()).collect();
    of_the_primary["completeness"]["record"]["first_reasons"] = json!(first);
    if own.is_none() {
      of_the_primary["completeness"]["companions"] = json!("complete");
    }
    assert!(!says(&of_the_primary), "{outcome}");
    // It is the one that did, and the companion then did not.
    let mut failed = of_the_primary;
    failed["sources"][0]["outcome"] = json!("failed");
    if outcome == "failed" {
      failed["sources"][1]["outcome"] = json!("opened");
    }
    assert!(says(&failed), "{outcome}");
    // The state of a header names no source, so any that failed can be its own.
    let mut of_a_header = report_of("dvd_video");
    of_a_header["streams"] = json!([with(
      stream(0, "audio"),
      "header_status",
      json!({ "state": NOT_FOUND, "reason": failure })
    )]);
    of_a_header["completeness"]["headers"] = json!("incomplete");
    let header = json!({ "part": "headers", "stream": 0, "reason": failure });
    let companions = own.map(|own| of("1", own));
    of_a_header["completeness"]["companions"] = json!(if own.is_some() { "cut_short" } else { "complete" });
    let firsts: Vec<Value> = [header.clone()].into_iter().chain(companions.clone()).collect();
    let mut of_a_header = with_sources(short_of(of_a_header, &firsts), sources.clone());
    // The answer of a request came before the failure.
    let recorded: Vec<Value> = companions.into_iter().chain([header]).collect();
    of_a_header["completeness"]["reasons"] = json!(recorded);
    assert_eq!(says(&of_a_header), expected, "{outcome}");
  }
  let observed = |outcome: &str| {
    let first = json!({ "part": "companions", "source_identifier": "1", "reason": failure });
    let companion = companion_source("1", outcome);
    let mut error = if outcome == "opened" {
      failure_of("0", None, &json!([failed_primary(), companion]))
    } else {
      let sources = json!([primary_source(), companion]);
      failure_of("1", companion.get("attempted_identity"), &sources)
    };
    error["format"] = json!("dvd_video");
    error["record"]["first_reasons"] = json!([first]);
    serde_json::from_value::<ErrorRecord>(error).is_ok()
  };
  assert!(observed("failed") && observed("future_outcome") && !observed("opened"));
}

/// A place in a companion, which a diagnostic or an error names, lies in one that was opened.
#[test]
fn a_place_lies_in_a_companion_that_was_opened() {
  let cause = json!({ "kind": "truncated_input" });
  let report = opened(NOT_FOUND, &cause);
  let companions = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "source_failed" } });
  for (offset, count, expected) in [
    (None, 0, true),
    (None, 1, true),
    (Some(5), 1, true),
    (Some(5), 0, false),
  ] {
    let mut diagnostic = json!({
      "severity": "warning", "code": "future.code", "message": "a place", "source_identifier": "1",
    });
    if let Some(offset) = offset {
      diagnostic["offset"] = json!(offset);
    }
    let sources = json!([primary_source(), object_file("failed", None)]);
    let mut named = with_sources(with(report.clone(), "diagnostics", json!([diagnostic])), sources);
    named["streams"] = json!([]);
    named["completeness"]["headers"] = json!("complete");
    let mut named = short_of(named, std::slice::from_ref(&companions));
    named["usage"]["sources_opened"] = json!(count);
    assert_eq!(has_sources(&named), expected, "{offset:?} {count}");
    let failed = companion_source("1", "failed");
    let sources = json!([primary_source(), failed]);
    let mut error = failure_of("1", Some(&failed["attempted_identity"]), &sources);
    error["format"] = json!("dvd_video");
    error["record"]["first_reasons"] = json!([companions]);
    error["usage"]["sources_opened"] = json!(count);
    if let Some(offset) = offset {
      error["offset"] = json!(offset);
    }
    assert_eq!(
      reads_or_says::<ErrorRecord>(&error, LOOKUP),
      expected,
      "{offset:?} {count}"
    );
  }
}
