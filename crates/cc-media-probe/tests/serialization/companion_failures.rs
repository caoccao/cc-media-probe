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

//! A source that fails ends the probe (R19; `api.md` section 5.5; `json-output.md` sections 7.2 and 7.14), as the
//! review of plan revision 293 asked, which read two failed companions in one report, and a request behind a companion
//! that had failed at its opening:
//!
//! - **One source fails at the most,** in a report and in what an error observed, and no error of another kind stands
//!   beside one.
//! - **Nothing is requested or refused after it.** A companion that failed ahead of another request was therefore
//!   opened, and the usage counts it.
//! - **One that failed at its opening was not read,** so the companions fell short for it.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{Completeness, LimitRecord};
use cc_media_probe::error::ErrorRecord;
use serde_json::{Value, json};

use crate::companion_lookup::{
  LOOKUP, completeness_of, ended_beside, nameless, reads, reads_or_says, refused, stopped,
};
use crate::fixtures::{
  companion_source, failed_primary, failure_of, observing, primary_source, with, with_sources, without,
};
use crate::later_formats::report_of;

/// The reason of the companions for that request, of that kind.
fn of(source: &str, kind: &str) -> Value {
  json!({ "part": "companions", "source_identifier": source, "reason": { "kind": kind } })
}

/// A title set beside those entries, whose companions have those reasons, with a usage that counts so many as opened.
fn title_set(entries: &[Value], reasons: &[Value], opened: usize) -> Value {
  let status = if reasons.is_empty() { "complete" } else { "cut_short" };
  let report = with(report_of("dvd_video"), "completeness", completeness_of(status, reasons));
  let mut report = with_sources(report, json!(entries));
  report["usage"]["sources_opened"] = json!(opened);
  report
}

/// The review's first case, and the probed file beside a companion.
#[test]
fn one_source_of_a_probe_fails_at_the_most() {
  let failed = |source: &str| match source {
    "0" => failed_primary(),
    _ => companion_source(source, "failed"),
  };
  let sound = |source: &str| match source {
    "0" => primary_source(),
    _ => companion_source(source, "opened"),
  };
  let message = "two sources of one probe failed";
  for (failures, expected) in [
    (&[][..], true),
    (&["0"], true),
    (&["1"], true),
    (&["2"], true),
    (&["1", "2"], false),
    (&["0", "1"], false),
    (&["0", "2"], false),
  ] {
    let entries: Vec<Value> = ["0", "1", "2"]
      .iter()
      .map(|source| {
        if failures.contains(source) {
          failed(source)
        } else {
          sound(source)
        }
      })
      .collect();
    let report = title_set(&entries, &[], 2);
    assert_eq!(reads_or_says::<MediaReport>(&report, message), expected, "{failures:?}");
    let Some(named) = failures.first() else { continue };
    let place: usize = named.parse().unwrap();
    let error = failure_of(named, entries[place].get("attempted_identity"), &json!(entries));
    let error = with(error, "format", json!("dvd_video"));
    assert_eq!(reads_or_says::<ErrorRecord>(&error, message), expected, "{failures:?}");
  }
  // What a newer version says of a second one, only that version knows.
  let newer = [primary_source(), failed("1"), companion_source("2", "future_outcome")];
  assert!(reads::<MediaReport>(&title_set(&newer, &[], 2)));
}

/// The error of a source that failed is of that kind and names that source.
#[test]
fn an_error_beside_a_failed_source_is_of_that_failure() {
  let message = "a source failure names a source whose entry did not fail";
  let own = nameless();
  let [opened, failed] = ["opened", "failed"].map(|outcome| companion_source("1", outcome));
  for (entry, expected) in [(&opened, true), (&failed, false)] {
    let sources = json!([primary_source(), entry]);
    let error = observing(stopped(&own, &own), &sources);
    assert_eq!(reads_or_says::<ErrorRecord>(&error, message), expected, "{entry}");
    let newer = with(error, "kind", json!("future_kind"));
    assert!(reads::<ErrorRecord>(&newer), "{entry}");
  }
  // One that names a source of a newer outcome beside another that failed.
  let newer = companion_source("2", "future_outcome");
  let identity = newer.get("attempted_identity").cloned();
  for (first, expected) in [(opened, true), (failed, false)] {
    let sources = json!([primary_source(), first, newer]);
    let error = with(
      failure_of("2", identity.as_ref(), &sources),
      "format",
      json!("dvd_video"),
    );
    assert_eq!(reads_or_says::<ErrorRecord>(&error, message), expected, "{first}");
  }
}

