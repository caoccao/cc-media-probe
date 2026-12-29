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

//! The order in which limits refuse companions before a request (`api.md` section 13; `json-output.md` section 7.2).
//! The limits of the requests and of the sources opened are checked first, and their counts never fall:
//!
//! - **Once one of them refused a companion, lookup is over,** so one of the two at most refuses, and no other refusal
//!   and no request comes after, as the maintainer chose at the review of plan revision 286. That of revision 287 read
//!   a report whose first reason was such a refusal beside a companion that was not found, whose reason was counted
//!   among the omitted ones.
//! - **A refusal by another limit says that both had room,** so a request stands between it and one of these, and one
//!   that opened its source where the limit is that of the sources opened, as the maintainer chose at the review of
//!   plan revision 287, which found two tests of this suite with both refusals and no request. The usage tells whether
//!   one did, as the review of revision 288 asked, which read a count of none.
//! - **The last request opened its source where the limit of the sources opened ended lookup,** since each request was
//!   made while fewer were open than it allows, as the review of revision 289 asked.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{Completeness, LimitRecord};
use cc_media_probe::error::ErrorRecord;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::companion_lookup::{
  LOOKUP, completeness_of, ended_beside, nameless, reads_or_says, refused, requested, stopped, title_set_of,
};
use crate::fixtures::{companion_source, observing, primary_source, with, with_sources};
use crate::later_formats::{object_file, report_of};

/// The limits whose counts never fall.
const LASTING: [&str; 2] = ["companion_requests", "sources_opened"];
/// The limits that can have room again.
const PASSING: [&str; 2] = ["working_memory", "retained_data"];

/// Whether the value reads, where nothing but the order of the refusals keeps it from being read.
fn in_order<Type: DeserializeOwned>(value: &Value) -> bool {
  reads_or_says::<Type>(value, LOOKUP)
}

/// Whether a completeness reads whose companions were cut short for those reasons, recorded in that order.
fn recorded(reasons: &[Value]) -> bool {
  in_order::<Completeness>(&completeness_of("cut_short", reasons))
}

/// The case of the review of revision 286 among them, the two limits whose counts never fall, in either order.
#[test]
fn a_refusal_for_good_is_the_last_that_lookup_gives() {
  let cut = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "truncated_input" } });
  for (last, other) in [
    ("companion_requests", "sources_opened"),
    ("sources_opened", "companion_requests"),
  ] {
    let last = refused(last);
    // What a limit of the storage refuses, and what a request gives, can come before and never after.
    for reason in ["companion_not_found", "companion_declined", "companion_limited"]
      .map(requested)
      .into_iter()
      .chain(["working_memory", "retained_data"].map(refused))
    {
      assert!(recorded(&[reason.clone(), last.clone()]), "{reason} {last}");
      assert!(!recorded(&[last.clone(), reason.clone()]), "{last} {reason}");
      // One that is repeated contradicts nothing.
      let repeated = [reason.clone(), last.clone(), reason.clone(), last.clone()];
      assert!(recorded(&repeated), "{reason} {last}");
      // It is the first reason, which was not kept, that the other one follows.
      let both = completeness_of("cut_short", &[last.clone(), reason.clone()]);
      let unkept = keeping(both, std::slice::from_ref(&reason), 1);
      assert!(!in_order::<Completeness>(&unkept), "{last} {reason}");
    }
    // The other of the two can do neither, since the first of them ended lookup.
    assert!(!recorded(&[last.clone(), refused(other)]), "{last}");
    // A name is built before any limit is checked, a companion that was opened before is read on, and a limit of a
    // newer version can be checked ahead of the others.
    for reason in [nameless(), cut.clone(), refused("future_limit")] {
      for reasons in [[last.clone(), reason.clone()], [reason.clone(), last.clone()]] {
        assert!(recorded(&reasons), "{last} {reason}");
      }
    }
  }
}

