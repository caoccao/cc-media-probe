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

//! What the other parts of a report say of companion lookup (`api.md` sections 5.3 and 6.12; `json-output.md` sections
//! 7.2 and 7.11), as the review of plan revision 293 asked:
//!
//! - **The order recorded is that of every part.** A header that was read out of a companion says that the companion
//!   had been requested, and the companions' first reason stands where the list has it.
//! - **A limit is paired with the part that it stopped first,** by that order too.
//! - **A reference that was not kept** is that of a part that lost one, and what stopped discovery for another cause
//!   says nothing of it.
//! - **A limit of lookup** has the reason of the companion that it refused, and stops nothing in another way.
//! - **A limit of a newer version** can have stopped a companion while a header was searched for in it.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{Completeness, PartReason};
use serde_json::{Value, json};

use crate::companion_lookup::{LOOKUP, completeness_of, reads, reads_or_says, refused};
use crate::fixtures::{companion_source, primary_source, stream, with, with_sources};
use crate::later_formats::{report_of, title_set};

/// The cause of what ends inside a source.
fn cut() -> Value {
  json!({ "kind": "truncated_input" })
}

/// A title set beside those entries of one stream whose header ends inside `source`, with those reasons kept in that
/// order, the first of each part its first.
fn cut_header(source: &str, entries: &[Value], reasons: &[Value]) -> Value {
  let mut report = report_of("dvd_video");
  let status = json!({ "state": "not_found_within_budget", "reason": cut() });
  report["streams"] = json!([with(stream(0, "audio"), "header_status", status)]);
  report["completeness"] = completeness_of("cut_short", reasons);
  report["completeness"]["headers"] = json!("incomplete");
  let header = of_a_header(source);
  let companions = reasons.iter().find(|reason| reason["part"] == "companions");
  report["completeness"]["record"]["first_reasons"] = [&header].into_iter().chain(companions).cloned().collect();
  let sources: Vec<Value> = [primary_source()].iter().chain(entries).cloned().collect();
  with_sources(report, json!(sources))
}

/// The reason of the header that ends inside `source`.
fn of_a_header(source: &str) -> Value {
  json!({ "part": "headers", "stream": 0, "source_identifier": source, "reason": cut() })
}

/// The review's first case: request 1 was not found, and the header was read out of source 2, so its reason came later,
/// though the companions' first reason is that of request 1.
#[test]
fn the_first_reason_of_the_companions_stands_where_the_list_has_it() {
  let reason = json!({ "kind": "companion_not_found" });
  let entries = [
    with(companion_source("1", "not_found"), "reason", reason.clone()),
    companion_source("2", "opened"),
  ];
  let missing = json!({ "part": "companions", "source_identifier": "1", "reason": reason });
  let header = of_a_header("2");
  for (reasons, expected) in [
    ([missing.clone(), header.clone()], true),
    ([header.clone(), missing.clone()], false),
  ] {
    let report = cut_header("2", &entries, &reasons);
    assert_eq!(reads_or_says::<MediaReport>(&report, LOOKUP), expected, "{reasons:?}");
    assert_eq!(
      reads_or_says::<Completeness>(&report["completeness"], LOOKUP),
      expected,
      "{reasons:?}"
    );
  }
  // Where the list lacks it, it came before the others, and nothing says when.
  let mut unkept = cut_header("2", &entries, &[missing, header.clone()]);
  unkept["completeness"]["reasons"] = json!([header]);
  unkept["completeness"]["record"]["exhausted"] = json!(["retained_data"]);
  unkept["completeness"]["record"]["omitted_reasons"] = json!("1");
  assert!(reads_or_says::<MediaReport>(&unkept, LOOKUP));
  // Another first reason behind the header leaves that of request 1 no place, though it was counted.
  let nameless = json!({ "part": "companions", "reason": { "kind": "companion_name_unavailable" } });
  for (reasons, expected) in [([nameless.clone(), header.clone()], true), ([header, nameless], false)] {
    let mut counted = cut_header("2", &entries, &reasons);
    counted["external_references"] = json!([{ "kind": "expected_companion" }]);
    counted["completeness"]["record"]["exhausted"] = json!(["retained_data"]);
    counted["completeness"]["record"]["omitted_reasons"] = json!("1");
    assert_eq!(reads_or_says::<MediaReport>(&counted, LOOKUP), expected, "{reasons:?}");
  }
}

