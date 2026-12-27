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

//! What companions give the headers and their own part where two writers could have reported one file differently
//! (`api.md` sections 5.4 and 13; plan Phases 14 and 15), as the review of plan revision 281 asked:
//!
//! - a companion that was opened and of which no byte was read, since it is empty or a limit leaves none, was searched,
//!   so that `not_attempted` is left to a companion that was not opened. The header's state is that of its whole
//!   search: `not_found_within_budget`, or `partially_parsed_for_lack_of_bytes` where a companion before it gave a
//!   field (the review of plan revision 282);
//! - companions that were not read for one cause share one reason, unless each has a request, which its reason names.
//!   Those without a name have no identifier and no location either;
//! - companions that the status or a listed reference says were never requested have a reason that says why, beside
//!   those of the requests (the review of plan revision 283; `companion_omissions.rs`);
//! - a limit that refused the companion in which a search would have gone on took nothing that a companion before it
//!   gave, whichever limit it was, so that the header keeps those fields (the review of plan revision 284).

use cc_media_probe::completeness::{CompanionStatus, Completeness, HeaderState, Part, PartReason};
use cc_media_probe::model::ExternalReference;
use cc_media_probe::source::{AttemptedIdentity, SourceEntry};
use serde_json::{Value, json};

use crate::ac3::syncframe;
use crate::fixtures::{completeness, stream, with, without};
use crate::later_formats::{asked_for, object_file, opened, read, reads, report_of, requested, short_of, title_set};
use crate::stream_records::codec_header;

const NOT_FOUND: &str = "not_found_within_budget";
const PARTIAL: &str = "partially_parsed_for_lack_of_bytes";

fn exhausted(limit: &str) -> Value {
  json!({ "kind": "limit_exhausted", "limit": limit })
}

/// The report with a second object file, whose source entry is the first one's with its name.
fn with_a_second_file(mut report: Value) -> Value {
  let references = report["external_references"].as_array_mut().unwrap();
  references.push(object_file("VTS_01_2.VOB", &Value::Null));
  let mut entry = with(report["sources"][1].clone(), "identifier", json!("2"));
  entry["attempted_identity"] = asked_for("VTS_01_2.VOB");
  report["sources"].as_array_mut().unwrap().push(entry);
  report["usage"]["companion_requests"] = json!(2);
  report
}

/// The title set whose last object file was opened and gave no byte, the header in that state for that cause, against
/// the headers and, where the file has more than was read, the companions. `read_before` says whether an object file
/// before it was read to its end.
fn opened_without_a_byte(state: &str, cause: &Value, whole: bool, read_before: bool) -> Value {
  let mut report = opened(state, cause);
  if read_before {
    report = with_a_second_file(report);
    report["usage"]["sources_opened"] = json!(2);
  }
  let last = report["sources"].as_array_mut().unwrap().last_mut().unwrap();
  last["bytes_read"] = json!(0);
  let last = last["identifier"].clone();
  let of_the_file = |part: &str| json!({ "part": part, "stream": 0, "source_identifier": last, "reason": cause });
  if whole {
    report["completeness"]["companions"] = json!("complete");
    return short_of(report, &[of_the_file("headers")]);
  }
  let mut report = short_of(report, &[of_the_file("headers"), of_the_file("companions")]);
  report["completeness"]["record"]["exhausted"] = json!([cause["limit"]]);
  report["completeness"]["record"]["first_stopped"] = json!([{ "limit": cause["limit"], "part": "headers" }]);
  report
}