/// What a companion's entry says of its request, with the reason that it gives the companions.
fn entry(identifier: &str, outcome: &str) -> (Value, Option<Value>) {
  let reason = match outcome {
    "not_found" => json!({ "kind": "companion_not_found" }),
    "declined" | "declined_after_open" => json!({ "kind": "companion_declined" }),
    // The working memory could not hold the token of a source that was found, and the read limit was a resolver's.
    "token" => json!({ "kind": "companion_limited", "limit": "working_memory" }),
    "limit_reached" => json!({ "kind": "companion_limited", "limit": "bytes_read" }),
    "newer_limit" => json!({ "kind": "companion_limited", "limit": "future_limit" }),
    _ => return (companion_source(identifier, outcome), None),
  };
  let limited = ["token", "newer_limit"].contains(&outcome);
  let written = if limited { "limit_reached" } else { outcome };
  let own = json!({ "part": "companions", "source_identifier": identifier, "reason": reason });
  (with(companion_source(identifier, written), "reason", reason), Some(own))
}

/// A title set whose companions have those reasons, recorded in that order, beside those entries.
fn cut_short(reasons: &[Value], entries: &[Value]) -> Value {
  let mut report = report_of("dvd_video");
  report["completeness"] = completeness_of("cut_short", reasons);
  report["external_references"] = json!([object_file("VTS_01_1.VOB", &Value::Null)]);
  let sources = [primary_source()].iter().chain(entries).cloned().collect();
  with_sources(report, sources)
}

/// The completeness with those reasons alone kept, and that many counted, which the retained data did not hold.
fn keeping(mut completeness: Value, kept: &[Value], omitted: usize) -> Value {
  completeness["reasons"] = json!(kept);
  let record = &mut completeness["record"];
  record["omitted_reasons"] = json!(omitted.to_string());
  let limits = record["exhausted"].as_array_mut().unwrap();
  if omitted > 0 && !limits.contains(&json!("retained_data")) {
    let earlier = ["bytes_read", "working_memory"];
    let is_earlier = |limit: &&Value| earlier.iter().any(|name| *limit == name);
    let before = limits.iter().filter(is_earlier).count();
    limits.insert(before, json!("retained_data"));
  }
  completeness
}

/// The review's case among them: a refusal for good as the first reason of the companions, beside an entry that was
/// not found, whose reason was counted. An error that observed such an entry says the same.
#[test]
fn a_refusal_for_good_that_came_first_came_alone() {
  for limit in LASTING {
    let first = refused(limit);
    for (outcome, expected) in [
      ("opened", true),
      ("failed", true),
      ("future_outcome", true),
      ("newer_limit", true),
      ("not_found", false),
      ("declined", false),
      ("declined_after_open", false),
      ("token", false),
      ("limit_reached", false),
    ] {
      let (entry, own) = entry("1", outcome);
      let reasons: Vec<Value> = [first.clone()].into_iter().chain(own).collect();
      let mut report = cut_short(&reasons, std::slice::from_ref(&entry));
      assert_eq!(in_order::<MediaReport>(&report), expected, "{limit} {outcome}");
      let omitted = reasons.len().saturating_sub(1);
      report["completeness"] = keeping(report["completeness"].take(), std::slice::from_ref(&first), omitted);
      assert_eq!(in_order::<MediaReport>(&report), expected, "{limit} {outcome}");
      let mut error = ended_beside(&first, &first, &json!([primary_source(), entry]));
      error["record"] = completeness_of("cut_short", &reasons)["record"].clone();
      assert_eq!(in_order::<ErrorRecord>(&error), expected, "{limit} {outcome}");
    }
    // The state of a header tells of another refusal, and of one by the same limit, in a request too.
    let requested = with(
      companion_source("1", "limit_reached"),
      "reason",
      first["reason"].clone(),
    );
    for (cause, expected) in [
      (refused(limit), true),
      (nameless(), true),
      (refused("future_limit"), true),
      (refused("working_memory"), false),
      (refused("retained_data"), false),
    ] {
      let report = title_set_of([&cause, &cause], &first);
      assert_eq!(in_order::<MediaReport>(&report), expected, "{limit} {cause}");
      let answered = with_sources(report, json!([primary_source(), requested]));
      assert!(!in_order::<MediaReport>(&answered), "{limit} {cause}");
    }
  }
}

