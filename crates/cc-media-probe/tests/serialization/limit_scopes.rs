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

//! The parts that a limit can stop and the limits that can stop a companion (`api.md` sections 4.5, 5.3, 5.5 and 13;
//! plan section 7.5), as the maintainer chose at the seventh review of the third slice's first part, which read the
//! companion requests paired with the tags, a report whose stream limit stopped detection, a companion refused before
//! its request by the stream limit, and an insufficient detection whose reason named the companion requests, a cause
//! that the error of the same detection refuses:
//!
//! - **A limit that the prober or companion lookup alone charges** stops only some parts, wherever it stands against
//!   one: the stream limit discovery, and what the later links of a chain hold; the per-stream header limit the
//!   headers, what a comment header holds, the timing, and discovery or the companions, where it cut a second header
//!   that they hold, that of a later sample description of a track or of another form (the reviews of revision 247 of
//!   plan Phase 4, task 9, and of plan revisions 269 and 278), the companions after the headers, where it cut a
//!   stream's only header in one of them (that of revision 279), and discovery before the headers, where it cut the
//!   first frame of a type-1 DV stream (that of revision 281; `dv_frames.rs`); the payload limit the
//!   attachments; and the companion requests and sources opened the companions. The stream limit stops discovery first,
//!   wherever it stops a part (the review of plan revision 270). A limit or a part of a newer version is not checked.
//! - **A companion refused by a limit** names the request limit, the source limit, the retained data or the working
//!   memory before its request, the last where the allocator refused the request's entry (the review of plan revision
//!   284), and the request, source or read limit, or the working memory, after it.

use cc_media_probe::completeness::{HeaderStatus, HeadersStatus, LimitRecord, PartReason};
use cc_media_probe::error::{CandidateCheck, ErrorRecord};
use cc_media_probe::source::SourceEntry;
use cc_media_probe::{Detection, MediaReport};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::fixtures::{
  companion_source, detection, detection_stopped, error_record, record, report, stream, with, without,
};
use crate::stream_records::report_of;

/// The parts that this version knows.
const PARTS: [&str; 8] = [
  "detection",
  "discovery",
  "headers",
  "tags",
  "chapters",
  "attachments",
  "timing",
  "companions",
];

/// The limits that the prober or companion lookup alone charges, with the parts that each can stop.
const SCOPES: [(&str, &[&str]); 5] = [
  ("streams", &["discovery", "tags", "chapters", "attachments", "timing"]),
  (
    "header_bytes_per_stream",
    &[
      "discovery",
      "headers",
      "tags",
      "chapters",
      "attachments",
      "timing",
      "companions",
    ],
  ),
  ("retained_payloads", &["attachments"]),
  ("companion_requests", &["companions"]),
  ("sources_opened", &["companions"]),
];

/// The limits that every activity can charge, and one of a newer version.
const GENERAL_LIMITS: [&str; 7] = [
  "bytes_read",
  "working_memory",
  "retained_data",
  "decompressed_output",
  "work_units",
  "nesting_depth",
  "future_limit",
];

fn reads<Record: DeserializeOwned>(value: &Value) -> bool {
  serde_json::from_value::<Record>(value.clone()).is_ok()
}

/// A reason of that kind that names that limit.
fn naming(kind: &str, limit: &str) -> Value {
  json!({ "kind": kind, "limit": limit })
}

/// A record whose limit stopped that part first, whose first reason the input's end gave, with the declaration that the
/// stream limit refuses.
fn paired(limit: &str, part: &str) -> Value {
  let mut record = with(record(), "exhausted", json!([limit]));
  record["first_stopped"] = json!([{ "limit": limit, "part": part }]);
  record["first_reasons"] = json!([{ "part": part, "reason": { "kind": "truncated_input" } }]);
  if limit == "streams" {
    record["omitted_declarations"] = json!("1");
  }
  record
}

/// The check of a candidate of that state whose cause is that limit exhausted.
fn checked(state: &str, limit: &str) -> Value {
  let check = json!({ "format": "mp4", "confidence": 60, "state": state });
  with(check, "reason", naming("limit_exhausted", limit))
}

/// A companion's reason that a limit gave, with its source where its request was made.
fn limited(source: Option<&str>, limit: &str) -> Value {
  let mut reason = json!({ "part": "companions", "reason": naming("companion_limited", limit) });
  if let Some(source) = source {
    reason["source_identifier"] = json!(source);
  }
  reason
}

