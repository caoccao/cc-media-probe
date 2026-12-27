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

//! What a record says of companion lookup (`api.md` section 13; `json-output.md` section 7.2), as the review of plan
//! revision 286 asked, which read a companion's lookup that was off beside a companion without a name, and beside one
//! that the working memory refused, and two refusals of one companion by two limits that never have room again:
//!
//! - **One option turns lookup on or off** for the whole probe, so no record says both, whichever of its reasons,
//!   header states, requests and counters say it. The review of plan revision 287 read three that did: an error that
//!   contradicted its partial report, a report whose record exhausted a limit of lookup beside a header state which
//!   said that lookup was off, and a header partly parsed out of a companion then.
//! - **A header whose companion was never requested** gives the companions its reason and a reference, though its state
//!   holds none (that review).
//! - **A refusal for good ends lookup** (`companion_refusals.rs`).

use cc_media_probe::completeness::{Completeness, HeaderStatus, LimitRecord};
use cc_media_probe::error::ErrorRecord;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::fixtures::{
  companion_source, completeness, error_record, failed_primary, failure_of, observing, primary_source, record, stream,
  with, with_partial, with_sources, without,
};
use crate::later_formats::{self, object_file, object_file_entry, report_of, title_set};

/// The limits of these tests in the order of the record.
const LIMITS: [&str; 6] = [
  "bytes_read",
  "working_memory",
  "retained_data",
  "companion_requests",
  "sources_opened",
  "future_limit",
];
/// The statuses beside which the companions have a reason.
const FALLING_SHORT: [&str; 3] = ["not_enabled", "cut_short", "future_status"];

pub(crate) fn reads<Type: DeserializeOwned>(value: &Value) -> bool {
  serde_json::from_value::<Type>(value.clone()).is_ok()
}

/// The start of the message of a record that says of lookup what no probe can have found.
pub(crate) const LOOKUP: &str = "a record says that companion lookup was both off and on, or that it went on after";

/// Whether the value reads, where a refusal says `message`, so that no other contradiction stands for the one meant.
pub(crate) fn reads_or_says<Type: DeserializeOwned>(value: &Value, message: &str) -> bool {
  let Err(error) = serde_json::from_value::<Type>(value.clone()) else {
    return true;
  };
  assert!(error.to_string().starts_with(message), "{error}: {value}");
  false
}

fn off() -> Value {
  json!({ "part": "companions", "reason": { "kind": "companions_not_enabled" } })
}

pub(crate) fn nameless() -> Value {
  json!({ "part": "companions", "reason": { "kind": "companion_name_unavailable" } })
}

/// A companion that the limit refused before its request.
pub(crate) fn refused(limit: &str) -> Value {
  json!({ "part": "companions", "reason": { "kind": "companion_limited", "limit": limit } })
}

/// A companion whose request, the first one, gave none for a cause of that kind.
pub(crate) fn requested(kind: &str) -> Value {
  let mut reason = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": kind } });
  if kind == "companion_limited" {
    reason["reason"]["limit"] = json!("bytes_read");
  }
  reason
}

/// The reasons that a companion has while lookup is on.
fn while_on() -> Vec<Value> {
  let requests = ["companion_not_found", "companion_declined", "companion_limited"].map(requested);
  let refusals = [
    "working_memory",
    "retained_data",
    "companion_requests",
    "sources_opened",
    "future_limit",
  ]
  .map(refused);
  [nameless()].into_iter().chain(requests).chain(refusals).collect()
}

/// The record whose first reasons are those, with each limit that one of `reasons` names, which stopped the companions.
fn record_of(first_reasons: &[Value], reasons: &[Value]) -> Value {
  let named = |limit: &&&str| reasons.iter().any(|reason| reason["reason"]["limit"] == **limit);
  let limits: Vec<&&str> = LIMITS.iter().filter(named).collect();
  let mut record = with(record(), "first_reasons", json!(first_reasons));
  record["exhausted"] = json!(limits);
  record["first_stopped"] = limits
    .iter()
    .map(|limit| json!({ "limit": limit, "part": "companions" }))
    .collect();
  record
}

/// The completeness whose companions have that status and those reasons, recorded in that order.
pub(crate) fn completeness_of(status: &str, reasons: &[Value]) -> Value {
  let mut short = with(completeness(), "companions", json!(status));
  short["reasons"] = json!(reasons);
  short["record"] = record_of(reasons.get(..1).unwrap_or_default(), reasons);
  short
}

