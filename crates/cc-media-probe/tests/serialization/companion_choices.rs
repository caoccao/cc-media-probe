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

//! What a report leaves open of its requests and of its limits, and each thing that can explain it (`api.md` section
//! 5.3; `json-output.md` sections 7.2 and 7.14), as the review of plan revision 297 asked. Each of its cases has one
//! thing alone that explains it, which reading passed over, or none, where reading took one that something else rules
//! out:
//!
//! - **What became of a request** is tried for each that can have ended so, the probed file and those ahead of a known
//!   answer among them.
//! - **What reading takes of a request** is held to all that a reason of it is: its place in the order, the aliases of
//!   its source, and the reason that the companions then have.
//! - **What one limit took** of a request or of a header, no other can have.

use cc_media_probe::MediaReport;
use serde_json::{Value, json};

use crate::companion_courses::{Told, cut, limited, of, of_a_header};
use crate::companion_endings::{PARTIAL, at, cause, is_read, missing, newer};
use crate::companion_lookup::{reads, refused};
use crate::fixtures::{companion_source, with};

/// The entry of that request, which the resolver declined.
fn declined(source: &str) -> Value {
  with(
    companion_source(source, "declined"),
    "reason",
    cause("companion_declined"),
  )
}

/// The report whose limits `names` stopped the companions first, the retained data being exhausted beside them.
fn stopping_the_companions(told: &Told, names: &[&str]) -> Value {
  let mut report = told.report();
  let record = &mut report["completeness"]["record"];
  let exhausted = names.iter().chain(["retained_data"].iter());
  record["exhausted"] = exhausted.map(|limit| json!(limit)).collect();
  record["first_stopped"] = names
    .iter()
    .map(|limit| json!({ "limit": limit, "part": "companions" }))
    .collect();
  report
}

/// The review's second finding: the probed file is the source that failed, by an outcome of a newer version, whether or
/// not the reason names it.
#[test]
fn the_probed_file_can_have_failed_by_a_newer_outcome() {
  let failure = of("discovery", &cause("source_failed"));
  for (reason, outcome, entries, expected) in [
    (at("0", failure.clone()), "future_outcome", vec![], true),
    (failure.clone(), "future_outcome", vec![], true),
    (at("0", failure.clone()), "opened", vec![], false),
    (failure.clone(), "opened", vec![], false),
    // A request was made and answered before that.
    (failure, "future_outcome", vec![companion_source("1", "opened")], true),
  ] {
    let mut report = Told {
      kept: vec![reason.clone()],
      entries: entries.clone(),
      ..Told::default()
    }
    .report();
    report["sources"][0]["outcome"] = json!(outcome);
    assert_eq!(
      reads::<MediaReport>(&report),
      expected,
      "{reason} {outcome} {entries:?}"
    );
  }
}

/// The review's third and fourth findings: the header lost its fields ahead of the answer of request 3, so a companion
/// was missing before that one, which only the entry of a newer outcome can say. That the companions' first reason was
/// not kept says nothing of what stood ahead of it.
#[test]
fn a_missing_companion_ended_a_header_ahead_of_a_known_one() {
  let gone = cause("companion_not_found");
  let [companions, ended, lost] = [
    of("companions", &cut()),
    of("headers", &cut()),
    of_a_header(0, &limited("working_memory")),
  ];
  let answers = [
    at("3", of("companions", &cause("companion_declined"))),
    at("4", of("companions", &gone)),
  ];
  let whole = [&[companions.clone(), ended.clone(), lost.clone()][..], &answers].concat();
  // The header of another stream names request 3 ahead of what is then the companions' first kept reason.
  let other = at("3", of_a_header(1, &cause("companion_declined")));
  let without_the_first = [&[ended, lost, other][..], &answers].concat();
  for (second, expected) in [
    (newer("2"), true),
    (declined("2"), false),
    (companion_source("2", "opened"), false),
  ] {
    for (kept, unkept) in [
      (whole.clone(), vec![]),
      (without_the_first.clone(), vec![companions.clone()]),
    ] {
      let is_second_short = kept.len() > whole.len() || !unkept.is_empty();
      let omitted = 2 + unkept.len() + usize::from(second["outcome"] == "declined");
      let told = Told {
        kept,
        unkept,
        omitted,
        stops: [Some("headers"), None],
        entries: vec![
          companion_source("1", "opened"),
          second.clone(),
          declined("3"),
          missing("4"),
        ],
        headers: [Some(gone.clone()), is_second_short.then(|| cause("companion_declined"))],
        states: [PARTIAL, None],
        opened: Some(1 + usize::from(second["outcome"] == "opened")),
        ..Told::default()
      };
      assert_eq!(is_read(&told), expected, "{second} {:?}", told.kept);
    }
  }
}