/// The review's second case: a header was read out of source 1, and then the working memory refused a companion, which
/// so was not that of source 1, whose reference is the only one.
#[test]
fn a_header_says_that_its_companion_was_requested_before_a_refusal() {
  let entries = [companion_source("1", "opened")];
  let asked = &entries[0]["attempted_identity"];
  let reference = json!({
    "kind": "expected_companion", "identifier": asked["identifier"], "location": asked["requested_name"],
  });
  let another = json!({ "kind": "expected_companion", "identifier": "movie_9", "location": "movie_9.idx" });
  let message = "a companion that was never requested has no external reference";
  for limit in ["working_memory", "retained_data"] {
    let (header, refusal) = (of_a_header("1"), refused(limit));
    for (reasons, references, expected) in [
      ([&refusal, &header], json!([reference]), true),
      ([&header, &refusal], json!([reference]), false),
      ([&header, &refusal], json!([reference, another]), true),
    ] {
      let reasons = reasons.map(Value::clone);
      let report = with(cut_header("1", &entries, &reasons), "external_references", references);
      let read = serde_json::from_value::<MediaReport>(report.clone());
      assert_eq!(read.is_ok(), expected, "{message} {limit} {reasons:?} {read:?}");
    }
  }
}

/// The review's third case: a reference was lost, and the companions alone have a reason of the storage, so it is that
/// of a companion that was never requested, whose cause nothing gives. What ended discovery does not say that it lost
/// one.
#[test]
fn a_shortfall_of_discovery_for_another_cause_explains_no_reference() {
  let lost = |part: &str| json!({ "part": part, "reason": { "kind": "limit_exhausted", "limit": "retained_data" } });
  let ended = json!({ "part": "discovery", "reason": cut() });
  let report = |discovery: Option<&Value>, stopped: &str, omitted: usize| {
    let mut report = report_of("dvd_video");
    let companions = lost("companions");
    let reasons: Vec<&Value> = discovery.into_iter().chain([&companions]).collect();
    report["completeness"] = completeness_of("cut_short", std::slice::from_ref(&companions));
    if discovery.is_some() {
      report["completeness"]["discovery"] = json!("incomplete");
    }
    report["completeness"]["reasons"] = json!(reasons);
    let record = &mut report["completeness"]["record"];
    record["first_reasons"] = json!(reasons);
    record["first_stopped"] = json!([{ "limit": "retained_data", "part": stopped }]);
    record["omitted_references"] = json!("1");
    record["omitted_reasons"] = json!(omitted.to_string());
    report
  };
  for (discovery, stopped, omitted, expected) in [
    (None, "companions", 0, false),
    (None, "companions", 1, true),
    (Some(ended.clone()), "companions", 0, false),
    (Some(ended), "companions", 1, true),
    // Discovery's own reason of the storage says that it lost one.
    (Some(lost("discovery")), "discovery", 0, true),
  ] {
    let report = report(discovery.as_ref(), stopped, omitted);
    assert_eq!(reads::<MediaReport>(&report), expected, "{discovery:?} {omitted}");
  }
}

/// The review's fourth case: one request opened its source, and the limit of the requests is exhausted, so it refused a
/// companion, whose own reason is neither given nor counted. A `limit_exhausted` of that limit is no such reason, and
/// no reason of a part of this version.
#[test]
fn a_limit_of_lookup_has_the_reason_of_the_companion_that_it_refused() {
  let exhausted = |limit: &str| json!({ "kind": "limit_exhausted", "limit": limit });
  for limit in ["companion_requests", "sources_opened"] {
    for (part, expected) in [("companions", false), ("discovery", false), ("future_part", true)] {
      let reason = json!({ "part": part, "reason": exhausted(limit) });
      assert_eq!(reads::<PartReason>(&reason), expected, "{part} {limit}");
    }
    // A reference was not kept, and the refusal of its companion was counted or not.
    let lost = json!({ "part": "companions", "reason": exhausted("retained_data") });
    for (reasons, omitted, expected) in [
      (vec![lost.clone()], 0, false),
      (vec![lost.clone()], 1, true),
      (vec![refused(limit), lost.clone()], 0, true),
    ] {
      let mut report = report_of("dvd_video");
      report["completeness"] = completeness_of("cut_short", &reasons);
      let record = &mut report["completeness"]["record"];
      record["exhausted"] = json!(["retained_data", limit]);
      let pair = |limit: &str| json!({ "limit": limit, "part": "companions" });
      record["first_stopped"] = json!([pair("retained_data"), pair(limit)]);
      record["omitted_references"] = json!("1");
      record["omitted_reasons"] = json!(omitted.to_string());
      let report = with_sources(report, json!([primary_source(), companion_source("1", "opened")]));
      assert_eq!(reads::<MediaReport>(&report), expected, "{limit} {omitted} {reasons:?}");
    }
  }
}