#[test]
fn a_companion_that_was_opened_was_searched_though_no_byte_of_it_was_read() {
  // An empty object file was read to its end, so it lacks nothing itself; a spent limit cuts one that has bytes.
  for (cause, whole) in [
    (json!({ "kind": "truncated_input" }), true),
    (exhausted("bytes_read"), false),
    (exhausted("header_bytes_per_stream"), false),
  ] {
    // Alone, after a file that held no field of the header, and after one that held a part of it, which stays read.
    for (state, expected, read_before) in [
      (NOT_FOUND, HeaderState::NotFoundWithinBudget, false),
      (NOT_FOUND, HeaderState::NotFoundWithinBudget, true),
      (PARTIAL, HeaderState::PartiallyParsedForLackOfBytes, true),
    ] {
      let case = format!("{cause} {state} {read_before}");
      let report = opened_without_a_byte(state, &cause, whole, read_before);
      let read = read(&report).unwrap_or_else(|error| panic!("{case}: {error}"));
      assert_eq!(read.streams()[0].header_status().state(), &expected, "{case}");
      let completeness = read.completeness();
      let companions_lack_nothing = matches!(completeness.companions(), CompanionStatus::Complete);
      assert_eq!(companions_lack_nothing, whole, "{case}");
      let last = read.sources().last().map(SourceEntry::identifier);
      let names_the_last = |reason: &PartReason| reason.source_identifier() == last;
      assert!(completeness.reasons().iter().all(names_the_last), "{case}");
      assert!(!completeness.is_complete(), "{case}");
      assert_eq!(serde_json::to_value(&read).unwrap(), report, "{case}");
    }
    // A header that was not attempted has no such cause.
    let not_attempted = opened_without_a_byte("not_attempted", &cause, whole, false);
    assert!(!reads(&not_attempted), "{cause}");
  }
}

/// A DVD title set of two audio streams whose headers lie in two object files that no request was made for, for
/// `cause`: one reason of the headers for each stream, and those of the companions.
fn two_object_files(status: &str, cause: &Value, of_the_companions: &[Value]) -> Value {
  let mut report = report_of("dvd_video");
  let headers = json!({ "state": "not_attempted", "reason": cause });
  report["streams"] = [0, 1]
    .iter()
    .map(|index| with(stream(*index, "audio"), "header_status", headers.clone()))
    .collect();
  report["external_references"] = ["VTS_01_1.VOB", "VTS_01_2.VOB"]
    .iter()
    .map(|name| object_file(name, cause))
    .collect();
  report["completeness"]["headers"] = json!("incomplete");
  report["completeness"]["companions"] = json!(status);
  let of_the_headers = [0, 1].map(|index| json!({ "part": "headers", "stream": index, "reason": cause }));
  report["completeness"]["reasons"] = of_the_headers.iter().chain(of_the_companions).cloned().collect();
  report["completeness"]["record"]["first_reasons"] = json!([of_the_headers[0], of_the_companions[0]]);
  if let Some(limit) = cause.get("limit") {
    report["completeness"]["record"]["exhausted"] = json!([limit]);
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
  }
  report
}

#[test]
fn companions_that_one_cause_kept_from_a_request_share_one_reason() {
  for (status, cause) in [
    ("not_enabled", json!({ "kind": "companions_not_enabled" })),
    ("cut_short", json!({ "kind": "companion_name_unavailable" })),
    (
      "cut_short",
      json!({ "kind": "companion_limited", "limit": "sources_opened" }),
    ),
    (
      "cut_short",
      json!({ "kind": "companion_limited", "limit": "companion_requests" }),
    ),
  ] {
    let shared = json!({ "part": "companions", "reason": cause });
    let report = two_object_files(status, &cause, &[shared]);
    let read = read(&report).unwrap_or_else(|error| panic!("{cause}: {error}"));
    let of_the_companions = read.completeness().reasons().iter();
    let [reason] = of_the_companions
      .filter(|reason| *reason.part() == Part::Companions)
      .collect::<Vec<_>>()[..]
    else {
      panic!("{cause}: one reason for two companions");
    };
    assert_eq!((reason.stream(), reason.source_identifier()), (None, None), "{cause}");
    let named = json!({ "kind": "companion_name_unavailable" }) != cause;
    let references = read.external_references();
    let as_listed = |reference: &ExternalReference| {
      (reference.identifier().is_some(), reference.location().is_some()) == (named, named)
    };
    assert!(references.len() == 2 && references.iter().all(as_listed), "{cause}");
    assert_eq!(serde_json::to_value(&read).unwrap(), report, "{cause}");
  }
}