/// A completeness tells it alone by the reasons of the headers, and so does a record by its first ones.
#[test]
fn a_reason_of_the_headers_follows_no_refusal_for_good_that_came_first() {
  let of_the_headers = |reason: Value| with(with(reason, "part", json!("headers")), "stream", json!(0));
  for limit in LASTING {
    let first = refused(limit);
    for (other, expected) in [
      (refused(limit), true),
      (nameless(), true),
      (refused("future_limit"), true),
      (refused("working_memory"), false),
      (refused("retained_data"), false),
      (requested("companion_not_found"), false),
      (requested("companion_limited"), false),
    ] {
      let header = of_the_headers(other.clone());
      let mut short = completeness_of("cut_short", &[first.clone(), other]);
      short["headers"] = json!("incomplete");
      short["record"]["first_reasons"] = json!([header, first]);
      let short = keeping(short, std::slice::from_ref(&header), 9);
      assert_eq!(in_order::<Completeness>(&short), expected, "{limit} {header}");
      assert_eq!(in_order::<LimitRecord>(&short["record"]), expected, "{limit} {header}");
    }
  }
  // Two headers name both limits, whose companions' reasons were counted behind another.
  let newer = json!({ "part": "companions", "reason": { "kind": "future_kind" } });
  for (second, expected) in [("companion_requests", true), ("sources_opened", false)] {
    let causes = [refused("companion_requests"), refused(second)];
    let headers = [0, 1].map(|stream| with(of_the_headers(causes[stream].clone()), "stream", json!(stream)));
    let mut short = completeness_of("cut_short", &causes);
    short["headers"] = json!("incomplete");
    short["record"]["first_reasons"] = json!([headers[0], newer]);
    assert_eq!(
      in_order::<Completeness>(&keeping(short, &headers, 9)),
      expected,
      "{second}"
    );
  }
}

/// The review's case and every other of its kind: a limit that had room again, then one whose count never falls, beside
/// the requests that can have spent it.
#[test]
fn a_request_stands_between_a_refusal_that_can_pass_and_one_for_good() {
  for passing in PASSING {
    for last in LASTING {
      let case = format!("{passing} {last}");
      let refusals = [refused(passing), refused(last)];
      assert!(!in_order::<MediaReport>(&cut_short(&refusals, &[])), "{case}");
      for (outcome, opens) in [
        ("opened", true),
        ("failed", true),
        ("future_outcome", true),
        ("token", true),
        ("newer_limit", true),
        ("not_found", false),
        ("declined", false),
        ("declined_after_open", true),
        ("limit_reached", false),
      ] {
        let expected = opens || last == "companion_requests";
        let ((first, own), (second, later)) = (entry("1", outcome), entry("2", outcome));
        // The request came between the two, or before both, as its reason tells where it gives one.
        let between: Vec<Value> = [refused(passing)]
          .into_iter()
          .chain(own.clone())
          .chain([refused(last)])
          .collect();
        let report = cut_short(&between, std::slice::from_ref(&first));
        assert_eq!(in_order::<MediaReport>(&report), expected, "{case} {outcome}");
        let Some(own) = own else { continue };
        let before = [own, refused(passing), refused(last)];
        let report = cut_short(&before, std::slice::from_ref(&first));
        assert!(!in_order::<MediaReport>(&report), "{case} {outcome}");
        // Another request after it can have spent the limit.
        let [own, passed, ended] = before;
        let reasons: Vec<Value> = [own, passed].into_iter().chain(later).chain([ended]).collect();
        let report = cut_short(&reasons, &[first, second]);
        assert_eq!(in_order::<MediaReport>(&report), expected, "{case} {outcome}");
      }
      // The other order is no order of the checks, whatever was requested.
      let [passed, ended] = refusals;
      let opened = [companion_source("1", "opened")];
      assert!(
        !in_order::<MediaReport>(&cut_short(&[ended, passed], &opened)),
        "{case}"
      );
    }
    // A limit of a newer version can be checked anywhere, and two limits that can pass need no request.
    for other in ["working_memory", "retained_data", "future_limit"] {
      let report = cut_short(&[refused(passing), refused(other)], &[]);
      assert!(in_order::<MediaReport>(&report), "{passing} {other}");
    }
    for last in LASTING {
      assert!(in_order::<MediaReport>(&cut_short(
        &[refused("future_limit"), refused(last)],
        &[]
      )));
    }
  }
}