/// A limit that two parts name stopped the first of them first, as the search over the courses of lookup found. Where a
/// reason of the paired part can have been counted ahead, the pair stands.
#[test]
fn a_limit_is_paired_with_the_part_that_its_first_reason_names() {
  let of = |part: &str| json!({ "part": part, "reason": { "kind": "limit_exhausted", "limit": "working_memory" } });
  let cut_short = json!({ "part": "discovery", "reason": cut() });
  let completeness = |reasons: &[Value], firsts: &[Value], paired: &str, omitted: usize| {
    let mut short = completeness_of("cut_short", reasons);
    short["discovery"] = json!("incomplete");
    let record = &mut short["record"];
    record["first_reasons"] = json!(firsts);
    record["first_stopped"] = json!([{ "limit": "working_memory", "part": paired }]);
    record["omitted_reasons"] = json!(omitted.to_string());
    short
  };
  let (discovery, companions) = (of("discovery"), of("companions"));
  for (reasons, firsts, paired, omitted, expected) in [
    (
      [&discovery, &companions],
      [&discovery, &companions],
      "discovery",
      0,
      true,
    ),
    (
      [&discovery, &companions],
      [&discovery, &companions],
      "companions",
      0,
      false,
    ),
    (
      [&companions, &discovery],
      [&discovery, &companions],
      "discovery",
      0,
      false,
    ),
    (
      [&companions, &discovery],
      [&discovery, &companions],
      "companions",
      0,
      true,
    ),
    // Discovery had nothing ahead of the companions' reason, whatever was counted.
    (
      [&companions, &discovery],
      [&discovery, &companions],
      "discovery",
      1,
      false,
    ),
    // It had one, so that one that names the limit can have been counted between.
    (
      [&cut_short, &companions],
      [&cut_short, &companions],
      "discovery",
      1,
      true,
    ),
    (
      [&cut_short, &companions],
      [&cut_short, &companions],
      "discovery",
      0,
      false,
    ),
  ] {
    let [reasons, firsts] = [reasons, firsts].map(|list| list.map(Value::clone));
    let short = completeness(&reasons, &firsts, paired, omitted);
    assert_eq!(
      reads::<Completeness>(&short),
      expected,
      "{reasons:?} {paired} {omitted}"
    );
  }
}

/// The review's sixth case: a limit of a newer version stopped a companion that had given two bytes, which the header
/// that ends inside it names as the companions do.
#[test]
fn a_header_can_have_been_searched_for_where_a_newer_limit_stopped() {
  let own = json!({ "kind": "companion_limited", "limit": "future_limit" });
  let entry = with(companion_source("1", "limit_reached"), "reason", own.clone());
  let entry = with(entry, "bytes_read", json!(2));
  let of_the_request = json!({ "part": "companions", "source_identifier": "1", "reason": own });
  let of_the_companions = json!({ "part": "companions", "source_identifier": "1", "reason": cut() });
  for state in ["not_found_within_budget", "partially_parsed_for_lack_of_bytes"] {
    for (opened, expected) in [(1, true), (0, false)] {
      let reasons = [of_the_request.clone(), of_a_header("1"), of_the_companions.clone()];
      let mut report = cut_header("1", std::slice::from_ref(&entry), &reasons);
      report["streams"][0]["header_status"]["state"] = json!(state);
      report["completeness"]["record"]["exhausted"] = json!(["future_limit"]);
      report["completeness"]["record"]["first_stopped"] = json!([{ "limit": "future_limit", "part": "companions" }]);
      report["usage"]["bytes_read"] = json!(2);
      report["usage"]["sources_opened"] = json!(opened);
      assert_eq!(reads::<MediaReport>(&report), expected, "{state} {opened}");
    }
  }
}