/// What a probe observed of those sources that a limit stopped before its inventory for `own`, the companions' first
/// reason being `first`, or that ended with the one of them that failed (R19).
pub(crate) fn ended_beside(own: &Value, first: &Value, sources: &Value) -> Value {
  let failed = sources
    .as_array()
    .and_then(|sources| sources.iter().find(|entry| entry["outcome"] == "failed"));
  let Some(failed) = failed else {
    return observing(stopped(own, first), sources);
  };
  let concerned = failed["identifier"].as_str().unwrap();
  let failure = failure_of(concerned, failed.get("attempted_identity"), sources);
  with(failure, "format", json!("dvd_video"))
}

/// Whether the reasons read beside each status that they can have.
pub(crate) fn read_beside(status: &str, reasons: &[Value]) -> bool {
  reads::<Completeness>(&completeness_of(status, reasons))
}

/// The review's cases among them, a companion without a name and one that the working memory refused.
#[test]
fn a_completeness_says_that_lookup_was_off_or_that_it_was_on() {
  for status in FALLING_SHORT {
    assert_eq!(read_beside(status, &[off()]), status != "cut_short", "{status}");
    for on in while_on() {
      assert_eq!(
        read_beside(status, std::slice::from_ref(&on)),
        status != "not_enabled",
        "{status} {on}"
      );
      for reasons in [[off(), on.clone()], [on.clone(), off()]] {
        assert!(!read_beside(status, &reasons), "{status} {on}");
      }
    }
    // What stopped a companion's reference, and a reason of a newer kind, say nothing of it.
    for kind in ["limit_exhausted", "future_kind"] {
      let other = json!({ "part": "companions", "reason": { "kind": kind, "limit": "retained_data" } });
      assert_eq!(
        read_beside(status, &[off(), other]),
        status != "cut_short",
        "{status} {kind}"
      );
    }
  }
}

/// A header's reason says it too, where it is given and where only the header's state still tells it, beside a status
/// of a newer version and companions whose own reasons were counted among the omitted ones.
#[test]
fn a_header_state_says_that_lookup_was_off_or_that_it_was_on() {
  let newer = json!({ "part": "companions", "reason": { "kind": "future_kind" } });
  for on in while_on().iter().filter(|on| on.get("source_identifier").is_none()) {
    for (causes, expected) in [
      ([&off(), &off()], true),
      ([on, on], true),
      ([&off(), on], false),
      ([on, &off()], false),
    ] {
      let report = title_set_of(causes, &newer);
      assert_eq!(later_formats::reads(&report), expected, "{on}");
    }
    // The companions' own first reason beside the state of a header.
    assert!(later_formats::reads(&title_set_of([on, on], on)), "{on}");
    assert!(!later_formats::reads(&title_set_of([on, on], &off())), "{on}");
  }
}

/// A title set of two streams whose headers lie in object files that were never requested for those `causes`, the
/// companions of a newer status, of whose reasons the `first` alone is given.
pub(crate) fn title_set_of(causes: [&Value; 2], first: &Value) -> Value {
  let mut report = report_of("dvd_video");
  let headers = causes.map(|cause| json!({ "state": "not_attempted", "reason": cause["reason"] }));
  report["streams"] = (0..)
    .zip(headers)
    .map(|(index, status)| with(stream(index, "audio"), "header_status", status))
    .collect();
  report["external_references"] = json!([
    object_file("VTS_01_1.VOB", &Value::Null),
    object_file("", &nameless()["reason"])
  ]);
  let of_the_headers = json!({ "part": "headers", "stream": 0, "reason": causes[0]["reason"] });
  let named = [causes[0], causes[1], first].map(Value::clone);
  let mut record = record_of(&[of_the_headers, first.clone()], &named);
  record["omitted_reasons"] = json!("9");
  let exhausted = record["exhausted"].as_array_mut().unwrap();
  if !exhausted.contains(&json!("retained_data")) {
    let after = exhausted.iter().filter(|limit| *limit == "working_memory").count();
    exhausted.insert(after, json!("retained_data"));
  }
  report["completeness"]["headers"] = json!("incomplete");
  report["completeness"]["companions"] = json!("future_status");
  report["completeness"]["record"] = record;
  report
}

