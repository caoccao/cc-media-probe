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

//! What became of each request, and what each header and each limit says of it (`api.md` sections 5.3 to 5.5 and 10.2;
//! `json-output.md` sections 7.2 and 7.14), as the review of plan revision 296 asked. Most of its cases have an entry
//! of a newer outcome, which was one thing for one check and another for the next:
//!
//! - **One request has one ending,** which a reason that names its source tells: an answer, a failure, or that it was
//!   read. What a report needs of a request that it does not name, a request of a newer outcome gives once.
//! - **A header has its own place in the order,** though its reason was counted, and ended behind a companion that it
//!   was searched for in.
//! - **A reason that was counted ahead** of the kept ones is one that its part can still have.

use cc_media_probe::completeness::Completeness;
use cc_media_probe::error::ErrorRecord;
use serde_json::{Value, json};

use crate::companion_courses::{Told, cut, limited, of, of_a_header, read_out_of, reference};
use crate::companion_lookup::{completeness_of, reads, refused};
use crate::fixtures::{companion_source, failure_of, with, with_partial, without};

pub(crate) const PARTIAL: Option<&str> = Some("partially_parsed_for_lack_of_bytes");
const SEARCHED: Option<&str> = Some("not_found_within_budget");

/// The cause of a companion of that kind.
pub(crate) fn cause(kind: &str) -> Value {
  json!({ "kind": kind })
}

/// The entry of that request, of a newer outcome.
pub(crate) fn newer(source: &str) -> Value {
  companion_source(source, "future_outcome")
}

/// The entry of that request, whose companion was not found.
pub(crate) fn missing(source: &str) -> Value {
  with(
    companion_source(source, "not_found"),
    "reason",
    cause("companion_not_found"),
  )
}

/// The reason with that source.
pub(crate) fn at(source: &str, reason: Value) -> Value {
  with(reason, "source_identifier", json!(source))
}

/// Whether the report reads.
pub(crate) fn is_read(told: &Told) -> bool {
  told.reads()[0]
}