/// The review's fifth finding: of five requests the source of each but one was opened, so that one alone can have met
/// the limit that stopped the companions first.
#[test]
fn a_limit_is_met_by_whichever_request_can_have() {
  let own = |source: &str| at(source, of("companions", &limited("bytes_read")));
  for (read, opened, has_streams, expected) in [
    (&["1", "2", "4", "5"][..], 4, false, true),
    (&["2", "3", "4", "5"], 4, false, true),
    (&["1", "2", "3", "4"], 4, false, true),
    // Where the usage counts that one too, the limit had stopped what was read of it.
    (&["1", "2", "4", "5"], 5, false, true),
    // Each of them was read, and has its reason behind that of the tags, unless a stream has a header in one, whose
    // reason names it.
    (&["1", "2", "3", "4", "5"], 5, false, false),
    (&["1", "2", "3", "4", "5"], 5, true, true),
  ] {
    let mut kept = vec![
      of("companions", &cut()),
      of("tags", &limited("bytes_read")),
      of("companions", &limited("bytes_read")),
    ];
    kept.extend(read.iter().map(|source| own(source)));
    let told = Told {
      kept,
      omitted: 1,
      entries: ["1", "2", "3", "4", "5"].map(newer).to_vec(),
      opened: Some(opened),
      ..Told::default()
    };
    let mut report = stopping_the_companions(&told, &["bytes_read"]);
    if !has_streams {
      report["streams"] = json!([]);
    }
    assert_eq!(
      reads::<MediaReport>(&report),
      expected,
      "{read:?} {opened} {has_streams}"
    );
  }
}

/// The review's sixth finding: the answer by which a limit had stopped the companions came ahead of the failure that
/// ended lookup, though nothing but the limit tells it.
#[test]
fn an_answer_that_was_counted_came_ahead_of_a_failure() {
  let failure = at("0", of("timing", &cause("source_failed")));
  let [first, own] = [cut(), limited("bytes_read")].map(|cause| of("companions", &cause));
  let tags = of("tags", &limited("bytes_read"));
  for (kept, expected) in [
    ([&failure, &first, &tags, &own], false),
    ([&first, &failure, &tags, &own], true),
    ([&first, &tags, &failure, &own], true),
  ] {
    let told = Told {
      kept: kept.map(Value::clone).to_vec(),
      omitted: 1,
      entries: vec![newer("1")],
      opened: Some(0),
      ..Told::default()
    };
    let report = stopping_the_companions(&told, &["bytes_read"]);
    assert_eq!(reads::<MediaReport>(&report), expected, "{kept:?}");
  }
}

/// The review's seventh finding: source 2 was found to be source 1, which was open then, so that no answer had closed
/// it again. What an alias of a newer outcome says of source 1, only its version knows, but it was found itself.
#[test]
fn a_source_that_an_alias_names_gave_no_answer() {
  for (alias, answered, opened, expected) in [
    (Some("opened"), "1", 2, false),
    (None, "1", 2, true),
    (Some("future_outcome"), "1", 1, true),
    (Some("future_outcome"), "2", 1, false),
  ] {
    for reason in [
      refused("working_memory"),
      of("companions", &cause("companion_not_found")),
    ] {
      let is_missing = reason["reason"]["kind"] == "companion_not_found";
      let second = companion_source("2", alias.unwrap_or("opened"));
      let second = if alias.is_some() {
        with(second, "alias_of", json!("1"))
      } else {
        second
      };
      let told = Told {
        kept: vec![at(answered, reason.clone())],
        stops: [(!is_missing).then_some("companions"), None],
        entries: vec![newer("1"), second],
        // One that was not found was not opened either.
        opened: Some(opened - usize::from(is_missing)),
        ..Told::default()
      };
      assert_eq!(is_read(&told), expected, "{alias:?} {answered} {reason}");
    }
  }
}

/// The review's eighth finding: the reason of an entry of a newer outcome says nothing that this version knows, so
/// where a header needs that answer the entry gave it like any other: the companions have a reason more, and nothing
/// was opened.
#[test]
fn the_reason_of_a_newer_outcome_settles_nothing() {
  let kept = vec![of("headers", &cut()), of("companions", &cut())];
  for stored in [None, Some("companion_not_found"), Some("companion_declined")] {
    for (omitted, opened, expected) in [(1, 0, false), (2, 0, true), (2, 1, false), (1, 1, false)] {
      let entry = match stored {
        Some(kind) => with(newer("1"), "reason", cause(kind)),
        None => newer("1"),
      };
      let told = Told {
        kept: kept.clone(),
        omitted,
        entries: vec![entry],
        headers: [Some(cause("companion_not_found")), None],
        opened: Some(opened),
        ..Told::default()
      };
      assert_eq!(is_read(&told), expected, "{stored:?} {omitted} {opened}");
    }
  }
}

/// The review's ninth finding: a header loses its fields to one limit, so that two that had stopped the headers so need
/// two of them.
#[test]
fn a_header_loses_its_fields_once() {
  let limits = ["working_memory", "retained_data"];
  let ended = of_a_header(0, &cut());
  let later = |part: &str| limits.map(|limit| of(part, &limited(limit)));
  let kept = [&[ended][..], &later("tags"), &later("headers")].concat();
  for (second, expected) in [(None, false), (Some("not_found_within_budget"), false), (PARTIAL, true)] {
    let told = Told {
      kept: kept.clone(),
      omitted: 2 + usize::from(second.is_some()),
      stops: [Some("headers"); 2],
      headers: [Some(cut()), second.map(|_| cut())],
      states: [PARTIAL, second],
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{second:?}");
  }
}