/// The review of plan revision 294: the retained data had stopped the timing before it refused a companion, so whatever
/// the timing's reason stands behind came before the refusal, which was only counted. The one companion listed was read
/// before that, so it is not the one refused.
#[test]
fn a_limit_that_stopped_another_part_refused_a_companion_after_it() {
  let of = |part: &str, reason: Value| json!({ "part": part, "reason": reason });
  let limited = json!({ "kind": "limit_exhausted", "limit": "retained_data" });
  let read = with(of("tags", cut()), "source_identifier", json!("1"));
  let entry = companion_source("1", "opened");
  let asked = &entry["attempted_identity"];
  let reference = json!({
    "kind": "expected_companion", "identifier": asked["identifier"], "location": asked["requested_name"],
  });
  let another = json!({ "kind": "expected_companion", "identifier": "movie_9", "location": "movie_9.idx" });
  let [timing, limited_timing] = [cut(), limited.clone()].map(|reason| of("timing", reason));
  let [discovery, limited_discovery] = [cut(), limited].map(|reason| of("discovery", reason));
  for (kept, lists_another, omitted, expected) in [
    (vec![&read, &limited_timing], false, 1, false),
    (vec![&read, &limited_timing], true, 1, true),
    // The request can have come after the refusal, which followed the timing's reason.
    (vec![&limited_timing, &read], false, 1, true),
    // The timing had fallen short before, and it has one reason alone that names the limit and no source.
    (vec![&timing, &read, &limited_timing], false, 1, false),
    (vec![&timing, &read, &limited_timing], false, 2, false),
    (vec![&timing, &read, &limited_timing], true, 1, true),
    // Discovery can have another, which names a stream, so that one can have been counted ahead.
    (vec![&discovery, &read, &limited_discovery], false, 1, false),
    (vec![&discovery, &read, &limited_discovery], false, 2, true),
    (vec![&discovery, &read, &limited_discovery], true, 1, true),
  ] {
    let mut report = with(report_of("dvd_video"), "streams", json!([stream(0, "audio")]));
    report["completeness"] = completeness_of("cut_short", &[refused("retained_data")]);
    let completeness = &mut report["completeness"];
    completeness["tags"] = json!("incomplete");
    completeness["reasons"] = json!(kept);
    let own = kept.iter().find(|reason| reason["part"] != "tags").unwrap();
    let is_the_timings = own["part"] == "timing";
    let (part, status) = if is_the_timings {
      ("timing", "cut_short")
    } else {
      ("discovery", "incomplete")
    };
    completeness[part] = json!(status);
    let record = &mut completeness["record"];
    let mut firsts = [json!(own), read.clone(), refused("retained_data")];
    if is_the_timings {
      firsts.swap(0, 1);
    }
    record["first_reasons"] = json!(firsts);
    record["first_stopped"] = json!([{ "limit": "retained_data", "part": part }]);
    record["omitted_reasons"] = json!(omitted.to_string());
    let mut references = vec![reference.clone()];
    references.extend(lists_another.then(|| another.clone()));
    report["external_references"] = json!(references);
    let report = with_sources(report, json!([primary_source(), entry]));
    assert_eq!(
      reads::<MediaReport>(&report),
      expected,
      "{kept:?} {lists_another} {omitted}"
    );
  }
}