/// A request and what only lookup charges say that it was on, which a status of a newer version leaves open.
#[test]
fn lookup_that_was_off_requested_and_charged_nothing() {
  let opened = json!([primary_source(), companion_source("1", "opened")]);
  for (cause, expected) in [(off(), false), (nameless(), true)] {
    let report = title_set_of([&cause, &cause], &cause);
    assert!(later_formats::reads(&report), "{cause}");
    let requesting = with_sources(report, opened.clone());
    assert_eq!(later_formats::reads(&requesting), expected, "{cause}");
    for counter in ["companion_requests", "sources_opened"] {
      let charging = record_of(std::slice::from_ref(&cause), &[cause.clone(), refused(counter)]);
      assert_eq!(reads::<LimitRecord>(&charging), expected, "{counter} {cause}");
      // The review's case: the state of a header alone says that lookup was off, whose reason was not kept.
      let newer = json!({ "part": "companions", "reason": { "kind": "future_kind" } });
      let mut told_by_a_header = title_set_of([&cause, &cause], &newer);
      let cut = json!({ "kind": "truncated_input" });
      told_by_a_header["streams"][0]["header_status"] = json!({ "state": "not_found_within_budget", "reason": cut });
      let record = &mut told_by_a_header["completeness"]["record"];
      record["first_reasons"][0]["reason"] = cut;
      assert!(later_formats::reads(&told_by_a_header), "{cause}");
      let record = &mut told_by_a_header["completeness"]["record"];
      record["exhausted"].as_array_mut().unwrap().push(json!(counter));
      let stop = json!({ "limit": counter, "part": "companions" });
      record["first_stopped"].as_array_mut().unwrap().push(stop);
      assert_eq!(later_formats::reads(&told_by_a_header), expected, "{counter} {cause}");
    }
  }
}

/// An error of a title set whose probe stopped before its inventory for that reason, beside that first reason.
pub(crate) fn stopped(reason: &Value, first: &Value) -> Value {
  let failure = without(without(error_record("1.0"), "source_failure_kind"), "source_identifier");
  let mut error = with(failure, "kind", json!("no_stream_inventory"));
  error["format"] = json!("dvd_video");
  error["reason"] = reason["reason"].clone();
  error["record"] = record_of(std::slice::from_ref(first), &[reason.clone(), first.clone()]);
  error
}

/// An error record without a partial report holds its reason, its first reasons, its observations and its counters.
#[test]
fn an_error_record_says_that_lookup_was_off_or_that_it_was_on() {
  let refusal = refused("working_memory");
  assert!(reads::<ErrorRecord>(&stopped(&off(), &off())));
  assert!(reads::<ErrorRecord>(&stopped(&refusal, &nameless())));
  assert!(!reads::<ErrorRecord>(&stopped(&off(), &nameless())));
  assert!(!reads::<ErrorRecord>(&stopped(&refusal, &off())));
  let requested = |first: &Value| {
    let sources = json!([primary_source(), companion_source("1", "opened")]);
    observing(stopped(first, first), &sources)
  };
  assert!(reads::<ErrorRecord>(&requested(&nameless())));
  assert!(!reads::<ErrorRecord>(&requested(&off())));
  // A kind of a newer version can hold its table elsewhere, so its usage alone says that lookup was on.
  for counter in ["companion_requests", "sources_opened"] {
    let counting = |first: &Value| {
      let mut error = with(stopped(first, first), "kind", json!("future_kind"));
      error["usage"][counter] = json!(1);
      error
    };
    assert!(reads::<ErrorRecord>(&counting(&nameless())), "{counter}");
    assert!(!reads::<ErrorRecord>(&counting(&off())), "{counter}");
  }
}