/// The review's case: a limit of the storage and then that of the sources refused companions, beside a request that can
/// have opened its source and a usage that says whether it did.
#[test]
fn the_usage_says_whether_a_request_opened_its_source() {
  let counting = |mut value: Value, opened: usize| {
    value["usage"]["sources_opened"] = json!(opened);
    value
  };
  // A companion that was opened ahead of both refusals, which counts and stands between none.
  let cut = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "truncated_input" } });
  for passing in PASSING {
    for last in LASTING {
      let refusals = [refused(passing), refused(last)];
      for outcome in ["failed", "future_outcome", "newer_limit"] {
        for (opened, counts) in [(0, false), (1, true)] {
          // One that failed at its opening ended the probe, so nothing was refused after it.
          let expected = counts || (last == "companion_requests" && outcome != "failed");
          let case = format!("{passing} {last} {outcome} {opened}");
          let (first, own) = entry("1", outcome);
          let [passed, ended] = refusals.clone();
          let reasons: Vec<Value> = [passed].into_iter().chain(own).chain([ended]).collect();
          let report = cut_short(&reasons, std::slice::from_ref(&first));
          assert_eq!(in_order::<MediaReport>(&counting(report, opened)), expected, "{case}");
          let mut error = ended_beside(&refusals[1], &refusals[0], &json!([primary_source(), first]));
          error["record"] = completeness_of("cut_short", &reasons)["record"].clone();
          // The error's own reason names no source, so the request of a newer outcome can have given it.
          let expected_of_an_error = expected || outcome == "future_outcome";
          assert_eq!(
            in_order::<ErrorRecord>(&counting(error, opened)),
            expected_of_an_error,
            "{case}"
          );
          let (second, own) = entry("2", outcome);
          let [passed, ended] = refusals.clone();
          let reasons: Vec<Value> = [cut.clone(), passed].into_iter().chain(own).chain([ended]).collect();
          let report = cut_short(&reasons, &[companion_source("1", "opened"), second]);
          let report = counting(report, opened.saturating_add(1));
          assert_eq!(in_order::<MediaReport>(&report), expected, "{case}");
        }
      }
    }
  }
}

/// A newer reason leaves the last request's known opening count intact (API sections 5.3 and 6.14).
#[test]
fn the_last_decline_spends_an_opening_only_after_a_successful_open() {
  let final_refusal = refused("sources_opened");
  let newer = json!({ "kind": "future_kind" });
  let first = json!({ "part": "companions", "source_identifier": "1", "reason": newer });
  let reasons = [first.clone(), final_refusal.clone()];
  for (outcome, opened) in [("declined_after_open", true), ("declined", false)] {
    let source = with(companion_source("1", outcome), "reason", newer.clone());
    let report = cut_short(&reasons, std::slice::from_ref(&source));
    assert_eq!(report["usage"]["sources_opened"], u64::from(opened));
    assert_eq!(in_order::<MediaReport>(&report), opened, "{outcome}");
    let mut error = ended_beside(&final_refusal, &first, &json!([primary_source(), source]));
    error["record"] = report["completeness"]["record"].clone();
    assert_eq!(in_order::<ErrorRecord>(&error), opened, "{outcome}");
  }
}