/// Where no reason fits in the report, the shared one is one of those counted: that of the companions and one of each
/// stream's headers, of which the record keeps the first.
#[test]
fn a_shared_reason_is_counted_once() {
  let cause = json!({ "kind": "companion_limited", "limit": "retained_data" });
  let shared = json!({ "part": "companions", "reason": cause });
  let mut report = two_object_files("cut_short", &cause, &[shared]);
  report["completeness"]["reasons"] = json!([]);
  for (omitted, expected) in [("2", false), ("3", true)] {
    report["completeness"]["record"]["omitted_reasons"] = json!(omitted);
    assert_eq!(reads(&report), expected, "{omitted}");
  }
}

/// Two requests that failed alike are two sources, so each has a reason of its own, which names it.
#[test]
fn companions_that_were_requested_have_a_reason_each() {
  let cause = json!({ "kind": "companion_not_found" });
  let mut report = with_a_second_file(requested("not_attempted", "not_found", &cause));
  // The second request's reason was neither kept nor counted.
  assert!(!reads(&report));
  let reason = json!({ "part": "companions", "source_identifier": "2", "reason": cause });
  report["completeness"]["reasons"]
    .as_array_mut()
    .unwrap()
    .push(reason.clone());
  let read = read(&report).expect("a reason for each request");
  assert_eq!(read.completeness().reasons().len(), 3);
  assert_eq!(serde_json::to_value(&read).unwrap(), report);
  // The two files of one title set are two keys, so that the second is no answer of the first's again.
  let asked = read.sources().iter().filter_map(SourceEntry::attempted_identity);
  let identifiers: Vec<_> = asked.map(AttemptedIdentity::identifier).collect();
  assert_eq!(identifiers, ["01_1", "01_2"]);
  // Without its source it is another reason, which stands for no request.
  report["completeness"]["reasons"][2] = without(reason, "source_identifier");
  assert!(!reads(&report));
}

/// Companions that are not enabled have the reason that lookup was off, which a completeness tells alone, whatever else
/// befell them, and a reason of a newer kind can say it in another way.
#[test]
fn companions_that_are_not_enabled_have_the_reason_that_lookup_was_off() {
  let reads_alone = |kinds: &[&str], omitted: &str| {
    let reasons: Vec<Value> = kinds
      .iter()
      .map(|kind| json!({ "part": "companions", "reason": { "kind": kind } }))
      .collect();
    let mut short = with(completeness(), "companions", json!("not_enabled"));
    short["reasons"] = json!(reasons);
    short["record"]["first_reasons"] = reasons.first().into_iter().cloned().collect();
    short["record"]["omitted_reasons"] = json!(omitted);
    if omitted != "0" {
      short["record"]["exhausted"] = json!(["retained_data"]);
    }
    serde_json::from_value::<Completeness>(short).is_ok()
  };
  assert!(reads_alone(&["companions_not_enabled"], "0"));
  assert!(reads_alone(&["damaged_structure", "companions_not_enabled"], "0"));
  assert!(!reads_alone(&["damaged_structure"], "0"));
  assert!(reads_alone(&["damaged_structure"], "1"));
  assert!(reads_alone(&["future_kind"], "0"));
}

/// An expected companion that the report lists and that no entry requested was refused, or had no name, so it has a
/// reason beside that of a request, as a header's has.
#[test]
fn an_expected_companion_that_was_not_requested_has_a_reason_of_its_own() {
  let nameless = json!({ "kind": "companion_name_unavailable" });
  let refused = json!({ "kind": "companion_limited", "limit": "retained_data" });
  for cause in [nameless, refused] {
    let mut report = requested("not_attempted", "declined", &json!({ "kind": "companion_declined" }));
    let references = report["external_references"].as_array_mut().unwrap();
    references.push(object_file("VTS_01_2.VOB", &cause));
    assert!(!reads(&report), "{cause}");
    let own = json!({ "part": "companions", "reason": cause });
    report["completeness"]["reasons"].as_array_mut().unwrap().push(own);
    if let Some(limit) = cause.get("limit") {
      report["completeness"]["record"]["exhausted"] = json!([limit]);
      report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
    }
    let read = read(&report).unwrap_or_else(|error| panic!("{cause}: {error}"));
    assert_eq!(serde_json::to_value(&read).unwrap(), report, "{cause}");
  }
}