/// The review's cases: an error whose reason, or whose counted request, contradicts what its partial report says of
/// lookup by a reason that is not the first, by its status or by the state of a header.
#[test]
fn an_error_record_agrees_with_its_partial_report_whether_lookup_was_on() {
  let newer = json!({ "part": "companions", "reason": { "kind": "future_kind" } });
  let lists_one = |report: Value| {
    with(
      report,
      "external_references",
      json!([object_file("VTS_01_1.VOB", &Value::Null)]),
    )
  };
  let kept = |status: &str, reasons: &[Value]| {
    let report = with(report_of("dvd_video"), "completeness", completeness_of(status, reasons));
    lists_one(report)
  };
  let mut nameless_one = kept("cut_short", &[newer.clone(), nameless()]);
  nameless_one["external_references"] = json!([object_file("", &nameless()["reason"])]);
  let not_had = "an error's reason is that of a companion which its probe did not have";
  for (partial, expected, message) in [
    // By a kept reason that is not the first, by the status alone, and by the states of two headers.
    (kept("not_enabled", &[newer.clone(), off()]), Some("off"), LOOKUP),
    (kept("not_enabled", std::slice::from_ref(&newer)), Some("off"), not_had),
    (title_set_of([&off(), &off()], &newer), Some("off"), LOOKUP),
    (nameless_one, Some("on"), LOOKUP),
    (title_set_of([&nameless(), &nameless()], &newer), Some("on"), LOOKUP),
    // Companions that lacked nothing have no such reason at all.
    (report_of("dvd_video"), None, not_had),
  ] {
    let partial = with_sources(partial, json!([failed_primary()]));
    let error = |reason: Option<&Value>| {
      let mut error = with_partial(error_record("1.0"), partial.clone());
      error["record"] = partial["completeness"]["record"].clone();
      if let Some(reason) = reason {
        error["reason"] = reason["reason"].clone();
      }
      error
    };
    let companions = &partial["completeness"];
    assert!(reads::<ErrorRecord>(&error(None)), "{companions}");
    assert_eq!(
      reads::<ErrorRecord>(&error(Some(&off()))),
      expected == Some("off"),
      "{companions}"
    );
    assert_eq!(
      reads::<ErrorRecord>(&error(Some(&nameless()))),
      expected == Some("on"),
      "{companions}"
    );
    let mut counting = error(None);
    counting["usage"]["companion_requests"] = json!(1);
    assert!(!reads::<ErrorRecord>(&counting), "{companions}");
    // What contradicts them is the reason and nothing beside it.
    let contradicting = if expected == Some("off") { nameless() } else { off() };
    assert!(
      !reads_or_says::<ErrorRecord>(&error(Some(&contradicting)), message),
      "{companions}"
    );
  }
}

/// An error's reason that is a companion's is that of one: the companions have a reason, and a request that gave none
/// has its entry.
#[test]
fn the_reason_of_an_error_is_one_that_a_companion_had() {
  let elsewhere = json!({ "part": "discovery", "reason": { "kind": "truncated_input" } });
  for reason in [off(), nameless(), refused("working_memory")] {
    assert!(reads::<ErrorRecord>(&stopped(&reason, &reason)), "{reason}");
    assert!(!reads::<ErrorRecord>(&stopped(&reason, &elsewhere)), "{reason}");
  }
  for (kind, outcome) in [
    ("companion_not_found", "not_found"),
    ("companion_declined", "declined"),
    ("companion_limited", "limit_reached"),
  ] {
    let own = requested(kind);
    let entry = with(companion_source("1", outcome), "reason", own["reason"].clone());
    let requested = |entry: Value| observing(stopped(&own, &own), &json!([primary_source(), entry]));
    assert!(reads::<ErrorRecord>(&requested(entry)), "{kind}");
    // An entry whose outcome only a newer version knows gave it, so its companion was not opened.
    for (opened, expected) in [(0, true), (1, false)] {
      let mut newer = requested(companion_source("1", "future_outcome"));
      newer["usage"]["sources_opened"] = json!(opened);
      assert_eq!(reads::<ErrorRecord>(&newer), expected, "{kind} {opened}");
    }
    // Beside the reason of another companion, which leaves no entry that gave the error's.
    let mut another = observing(stopped(&own, &nameless()), &json!([primary_source()]));
    assert!(!reads::<ErrorRecord>(&another), "{kind}");
    another = without(another, "observations");
    assert!(!reads::<ErrorRecord>(&another), "{kind}");
    // Where a kind of a newer version holds its table, only that version knows.
    assert!(
      reads::<ErrorRecord>(&with(another, "kind", json!("future_kind"))),
      "{kind}"
    );
  }
}