#[test]
fn a_limit_that_one_activity_charges_is_paired_only_with_a_part_of_that_activity() {
  // The review's cases among them: the companion requests paired with the tags, and the stream limit with detection.
  for (limit, scope) in SCOPES {
    let first = if limit == "streams" { &["discovery"] } else { scope };
    for part in PARTS {
      assert_eq!(
        reads::<LimitRecord>(&paired(limit, part)),
        first.contains(&part),
        "{limit} {part}"
      );
    }
    // The stream limit refuses nothing but a declaration, which discovery then lacks beside the newer part, and those
    // of lookup nothing but a companion.
    let own = match limit {
      "streams" => Some("discovery"),
      "companion_requests" | "sources_opened" => Some("companions"),
      _ => None,
    };
    let mut newer = paired(limit, "future_part");
    assert_eq!(reads::<LimitRecord>(&newer), own.is_none(), "{limit}");
    let of_its_own = paired(limit, own.unwrap_or("discovery"))["first_reasons"][0].clone();
    newer["first_reasons"].as_array_mut().unwrap().insert(0, of_its_own);
    assert!(reads::<LimitRecord>(&newer), "{limit}");
  }
  for limit in GENERAL_LIMITS {
    for part in PARTS {
      assert!(reads::<LimitRecord>(&paired(limit, part)), "{limit} {part}");
    }
  }
  // The review's case in a report: the stream limit said to have stopped detection.
  let stopped = |limit: &str| {
    let mut stopped = report("1.0");
    stopped["completeness"]["detection"] = json!("incomplete");
    stopped["completeness"]["record"] = paired(limit, "detection");
    let first = stopped["completeness"]["record"]["first_reasons"][0].clone();
    let named = json!({ "part": "detection", "reason": naming("limit_exhausted", limit) });
    stopped["completeness"]["reasons"] = json!([first, named]);
    stopped
  };
  assert!(reads::<MediaReport>(&stopped("nesting_depth")));
  assert!(!reads::<MediaReport>(&stopped("streams")));
}

#[test]
fn the_stream_limit_stops_discovery_first_wherever_it_stops_a_part() {
  let reason = |part: &str| json!({ "part": part, "reason": naming("limit_exhausted", "streams") });
  let stopped = |parts: &[&str], first: &str| {
    let mut stopped = report("1.0");
    let reasons: Vec<Value> = parts.iter().map(|part| reason(part)).collect();
    for part in parts {
      let status = if *part == "timing" { "cut_short" } else { "incomplete" };
      stopped["completeness"][*part] = json!(status);
    }
    stopped["completeness"]["record"] = with(paired("streams", first), "first_reasons", json!(reasons));
    stopped["completeness"]["reasons"] = json!(reasons);
    stopped
  };
  assert!(reads::<MediaReport>(&stopped(&["discovery", "timing"], "discovery")));
  // The review's cases: the timing or the tags alone, beside complete discovery, and the pair that names the timing.
  assert!(!reads::<MediaReport>(&stopped(&["timing"], "timing")));
  assert!(!reads::<MediaReport>(&stopped(&["tags"], "tags")));
  assert!(!reads::<MediaReport>(&stopped(&["discovery", "timing"], "timing")));
  // Nor does a pair that names discovery stand beside complete discovery.
  assert!(!reads::<MediaReport>(&stopped(&["timing"], "discovery")));
}

#[test]
fn a_reason_names_a_limit_that_can_stop_its_part() {
  for (limit, scope) in SCOPES {
    for part in PARTS {
      let reason = json!({ "part": part, "reason": naming("limit_exhausted", limit) });
      // The two that only companion lookup charges refuse a companion, which is another kind of reason, as the review
      // of plan revision 293 asked.
      let of_lookup = ["companion_requests", "sources_opened"].contains(&limit);
      assert_eq!(
        reads::<PartReason>(&reason),
        scope.contains(&part) && !of_lookup,
        "{limit} {part}"
      );
      let refusal = json!({ "part": part, "reason": naming("companion_limited", limit) });
      let refuses = of_lookup || ["working_memory", "retained_data"].contains(&limit);
      let is_its_place = part == "companions";
      assert_eq!(reads::<PartReason>(&refusal), refuses && is_its_place, "{limit} {part}");
    }
  }
  let newer = json!({ "part": "future_part", "reason": naming("limit_exhausted", "streams") });
  assert!(reads::<PartReason>(&newer));
  // A known header state's reason stands against the headers, and a candidate's cause against detection.
  let header = |state: &str, limit: &str| json!({ "state": state, "reason": naming("limit_exhausted", limit) });
  for state in ["not_found_within_budget", "partially_parsed_for_lack_of_bytes"] {
    assert!(
      reads::<HeaderStatus>(&header(state, "header_bytes_per_stream")),
      "{state}"
    );
    for limit in ["streams", "retained_payloads", "companion_requests"] {
      assert!(!reads::<HeaderStatus>(&header(state, limit)), "{state} {limit}");
    }
  }
  assert!(reads::<HeaderStatus>(&header("future_state", "streams")));
  assert!(reads::<CandidateCheck>(&checked("not_checkable", "nesting_depth")));
  for (limit, _) in SCOPES {
    assert!(!reads::<CandidateCheck>(&checked("not_checkable", limit)), "{limit}");
  }
  assert!(reads::<CandidateCheck>(&checked("future_state", "streams")));
}