/// A header's own reason tells whether a request gave it. One that names no source is that of a companion refused
/// before its request, so the reason of a request that the same limit ended is not the companions' for it.
#[test]
fn a_header_refused_before_a_request_does_not_share_the_reason_of_a_request() {
  let refused = json!({ "kind": "companion_limited", "limit": "companion_requests" });
  let report = |of_the_request: bool, unrequested: bool| {
    let mut report = requested("not_attempted", "limit_reached", &refused);
    let mut references = vec![object_file("VTS_01_1.VOB", &refused)];
    let own = &mut report["completeness"]["reasons"];
    if !of_the_request {
      own[0] = without(own[0].clone(), "source_identifier");
      references.push(object_file("VTS_01_2.VOB", &refused));
    }
    let first = own.clone();
    if unrequested {
      own
        .as_array_mut()
        .unwrap()
        .push(json!({ "part": "companions", "reason": refused }));
    }
    let record = &mut report["completeness"]["record"];
    record["first_reasons"] = first;
    record["exhausted"] = json!(["companion_requests"]);
    record["first_stopped"] = json!([{ "limit": "companion_requests", "part": "companions" }]);
    report["external_references"] = json!(references);
    report
  };
  assert!(reads(&report(true, false)));
  assert!(!reads(&report(false, false)));
  assert!(reads(&report(false, true)));
}

/// The limit that refused a companion stopped the companions, so a header's reason for it is not the one of a limit
/// that stopped the headers first.
#[test]
fn the_limit_that_refused_a_companion_did_not_stop_the_headers() {
  let mut report = title_set(
    "not_attempted",
    "cut_short",
    &json!({ "kind": "companion_limited", "limit": "retained_data" }),
    None,
  );
  report["completeness"]["record"]["exhausted"] = json!(["retained_data"]);
  for (part, expected) in [("companions", true), ("headers", false)] {
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": "retained_data", "part": part }]);
    assert_eq!(reads(&report), expected, "{part}");
  }
}

/// The review of plan revision 284: a header of which one object file gave a part, and whose next one a limit refused
/// before its request. The limit refused the file and no field, so the fields stand, where one that refused the fields
/// themselves, as the header's second reason, leaves none.
#[test]
fn a_limit_that_refused_a_later_companion_leaves_the_fields_of_an_earlier_one() {
  // The syncframe's fields up to the second dialogue normalization, which its 1+1 mode needs.
  let fields = with(syncframe(), "audio_coding_mode", json!(0));
  for limit in [
    "retained_data",
    "working_memory",
    "companion_requests",
    "sources_opened",
  ] {
    let refused = json!({ "kind": "companion_limited", "limit": limit });
    let mut report = title_set(PARTIAL, "cut_short", &refused, None);
    let files = opened(PARTIAL, &refused);
    for member in ["sources", "usage"] {
      report[member] = files[member].clone();
    }
    report["external_references"] = json!([
      object_file("VTS_01_1.VOB", &refused),
      object_file("VTS_01_2.VOB", &refused)
    ]);
    report["completeness"]["record"]["exhausted"] = json!([limit]);
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
    let short = json!({ "state": PARTIAL, "reason": refused });
    let without_fields = report.clone();
    report["streams"] = json!([codec_header("ac3", &short, &fields)]);
    let read = read(&report).unwrap_or_else(|error| panic!("{limit}: {error}"));
    assert!(read.streams()[0].codec_details().is_some(), "{limit}");
    assert_eq!(serde_json::to_value(&read).unwrap(), report, "{limit}");
    // The report could not keep what the first file gave, which is a second reason of the header, and leaves nothing.
    let lost = |mut report: Value| {
      let reason = json!({ "part": "headers", "stream": 0, "reason": exhausted("retained_data") });
      report["completeness"]["reasons"]
        .as_array_mut()
        .unwrap()
        .insert(1, reason);
      let record = &mut report["completeness"]["record"];
      if limit != "retained_data" {
        let mut stops = [("retained_data", "headers"), (limit, "companions")];
        if limit == "working_memory" {
          stops.reverse();
        }
        record["exhausted"] = json!(stops.map(|(limit, _)| limit));
        record["first_stopped"] = json!(stops.map(|(limit, part)| json!({ "limit": limit, "part": part })));
      }
      report
    };
    assert!(!reads(&lost(report)), "{limit}");
    assert!(reads(&lost(without_fields)), "{limit}");
  }
}