/// The review's case: the last source that the limit allows was opened, so no request followed it, whether another
/// limit had refused a companion before or none.
#[test]
fn no_request_follows_the_last_source_that_the_limit_allows() {
  for last in LASTING {
    let is_free = last == "companion_requests";
    for (outcomes, expected) in [
      (&["opened"][..], true),
      (&["not_found"], is_free),
      (&["opened", "not_found"], is_free),
      (&["opened", "declined"], is_free),
      (&["opened", "limit_reached"], is_free),
      (&["not_found", "opened"], true),
      (&["opened", "token"], true),
      (&["opened", "failed"], true),
      (&["not_found", "future_outcome"], true),
    ] {
      let (entries, own): (Vec<Value>, Vec<Option<Value>>) = ["1", "2"]
        .iter()
        .zip(outcomes)
        .map(|(one, outcome)| entry(one, outcome))
        .unzip();
      let of_the_requests: Vec<Value> = own.into_iter().flatten().collect();
      for before in [None, Some("working_memory"), Some("retained_data")] {
        let before = before.map(refused);
        let reasons = before.into_iter().chain(of_the_requests.clone()).chain([refused(last)]);
        let reasons: Vec<Value> = reasons.collect();
        let report = cut_short(&reasons, &entries);
        // The review of revision 291 found the same lookup read where that refusal was only counted: its limit is
        // exhausted all the same, which no entry can have met.
        if let [kept @ .., _] = &reasons[..]
          && !kept.is_empty()
        {
          let mut counted = report.clone();
          counted["completeness"] = keeping(counted["completeness"].take(), kept, 1);
          assert_eq!(
            in_order::<MediaReport>(&counted),
            expected,
            "{last} {outcomes:?} {}",
            reasons[0]
          );
        }
        assert_eq!(
          in_order::<MediaReport>(&report),
          expected,
          "{last} {outcomes:?} {}",
          reasons[0]
        );
        let sources: Value = [primary_source()].iter().chain(&entries).cloned().collect();
        let mut error = ended_beside(&refused(last), &reasons[0], &sources);
        error["record"] = completeness_of("cut_short", &reasons)["record"].clone();
        // An entry of a newer outcome can have given the error its own reason.
        let expected = expected || outcomes.contains(&"future_outcome");
        assert_eq!(
          in_order::<ErrorRecord>(&error),
          expected,
          "{last} {outcomes:?} {}",
          reasons[0]
        );
      }
    }
  }
}

/// The error's own reason is one of the two refusals, beside the first reason of the companions.
#[test]
fn the_reason_of_an_error_is_a_refusal_in_order_too() {
  let opened = json!([primary_source(), companion_source("1", "opened")]);
  for passing in PASSING {
    for last in LASTING {
      let error = stopped(&refused(last), &refused(passing));
      assert!(!in_order::<ErrorRecord>(&error), "{passing} {last}");
      assert!(in_order::<ErrorRecord>(&observing(error, &opened)), "{passing} {last}");
      let reversed = observing(stopped(&refused(passing), &refused(last)), &opened);
      assert!(!in_order::<ErrorRecord>(&reversed), "{passing} {last}");
    }
  }
  let both = stopped(&refused("companion_requests"), &refused("sources_opened"));
  assert!(!in_order::<ErrorRecord>(&observing(both, &opened)));
}

/// The states of two headers tell it where the reasons of the companions were counted alone. A resolver can answer with
/// the limit of the sources, whose request came before the refusal.
#[test]
fn two_headers_are_refused_in_the_order_of_the_checks() {
  let newer = json!({ "part": "companions", "reason": { "kind": "future_kind" } });
  let [requests, sources, memory] = ["companion_requests", "sources_opened", "working_memory"].map(refused);
  let asked = |report: &Value, outcome: &str| {
    let entry = companion_source("1", outcome);
    in_order::<MediaReport>(&with_sources(report.clone(), json!([primary_source(), entry])))
  };
  for (causes, alone, after_a_request) in [
    ([&requests, &requests], true, true),
    ([&sources, &sources], true, true),
    ([&memory, &memory], true, true),
    ([&memory, &requests], false, true),
    ([&sources, &memory], false, true),
    ([&requests, &sources], false, false),
    ([&sources, &requests], false, false),
  ] {
    let report = title_set_of(causes, &newer);
    assert_eq!(in_order::<MediaReport>(&report), alone, "{causes:?}");
    assert_eq!(asked(&report, "opened"), after_a_request, "{causes:?}");
  }
  // A request whose reason came first came before both, so that only a later one can stand between them.
  let not_found = requested("companion_not_found");
  let report = title_set_of([&memory, &requests], &not_found);
  let (first, _) = entry("1", "not_found");
  let mut entries = vec![primary_source(), first];
  for expected in [false, true] {
    let report = with_sources(report.clone(), json!(entries));
    assert_eq!(in_order::<MediaReport>(&report), expected, "{entries:?}");
    entries.push(companion_source("2", "opened"));
  }
  let answered = title_set_of([&requests, &sources], &newer);
  let entry = with(
    companion_source("1", "limit_reached"),
    "reason",
    sources["reason"].clone(),
  );
  let answered = with_sources(answered, json!([primary_source(), entry]));
  assert!(in_order::<MediaReport>(&answered));
}