/// The review's case: a header that was not attempted, whose state holds no reason, beside the reason of the headers
/// that no name could be built for its companion. The companions have that reason too, and the companion its reference.
#[test]
fn a_reason_of_the_headers_alone_says_that_a_companion_was_never_requested() {
  let cause = nameless()["reason"].clone();
  let of_the_header = json!({ "part": "headers", "stream": 0, "reason": cause });
  let other = json!({ "part": "companions", "reason": { "kind": "damaged_structure" } });
  for state in ["not_attempted", "future_state"] {
    let report = |of_the_companions: &[Value], omitted: &str, references: Value| {
      let mut report = title_set(state, "cut_short", &cause, None);
      report["streams"][0]["header_status"] = json!({ "state": state });
      report["external_references"] = references;
      let reasons: Vec<&Value> = [&of_the_header].into_iter().chain(of_the_companions).collect();
      report["completeness"]["reasons"] = json!(reasons);
      let record = &mut report["completeness"]["record"];
      record["first_reasons"] = json!([of_the_header, of_the_companions[0]]);
      record["omitted_reasons"] = json!(omitted);
      if omitted != "0" {
        record["exhausted"] = json!(["retained_data"]);
      }
      report
    };
    let listed = json!([object_file("", &cause)]);
    let own = nameless();
    assert!(
      later_formats::reads(&report(std::slice::from_ref(&own), "0", listed.clone())),
      "{state}"
    );
    assert!(!later_formats::reads(&report(&[own], "0", json!([]))), "{state}");
    for (kept, omitted, expected) in [
      (vec![other.clone()], "0", false),
      (vec![other.clone()], "1", true),
      (vec![other.clone(), nameless()], "0", true),
    ] {
      let report = report(&kept, omitted, listed.clone());
      assert_eq!(later_formats::reads(&report), expected, "{state} {omitted}");
      // The completeness tells it alone, and the companion has a reference all the same.
      assert_eq!(
        reads::<Completeness>(&report["completeness"]),
        expected,
        "{state} {omitted}"
      );
      let unlisted = with(report, "external_references", json!([]));
      assert!(!later_formats::reads(&unlisted), "{state} {omitted}");
    }
  }
  // One of a request gives the companions the reason of the same source.
  let of_a_request = |part: &str| with(requested("companion_not_found"), "part", json!(part));
  let of_the_header = with(of_a_request("headers"), "stream", json!(0));
  for (own, expected) in [(of_a_request("companions"), true), (other, false)] {
    let mut short = completeness_of("cut_short", std::slice::from_ref(&own));
    short["headers"] = json!("incomplete");
    short["reasons"] = json!([of_the_header, own]);
    short["record"]["first_reasons"] = json!([of_the_header, own]);
    assert_eq!(reads::<Completeness>(&short), expected, "{own}");
  }
}

/// The review's case, a header partly parsed out of a companion while lookup was off, and its counterpart: a header is
/// attempted once a companion of its search was opened, and not before (`api.md` section 5.4).
#[test]
fn a_header_is_attempted_once_a_companion_was_opened() {
  let attempted = ["not_found_within_budget", "partially_parsed_for_lack_of_bytes"];
  for cause in [off()].iter().chain(&while_on()) {
    let status = |state: &str| json!({ "state": state, "reason": cause["reason"] });
    assert!(reads::<HeaderStatus>(&status("not_attempted")), "{cause}");
    for state in attempted {
      assert_eq!(
        reads::<HeaderStatus>(&status(state)),
        *cause != off(),
        "{state} {cause}"
      );
    }
  }
  let token = json!({ "kind": "companion_limited", "limit": "working_memory" });
  for state in attempted {
    let cause = nameless()["reason"].clone();
    let report = title_set(state, "cut_short", &cause, None);
    assert!(!later_formats::reads(&report), "{state}");
    for (outcome, expected) in [
      ("opened", true),
      ("failed", true),
      ("future_outcome", true),
      ("limit_reached", false),
    ] {
      let mut entry = object_file_entry("1", "VTS_01_1.VOB", outcome);
      let mut report = report.clone();
      if outcome == "limit_reached" {
        // The working memory could not hold the identity of the source that was found, so it was closed again.
        entry["reason"] = token.clone();
        let own = json!({ "part": "companions", "source_identifier": "1", "reason": token });
        report["completeness"]["reasons"].as_array_mut().unwrap().push(own);
        report["completeness"]["record"]["exhausted"] = json!(["working_memory"]);
        report["completeness"]["record"]["first_stopped"] =
          json!([{ "limit": "working_memory", "part": "companions" }]);
      }
      let mut report = with_sources(report, json!([primary_source(), entry]));
      report["usage"]["bytes_read"] = json!(1);
      assert_eq!(later_formats::reads(&report), expected, "{state} {outcome}");
      // One that failed at its opening was searched as little, which the usage tells where the entry does not, as the
      // review of revision 289 asked.
      if ["failed", "future_outcome"].contains(&outcome) {
        let mut unopened = report.clone();
        unopened["usage"]["sources_opened"] = json!(0);
        assert!(!later_formats::reads(&unopened), "{state} {outcome}");
      }
      // Beside a header that was not attempted, any of them reads.
      let mut not_attempted = report;
      not_attempted["streams"][0]["header_status"]["state"] = json!("not_attempted");
      assert!(later_formats::reads(&not_attempted), "{outcome}");
    }
  }
}