/// The review's second case: a companion that failed at its opening, which the usage does not count, ahead of another
/// request. One that was opened can fail while the probe goes on to others.
#[test]
fn nothing_is_requested_after_a_failed_opening() {
  let message = "a usage counts other companion requests or sources opened than the source table beside it lists";
  let failure = of("1", "source_failed");
  let missing = with(
    companion_source("2", "not_found"),
    "reason",
    json!({ "kind": "companion_not_found" }),
  );
  for (second, own, most) in [
    (companion_source("2", "opened"), None, 1),
    (missing, Some(of("2", "companion_not_found")), 0),
  ] {
    let entries = [primary_source(), companion_source("1", "failed"), second];
    let reasons: Vec<Value> = own.into_iter().chain([failure.clone()]).collect();
    for (opened, expected) in [(most, false), (most + 1, true)] {
      let report = title_set(&entries, &reasons, opened);
      assert_eq!(reads_or_says::<MediaReport>(&report, message), expected, "{entries:?}");
    }
  }
}

/// The reason of the failure stands behind every answer and every refusal, whatever part has it.
#[test]
fn lookup_is_over_at_the_reason_of_a_failure() {
  let missing = of("2", "companion_not_found");
  for failure in [of("1", "source_failed"), of("0", "source_failed")] {
    for late in [
      missing.clone(),
      refused("working_memory"),
      refused("companion_requests"),
    ] {
      let reads = |reasons: &[Value]| {
        let completeness = completeness_of("cut_short", reasons);
        reads_or_says::<Completeness>(&completeness, LOOKUP)
      };
      assert!(reads(&[late.clone(), failure.clone()]), "{late} {failure}");
      assert!(!reads(&[failure.clone(), late.clone()]), "{failure} {late}");
      // One that stood before can be repeated.
      assert!(reads(&[late.clone(), failure.clone(), late.clone()]), "{late}");
      // The failure stops the tags alone.
      let of_the_tags = with(failure.clone(), "part", json!("tags"));
      let mut short = completeness_of("cut_short", std::slice::from_ref(&late));
      short["tags"] = json!("incomplete");
      short["record"]["first_reasons"] = json!([of_the_tags, late]);
      for (reasons, expected) in [([&late, &of_the_tags], true), ([&of_the_tags, &late], false)] {
        short["reasons"] = json!(reasons);
        assert_eq!(reads_or_says::<Completeness>(&short, LOOKUP), expected, "{reasons:?}");
      }
    }
    // What else a probe records as it ends can follow, and so can what a newer version says.
    let kept = json!({ "part": "companions", "reason": { "kind": "limit_exhausted", "limit": "retained_data" } });
    for last in [kept, nameless(), refused("future_limit"), of("2", "future_kind")] {
      let completeness = completeness_of("cut_short", &[failure.clone(), last.clone()]);
      assert!(reads_or_says::<Completeness>(&completeness, LOOKUP), "{last}");
    }
  }
}

/// A companion that failed at its opening gives the companions its reason, kept, first or counted, and one that failed
/// after it was read need not.
#[test]
fn a_companion_that_was_never_read_leaves_the_companions_short() {
  let entries = [primary_source(), companion_source("1", "failed")];
  let failure = of("1", "source_failed");
  for (opened, expected) in [(0, false), (1, true)] {
    assert_eq!(
      reads::<MediaReport>(&title_set(&entries, &[], opened)),
      expected,
      "{opened}"
    );
    // Another reason alone, with none counted, and with one.
    let mut report = title_set(&entries, &[nameless()], opened);
    report["external_references"] = json!([{ "kind": "expected_companion" }]);
    assert_eq!(reads::<MediaReport>(&report), expected, "{opened}");
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = json!(["retained_data"]);
    record["omitted_reasons"] = json!("1");
    assert!(reads::<MediaReport>(&report), "{opened}");
    assert!(
      reads::<MediaReport>(&title_set(&entries, std::slice::from_ref(&failure), opened)),
      "{opened}"
    );
    // An error keeps the companions' first reason alone.
    let mut error = ended_beside(&failure, &failure, &json!(entries));
    error["usage"]["sources_opened"] = json!(opened);
    assert_eq!(reads_or_says::<ErrorRecord>(&error, LOOKUP), expected, "{opened}");
    error["record"]["first_reasons"] = json!([failure]);
    assert!(reads::<ErrorRecord>(&error), "{opened}");
  }
}