/// The review's first finding: the storage refused the fields of a header that had been read in part, for a reason that
/// names its stream, beside one of the headers that names none. Kept, that reason was read, and counted it was not.
#[test]
fn the_fields_of_a_header_can_be_lost_for_a_reason_that_was_counted() {
  let [ended, lost, whole] = [
    of_a_header(0, &cut()),
    of_a_header(0, &limited("working_memory")),
    of("headers", &limited("working_memory")),
  ];
  let tags = of("tags", &limited("working_memory"));
  for (kept, state, omitted, expected) in [
    (vec![&ended, &lost, &tags, &whole], PARTIAL, 0, true),
    (vec![&ended, &tags, &whole], PARTIAL, 0, false),
    (vec![&ended, &tags, &whole], PARTIAL, 1, true),
    // A header of which no field was read has none to lose.
    (vec![&ended, &tags, &whole], SEARCHED, 1, false),
    // It lost them for one reason alone.
    (vec![&ended, &tags, &lost, &whole], PARTIAL, 1, false),
  ] {
    let told = Told {
      kept: kept.iter().map(|reason| (*reason).clone()).collect(),
      omitted,
      stops: [Some("headers"), None],
      headers: [Some(cut()), None],
      states: [state, None],
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{kept:?} {omitted}");
  }
}

/// The review's second finding: every reason of discovery that names the limit is given, so none was counted ahead.
#[test]
fn discovery_has_no_more_reasons_than_streams_and_companions() {
  let tags = of("tags", &limited("working_memory"));
  let own = of("discovery", &limited("working_memory"));
  let of_a_stream = |stream: usize| with(own.clone(), "stream", json!(stream));
  let all = [own.clone(), of_a_stream(0), of_a_stream(1)];
  for (count, entries, expected) in [
    (1, vec![], true),
    (2, vec![], true),
    (3, vec![], false),
    (3, vec![companion_source("1", "opened")], true),
    (3, vec![newer("1")], false),
  ] {
    let told = Told {
      kept: [of("discovery", &cut()), tags.clone()]
        .into_iter()
        .chain(all[..count].iter().cloned())
        .collect(),
      omitted: 1,
      stops: [Some("discovery"), None],
      references: entries.iter().map(|entry| reference(Some(entry))).collect(),
      opened: Some(usize::from(entries.iter().any(|entry| entry["outcome"] == "opened"))),
      entries: entries.clone(),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{count} {entries:?}");
  }
}

/// The review's third finding: the timing has another reason that names the limit only for a companion that was read,
/// which the count of the sources opened tells of an entry of a newer outcome.
#[test]
fn a_reason_that_was_counted_ahead_needs_a_companion_that_was_opened() {
  let [ended, own] = [cut(), limited("working_memory")].map(|cause| of("timing", &cause));
  let tags = of("tags", &limited("working_memory"));
  for (opened, expected) in [(0, false), (1, true)] {
    let told = Told {
      kept: vec![ended.clone(), tags.clone(), own.clone()],
      omitted: 1,
      stops: [Some("timing"), None],
      entries: vec![newer("1")],
      opened: Some(opened),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{opened}");
  }
}

/// The review's fourth finding: the source failed that a header was read from, for which its state alone has the
/// reason. The fields that it had given were lost behind that, so no limit refused a companion after it.
#[test]
fn a_header_that_a_failure_ended_stands_behind_it() {
  let lost = of_a_header(1, &limited("working_memory"));
  let ended = of_a_header(0, &cut());
  for (kept, own, expected) in [
    ([&ended, &lost, &refused("working_memory")], "source_failed", false),
    ([&ended, &refused("working_memory"), &lost], "source_failed", true),
    ([&ended, &lost, &refused("working_memory")], "truncated_input", true),
  ] {
    let mut told = Told {
      kept: kept.map(Value::clone).to_vec(),
      omitted: 1,
      stops: [Some("headers"), None],
      references: vec![reference(None)],
      headers: [Some(cut()), Some(cause(own))],
      states: [None, PARTIAL],
      ..Told::default()
    };
    if expected && own == "source_failed" {
      told.stops = [Some("companions"), None];
    }
    let mut report = told.report();
    if own == "source_failed" {
      report["sources"][0]["outcome"] = json!("failed");
    }
    assert_eq!(
      reads::<cc_media_probe::MediaReport>(&report),
      expected,
      "{kept:?} {own}"
    );
  }
}

/// The review's fifth finding: a header that a missing companion ended was searched for in one that was opened before
/// that, and the only one that was opened was requested later.
#[test]
fn a_header_was_searched_for_ahead_of_its_end() {
  let gone = cause("companion_not_found");
  let header = at("1", of_a_header(0, &gone));
  let answer = at("1", of("companions", &gone));
  for state in [PARTIAL, SEARCHED] {
    for (kept, expected) in [
      ([&header, &answer], false),
      // The companions' reason came first, so that the later one can have been read by the header's end.
      ([&answer, &header], true),
    ] {
      let told = Told {
        kept: kept.map(Value::clone).to_vec(),
        entries: vec![missing("1"), companion_source("2", "opened")],
        headers: [Some(gone.clone()), None],
        states: [state, None],
        ..Told::default()
      };
      assert_eq!(is_read(&told), expected, "{state:?} {kept:?}");
    }
  }
}

/// The review's sixth and seventh findings: a request gave one answer, and a companion that gave none was not read,
/// which a completeness tells alone. The usage counts what an entry of a newer outcome was by its answer.
#[test]
fn a_request_has_one_ending() {
  let answer = |kind: &str| at("1", of("companions", &cause(kind)));
  let token = at("1", refused("working_memory"));
  for (reasons, expected) in [
    (vec![answer("companion_not_found")], true),
    (vec![answer("companion_not_found"), answer("companion_not_found")], true),
    (vec![answer("companion_not_found"), answer("companion_declined")], false),
    (
      vec![answer("companion_not_found"), at("1", of("companions", &cut()))],
      false,
    ),
    (vec![token.clone(), at("1", of("companions", &cut()))], false),
    (
      vec![answer("companion_not_found"), at("2", of("companions", &cut()))],
      true,
    ),
    // What a limit of a newer version stopped can have been read.
    (
      vec![at("1", refused("future_limit")), at("1", of("companions", &cut()))],
      true,
    ),
  ] {
    let completeness = completeness_of("cut_short", &reasons);
    assert_eq!(reads::<Completeness>(&completeness), expected, "{reasons:?}");
  }
  for (reason, stopped, allowed) in [(answer("companion_not_found"), None, 0), (token, Some("companions"), 1)] {
    for opened in [0, 1] {
      let told = Told {
        kept: vec![reason.clone()],
        stops: [stopped, None],
        entries: vec![newer("1")],
        opened: Some(opened),
        ..Told::default()
      };
      assert_eq!(is_read(&told), opened == allowed, "{reason} {opened}");
    }
  }
}

/// The review's eighth finding: one request met one of the two limits of lookup, so the other one refused a companion,
/// which has its reference.
#[test]
fn one_request_met_one_limit() {
  let own = of("companions", &cut());
  for (limits, references, omitted, expected) in [
    (&["companion_requests"][..], 0, 1, true),
    (&["companion_requests", "sources_opened"], 0, 2, false),
    (&["companion_requests", "sources_opened"], 1, 2, true),
    (&["companion_requests", "sources_opened"], 1, 1, false),
  ] {
    let told = Told {
      kept: vec![own.clone()],
      omitted,
      entries: vec![newer("1")],
      references: vec![reference(None); references],
      ..Told::default()
    };
    for opened in [0, 1] {
      let mut report = told.report();
      report["usage"]["sources_opened"] = json!(opened);
      let record = &mut report["completeness"]["record"];
      record["exhausted"] = [&["retained_data"], limits]
        .concat()
        .iter()
        .map(|limit| json!(limit))
        .collect();
      record["first_stopped"] = limits
        .iter()
        .map(|limit| json!({ "limit": limit, "part": "companions" }))
        .collect();
      // A request that a limit answered opened nothing, and one that opened its source met none.
      assert_eq!(
        reads::<cc_media_probe::MediaReport>(&report),
        expected && opened == 0,
        "{limits:?} {references} {omitted} {opened}"
      );
    }
  }
}

/// The review's ninth finding: a reason says that a source failed and not which. One entry alone can have, whose source
/// was not opened, so that it failed at its opening and nothing was requested after it.
#[test]
fn a_failure_that_names_no_source_is_of_one_that_can_have_failed() {
  let failure = of("discovery", &cause("source_failed"));
  let answer = at("2", of("companions", &cause("companion_not_found")));
  for (entries, opened, expected) in [
    (vec![newer("1"), missing("2")], 0, false),
    (vec![newer("1"), missing("2")], 1, true),
    (vec![companion_source("1", "opened"), newer("2")], 1, false),
  ] {
    let told = Told {
      kept: vec![answer.clone(), failure.clone()],
      entries: entries.clone(),
      opened: Some(opened),
      ..Told::default()
    };
    let mut report = told.report();
    report["sources"][0]["outcome"] = json!("opened");
    assert_eq!(
      reads::<cc_media_probe::MediaReport>(&report),
      expected,
      "{entries:?} {opened}"
    );
  }
}

/// The review's tenth finding: the companion failed at its opening by the error alone, so the companions of the partial
/// report fell short for it.
#[test]
fn a_partial_report_beside_a_failed_opening_has_its_companions_short() {
  let entry = newer("1");
  let failure = at("1", of("companions", &cause("source_failed")));
  for (kept, omitted, opened, expected) in [
    (vec![of("discovery", &cut())], 1, 0, false),
    (vec![of("discovery", &cut())], 1, 1, true),
    (vec![of("discovery", &cut()), failure], 0, 0, true),
  ] {
    let told = Told {
      kept: kept.clone(),
      omitted,
      entries: vec![entry.clone()],
      opened: Some(opened),
      ..Told::default()
    };
    let mut report = told.report();
    report["sources"][0]["outcome"] = json!("opened");
    let error = failure_of("1", entry.get("attempted_identity"), &report["sources"]);
    let mut error = with_partial(without(error, "observations"), report.clone());
    error["record"] = report["completeness"]["record"].clone();
    error["usage"] = report["usage"].clone();
    assert_eq!(reads::<ErrorRecord>(&error), expected, "{kept:?} {opened}");
  }
}

/// The review's eleventh finding: the state of a header says that its companion was not found, which the entry of a
/// newer outcome alone can have given. The headers and the companions each have that reason, and both were counted.
#[test]
fn a_header_and_the_companions_have_a_reason_each() {
  let kept = vec![of_a_header(0, &cut()), of("companions", &cut())];
  // However many requests a newer version wrote, each gave one answer.
  for (count, omitted, expected) in [
    (1, 0, false),
    (1, 1, false),
    (1, 2, true),
    (40, 1, false),
    (40, 2, true),
  ] {
    let told = Told {
      kept: kept.clone(),
      omitted,
      entries: (1..=count).map(|source| newer(&source.to_string())).collect(),
      headers: [Some(cut()), Some(cause("companion_not_found"))],
      opened: Some(0),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{count} {omitted}");
  }
  // A companion that was read is no such one.
  let told = Told {
    kept: [kept, vec![read_out_of("1")]].concat(),
    omitted: 2,
    entries: vec![newer("1")],
    headers: [Some(cut()), Some(cause("companion_not_found"))],
    opened: Some(1),
    ..Told::default()
  };
  assert!(!is_read(&told));
}