/// What a search over 1,240,139 reports of longer courses found refused that a probe can write, once each: a reason
/// that was counted ahead of the kept one of discovery that names the limit, for which two rules each asked one more
/// reason.
#[test]
fn a_reason_that_was_counted_ahead_is_counted_once() {
  let of = |part: &str, kind: &str, limit: Option<&str>| {
    let mut reason = json!({ "part": part, "reason": { "kind": kind } });
    if let Some(limit) = limit {
      reason["reason"]["limit"] = json!(limit);
    }
    reason
  };
  let named = |reason: Value, source: &str| with(reason, "source_identifier", json!(source));
  let reference = |entry: &Value| {
    let asked = &entry["attempted_identity"];
    json!({ "kind": "expected_companion", "identifier": asked["identifier"], "location": asked["requested_name"] })
  };
  let answered =
    |source: &str, outcome: &str, own: &Value| with(companion_source(source, outcome), "reason", own["reason"].clone());
  let memory = Some("working_memory");
  let (declined, token) = (
    of("companions", "companion_declined", None),
    of("companions", "companion_limited", memory),
  );
  let entries = [
    answered("1", "declined", &declined),
    answered("2", "limit_reached", &token),
  ];
  let mut report = with(report_of("dvd_video"), "streams", json!([stream(0, "audio")]));
  report["completeness"] = completeness_of("cut_short", &[refused("working_memory")]);
  let completeness = &mut report["completeness"];
  completeness["discovery"] = json!("incomplete");
  completeness["reasons"] = json!([
    of("discovery", "truncated_input", None),
    named(token, "2"),
    of("discovery", "limit_exhausted", memory),
  ]);
  let record = &mut completeness["record"];
  record["first_reasons"] = json!([of("discovery", "truncated_input", None), refused("working_memory")]);
  record["exhausted"] = json!(["working_memory", "retained_data"]);
  record["first_stopped"] = json!([{ "limit": "working_memory", "part": "discovery" }]);
  report["external_references"] = json!([
    { "kind": "expected_companion" }, reference(&entries[0]), reference(&entries[1]),
  ]);
  let mut report = with_sources(report, json!([primary_source(), entries[0], entries[1]]));
  // The refusal, discovery's reason ahead of it, the answer of request 1 and the companion without a name.
  for (omitted, expected) in [("3", false), ("4", true)] {
    report["completeness"]["record"]["omitted_reasons"] = json!(omitted);
    assert_eq!(reads::<MediaReport>(&report), expected, "{omitted}");
  }
  let data = Some("retained_data");
  let failed = companion_source("1", "failed");
  let mut report = with(report_of("dvd_video"), "streams", json!([stream(0, "audio")]));
  report["completeness"] = completeness_of("cut_short", &[refused("retained_data")]);
  let completeness = &mut report["completeness"];
  completeness["discovery"] = json!("incomplete");
  completeness["reasons"] = json!([
    of("discovery", "limit_exhausted", Some("bytes_read")),
    named(of("companions", "source_failed", None), "1"),
    of("discovery", "limit_exhausted", data),
  ]);
  let record = &mut completeness["record"];
  record["first_reasons"] = json!([
    of("discovery", "limit_exhausted", Some("bytes_read")),
    refused("retained_data")
  ]);
  record["exhausted"] = json!(["bytes_read", "retained_data"]);
  record["first_stopped"] = json!([
    { "limit": "bytes_read", "part": "discovery" }, { "limit": "retained_data", "part": "discovery" },
  ]);
  report["external_references"] = json!([reference(&failed)]);
  let mut report = with_sources(report, json!([primary_source(), failed]));
  report["usage"]["sources_opened"] = json!(0);
  // The refusal and discovery's reason ahead of it.
  for (omitted, expected) in [("1", false), ("2", true)] {
    report["completeness"]["record"]["omitted_reasons"] = json!(omitted);
    assert_eq!(reads::<MediaReport>(&report), expected, "{omitted}");
  }
}

/// That review's case: a limit of a newer version kept a reference out, and no reason says why its companion was not
/// requested. The kind of the reason is one that this version knows, so it is not that of the companion.
#[test]
fn a_newer_limit_of_the_storage_is_no_cause_of_a_companion() {
  let of = |kind: &str| {
    let limited = json!({ "part": "companions", "reason": { "kind": kind, "limit": "future_limit" } });
    if kind == "future_kind" {
      json!({ "part": "companions", "reason": { "kind": kind } })
    } else {
      limited
    }
  };
  for (kinds, omitted, expected) in [
    (&["limit_exhausted"][..], 0, false),
    (&["limit_exhausted"], 1, true),
    (&["limit_exhausted", "companion_limited"], 0, true),
    // One of a newer kind can be of any cause.
    (&["limit_exhausted", "future_kind"], 0, true),
  ] {
    let reasons: Vec<Value> = kinds.iter().map(|kind| of(kind)).collect();
    let mut report = report_of("dvd_video");
    report["completeness"] = completeness_of("cut_short", &reasons);
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = json!(["retained_data", "future_limit"]);
    record["first_stopped"] = json!([{ "limit": "future_limit", "part": "companions" }]);
    if expected && omitted == 0 {
      record["exhausted"] = json!(["future_limit"]);
    }
    record["omitted_references"] = json!("1");
    record["omitted_reasons"] = json!(omitted.to_string());
    assert_eq!(reads::<MediaReport>(&report), expected, "{kinds:?} {omitted}");
  }
}

/// That review's case: a header partly read whose state names a limit of a newer version, which only that version
/// places, beside no companion that gave a byte. One of this version needs such a companion.
#[test]
fn a_header_of_a_newer_limit_is_placed_by_its_version() {
  for (limit, expected) in [("future_limit", true), ("working_memory", false)] {
    let cause = json!({ "kind": "companion_limited", "limit": limit });
    for state in ["not_found_within_budget", "partially_parsed_for_lack_of_bytes"] {
      let mut report = title_set(state, "cut_short", &cause, None);
      report["completeness"]["record"]["exhausted"] = json!([limit]);
      report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
      assert_eq!(reads::<MediaReport>(&report), expected, "{state} {limit}");
    }
  }
}