/// The review of plan revision 294: an answer whose reason was only counted came before the failure as well, so not
/// where the companions' first reason stands behind the failure, whatever part has that one.
#[test]
fn an_answer_that_was_counted_came_before_the_failure() {
  let missing = with(
    companion_source("2", "not_found"),
    "reason",
    json!({ "kind": "companion_not_found" }),
  );
  let failure = with(of("1", "source_failed"), "part", json!("tags"));
  for (second, reasons, omitted, expected) in [
    (&missing, [&nameless(), &failure], "1", true),
    (&missing, [&failure, &nameless()], "1", false),
    (&companion_source("2", "opened"), [&failure, &nameless()], "0", true),
  ] {
    let entries = [primary_source(), companion_source("1", "failed"), second.clone()];
    let opened = if *second == missing { 1 } else { 2 };
    let mut report = title_set(&entries, &[nameless()], opened);
    report["external_references"] = json!([{ "kind": "expected_companion" }]);
    report["completeness"]["tags"] = json!("incomplete");
    report["completeness"]["reasons"] = json!(reasons);
    let record = &mut report["completeness"]["record"];
    record["first_reasons"] = json!([failure, nameless()]);
    record["omitted_reasons"] = json!(omitted);
    if omitted != "0" {
      record["exhausted"] = json!(["retained_data"]);
    }
    assert_eq!(reads_or_says::<MediaReport>(&report, LOOKUP), expected, "{reasons:?}");
  }
}

/// That review's case: the reasons name two sources that failed, of which one entry says so and the other has an
/// outcome of a newer version. This version knows both reasons, so they contradict each other whatever became of the
/// entries.
#[test]
fn the_reasons_name_one_source_that_failed() {
  let failure = |part: &str, source: &str| with(of(source, "source_failed"), "part", json!(part));
  let short = |first: &Value, second: &Value| {
    let mut short = completeness_of("cut_short", std::slice::from_ref(second));
    short["tags"] = json!("incomplete");
    short["reasons"] = json!([first, second]);
    short["record"]["first_reasons"] = json!([first, second]);
    short
  };
  for (outcomes, named, expected) in [
    (["failed", "future_outcome"], ["1", "1"], true),
    (["failed", "future_outcome"], ["1", "2"], false),
    (["failed", "future_outcome"], ["2", "2"], false),
    (["future_outcome", "future_outcome"], ["2", "2"], true),
    (["future_outcome", "future_outcome"], ["1", "2"], false),
  ] {
    let entries = [("1", outcomes[0]), ("2", outcomes[1])].map(|(source, outcome)| companion_source(source, outcome));
    let completeness = short(&failure("tags", named[0]), &failure("companions", named[1]));
    let is_one = named[0] == named[1];
    assert_eq!(reads::<Completeness>(&completeness), is_one, "{named:?}");
    assert_eq!(reads::<LimitRecord>(&completeness["record"]), is_one, "{named:?}");
    let sources = json!([primary_source(), entries[0], entries[1]]);
    let report = with(report_of("dvd_video"), "completeness", completeness.clone());
    let report = with_sources(report, sources.clone());
    assert_eq!(reads::<MediaReport>(&report), expected, "{outcomes:?} {named:?}");
    // An error names it as its reasons do, in what it observed and in its partial report.
    for concerned in ["1", "2"] {
      let place = usize::from(concerned == "2");
      let error = failure_of(concerned, entries[place].get("attempted_identity"), &sources);
      let mut error = with(error, "format", json!("dvd_video"));
      error["record"] = completeness["record"].clone();
      let expected = expected && named[0] == concerned;
      assert_eq!(
        reads::<ErrorRecord>(&error),
        expected,
        "{outcomes:?} {named:?} {concerned}"
      );
      let partial = without(error, "observations");
      let mut partial = with(partial, "partial_report", report.clone());
      partial["usage"] = report["usage"].clone();
      assert_eq!(
        reads::<ErrorRecord>(&partial),
        expected,
        "{outcomes:?} {named:?} {concerned}"
      );
    }
  }
  // An error of another known kind has no such reason.
  let own = nameless();
  let sources = json!([primary_source(), companion_source("1", "future_outcome")]);
  for (first, expected) in [(own.clone(), true), (failure("companions", "1"), false)] {
    let mut error = observing(stopped(&own, &own), &sources);
    let tags = failure("tags", "1");
    if !expected {
      error["record"]["first_reasons"] = json!([tags, own]);
    }
    assert_eq!(reads::<ErrorRecord>(&error), expected, "{first}");
  }
}