#[test]
fn a_later_descriptions_header_limit_stands_against_discovery_beside_a_parsed_stream() {
  // The review's case: a track whose first sample description was read whole and whose later one the limit cut.
  let stopped = |limit: &str| {
    let reason = json!({ "part": "discovery", "stream": 0, "reason": naming("limit_exhausted", limit) });
    let video = with(stream(0, "video"), "header_status", json!({ "state": "parsed" }));
    let mut stopped = report_of("mp4", &[&video]);
    stopped["completeness"]["discovery"] = json!("incomplete");
    stopped["completeness"]["record"] = paired(limit, "discovery");
    stopped["completeness"]["record"]["first_reasons"] = json!([reason]);
    stopped["completeness"]["reasons"] = json!([reason]);
    stopped
  };
  let read: MediaReport = serde_json::from_value(stopped("header_bytes_per_stream")).unwrap();
  assert!(!read.completeness().is_complete());
  assert!(read.streams()[0].header_status().is_parsed());
  assert_eq!(read.completeness().headers(), &HeadersStatus::Complete);
  assert_eq!(serde_json::to_value(&read).unwrap(), stopped("header_bytes_per_stream"));
  assert!(!reads::<MediaReport>(&stopped("retained_payloads")));
}

#[test]
fn a_companion_limited_names_a_limit_that_can_stop_the_companion_where_it_stands() {
  // Before its request, which a reason without a source tells.
  for limit in [
    "companion_requests",
    "sources_opened",
    "retained_data",
    "working_memory",
    "future_limit",
  ] {
    assert!(reads::<PartReason>(&limited(None, limit)), "{limit}");
  }
  // The review's case: the stream limit refusing a companion before its request.
  for limit in ["streams", "bytes_read", "work_units"] {
    assert!(!reads::<PartReason>(&limited(None, limit)), "{limit}");
  }
  // After its request, which names its source, and in the entry that the request has.
  let entry = |limit: &str| {
    let refused = companion_source("1", "limit_reached");
    with(refused, "reason", naming("companion_limited", limit))
  };
  for limit in [
    "companion_requests",
    "sources_opened",
    "bytes_read",
    "working_memory",
    "future_limit",
  ] {
    assert!(reads::<PartReason>(&limited(Some("1"), limit)), "{limit}");
    assert!(reads::<SourceEntry>(&entry(limit)), "{limit}");
  }
  for limit in ["retained_data", "streams", "work_units"] {
    assert!(!reads::<PartReason>(&limited(Some("1"), limit)), "{limit}");
    assert!(!reads::<SourceEntry>(&entry(limit)), "{limit}");
  }
}

#[test]
fn a_detection_and_its_error_refuse_a_cause_that_cannot_stop_detection() {
  let insufficient = |limit: &str| {
    let mut insufficient = with(detection("1.0"), "outcome", json!("insufficient_data"));
    insufficient["insufficient_reason"] = naming("limit_exhausted", limit);
    without(without(insufficient, "format"), "confidence")
  };
  let undetermined = |limit: &str| {
    let cause = naming("limit_exhausted", limit);
    let mut error = without(without(error_record("1.0"), "source_failure_kind"), "source_identifier");
    error["kind"] = json!("format_not_determined");
    error["reason"] = cause.clone();
    error["record"] = with(detection_stopped(&cause), "exhausted", json!([limit]));
    error["record"]["first_stopped"] = json!([{ "limit": limit, "part": "detection" }]);
    error
  };
  // The review's case: the companion requests as the cause of too few bytes, read in both records.
  for (limit, _) in SCOPES {
    assert!(!reads::<Detection>(&insufficient(limit)), "{limit}");
    assert!(!reads::<ErrorRecord>(&undetermined(limit)), "{limit}");
  }
  for limit in GENERAL_LIMITS {
    assert!(reads::<Detection>(&insufficient(limit)), "{limit}");
    assert!(reads::<ErrorRecord>(&undetermined(limit)), "{limit}");
  }
  let newer = with(insufficient("companion_requests"), "outcome", json!("future_outcome"));
  assert!(reads::<Detection>(&newer));
}