/// The review of plan revision 295: a reason that says that a source failed and does not name it says so all the same,
/// so none stands beside an error of another known kind, neither against a part nor as the error's own.
#[test]
fn a_failure_that_names_no_source_is_one_too() {
  let own = nameless();
  let sources = json!([primary_source(), companion_source("1", "future_outcome")]);
  let of_discovery = |cause: Value| json!({ "part": "discovery", "reason": cause });
  let failure = json!({ "kind": "source_failed" });
  for (first, expected) in [(json!({ "kind": "truncated_input" }), true), (failure.clone(), false)] {
    let mut error = observing(stopped(&own, &own), &sources);
    error["record"]["first_reasons"] = json!([of_discovery(first.clone()), own]);
    assert_eq!(reads::<ErrorRecord>(&error), expected, "{first}");
    let newer = with(error, "kind", json!("future_kind"));
    assert!(reads::<ErrorRecord>(&newer), "{first}");
    let error = with(observing(stopped(&own, &own), &sources), "reason", first.clone());
    assert_eq!(reads::<ErrorRecord>(&error), expected, "{first}");
  }
  // It is that of the source that the error names.
  let mut failed = failure_of("0", None, &json!([failed_primary()]));
  failed["format"] = json!("dvd_video");
  failed["record"]["first_reasons"] = json!([of_discovery(failure)]);
  assert!(reads::<ErrorRecord>(&failed));
}

/// That review's case: the error names source 1 as the one that failed, whose entry has an outcome of a newer version,
/// and the usage counts none as opened. So it failed at its opening, and nothing was requested after it.
#[test]
fn the_source_of_an_error_failed_whatever_its_entry_says() {
  let missing = with(
    companion_source("2", "not_found"),
    "reason",
    json!({ "kind": "companion_not_found" }),
  );
  for (entries, reasons, opened, expected) in [
    (
      vec![companion_source("1", "future_outcome"), missing.clone()],
      vec![of("2", "companion_not_found")],
      0,
      false,
    ),
    (
      vec![companion_source("1", "future_outcome"), missing],
      vec![of("2", "companion_not_found")],
      1,
      true,
    ),
    // The last one that was requested can have failed so, for which the companions have a reason.
    (
      vec![companion_source("1", "future_outcome")],
      vec![of("1", "source_failed")],
      0,
      true,
    ),
    (vec![companion_source("1", "future_outcome")], vec![], 0, false),
    (vec![companion_source("1", "future_outcome")], vec![], 1, true),
    // It gave no other answer.
    (
      vec![companion_source("1", "future_outcome")],
      vec![of("1", "companion_not_found")],
      0,
      false,
    ),
  ] {
    let identity = entries[0].get("attempted_identity").cloned();
    let sources: Vec<Value> = [primary_source()].into_iter().chain(entries).collect();
    let report = title_set(&sources, &reasons, opened);
    assert!(reads::<MediaReport>(&report), "{sources:?}");
    let error = failure_of("1", identity.as_ref(), &json!(sources));
    let mut error = with(error, "format", json!("dvd_video"));
    error["usage"]["sources_opened"] = json!(opened);
    error["record"] = report["completeness"]["record"].clone();
    assert_eq!(
      reads_or_says::<ErrorRecord>(&error, LOOKUP),
      expected,
      "{reasons:?} {opened}"
    );
    let mut partial = with(without(error, "observations"), "partial_report", report.clone());
    partial["usage"] = report["usage"].clone();
    assert_eq!(
      reads_or_says::<ErrorRecord>(&partial, LOOKUP),
      expected,
      "{reasons:?} {opened}"
    );
  }
}
