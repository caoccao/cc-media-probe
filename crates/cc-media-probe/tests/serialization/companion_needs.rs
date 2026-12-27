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

//! What a report needs of its requests, and what says that one of them cannot have given it (`api.md` sections 5.3, 5.4
//! and 5.5; `json-output.md` sections 7.2 and 7.14), as the review of plan revision 298 asked. Each of its cases stands
//! beside those that differ from it in one thing:
//!
//! - **Any request can have been the one,** wherever it stands, and only what this version knows rules one out.
//! - **A limit of a newer version** gives an answer like any other, and one request gives no two.
//! - **What was read of a companion** says that it was opened: its bytes, and a header in it, a second one of a stream
//!   among them.
//!
//! The wider search at that review found the last five: a reason of a newer kind that was recorded too late for the
//! limit that it was taken for, a limit of lookup met behind the failure that had ended it, a header and its companion
//! counted as one reason, a header of a newer limit held to an order where its reason was counted alone, and a
//! companion named beside companions that never ran.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::Completeness;
use serde_json::{Value, json};

use crate::companion_courses::{Told, cut, limited, of, of_a_header, reference};
use crate::companion_endings::{PARTIAL, at, cause, is_read, missing, newer};
use crate::companion_lookup::{completeness_of, reads, refused};
use crate::fixtures::{companion_source, primary_source, with};

/// A limit of a newer version.
const LATER: &str = "future_limit";

/// The reason of a companion which that limit refused or stopped.
fn limited_later() -> Value {
  json!({ "kind": "companion_limited", "limit": LATER })
}

/// The completeness whose limits stopped those parts first, each in its place of the record.
pub(crate) fn stopping(mut completeness: Value, stops: &[(&str, &str)]) -> Value {
  let record = &mut completeness["record"];
  record["exhausted"] = stops.iter().map(|(limit, _)| json!(limit)).collect();
  record["first_stopped"] = stops
    .iter()
    .filter(|(_, part)| !part.is_empty())
    .map(|(limit, part)| json!({ "limit": limit, "part": part }))
    .collect();
  completeness
}

/// Whether the report reads whose limits stopped those parts first.
pub(crate) fn is_read_with(told: &Told, stops: &[(&str, &str)]) -> bool {
  let mut report = told.report();
  report["completeness"] = stopping(told.completeness(), stops);
  reads::<MediaReport>(&report)
}

/// The review's first finding: a header ended for a companion that was not found behind what was read of one and ahead
/// of the answer of the next but one, so that the request between them alone can have missed it, wherever among nine
/// these stand.
#[test]
fn any_request_can_have_missed_the_companion() {
  let opened = |source: usize| companion_source(&source.to_string(), "opened");
  let declined = |source: usize| {
    with(
      companion_source(&source.to_string(), "declined"),
      "reason",
      cause("companion_declined"),
    )
  };
  for (read, is_open) in (1..=7).flat_map(|read| [(read, true), (read, false)]) {
    let entry = |source: usize| match source.checked_sub(read) {
      Some(0) => opened(source),
      Some(1) if !is_open => opened(source),
      Some(2) => declined(source),
      _ => newer(&source.to_string()),
    };
    let told = Told {
      kept: vec![
        at(&read.to_string(), of("tags", &limited("working_memory"))),
        of("headers", &cut()),
        of_a_header(0, &limited("retained_data")),
        at(&(read + 2).to_string(), of("companions", &cause("companion_declined"))),
      ],
      unkept: vec![refused("working_memory")],
      omitted: 3,
      stops: [Some("tags"), Some("headers")],
      entries: (1..=9).map(entry).collect(),
      references: vec![reference(None)],
      headers: [Some(cause("companion_not_found")), None],
      states: [PARTIAL, None],
      opened: Some(1 + usize::from(!is_open)),
    };
    assert_eq!(is_read(&told), is_open, "{read}");
  }
}

/// The review's second finding: a stream whose first header was read whole can have a second one, which ended inside a
/// companion at a limit. Its reason explains the limit's first stop, unless each stream has given its own.
#[test]
fn a_second_header_can_have_met_the_limit() {
  let own = |stream: usize| {
    with(
      at("1", of("companions", &limited("bytes_read"))),
      "stream",
      json!(stream),
    )
  };
  let first = [of("companions", &cut()), of("tags", &limited("bytes_read"))];
  let later = [
    of("companions", &limited("bytes_read")),
    at("1", of("companions", &limited("bytes_read"))),
  ];
  let stops = [("bytes_read", "companions"), ("retained_data", "")];
  for (ahead, behind, omitted, expected) in [
    (vec![], vec![], 1, true),
    (vec![], vec![own(0)], 1, true),
    (vec![], vec![own(1)], 1, true),
    (vec![], vec![own(0), own(1)], 1, false),
    (vec![own(1)], vec![own(0)], 0, true),
    (vec![], vec![], 0, false),
  ] {
    let told = Told {
      kept: [&first[..1], &ahead, &first[1..], &later, &behind].concat(),
      omitted,
      entries: vec![companion_source("1", "opened")],
      ..Told::default()
    };
    assert_eq!(is_read_with(&told, &stops), expected, "{ahead:?} {behind:?} {omitted}");
  }
}

/// The review's third finding: a reason that only a newer version knows says nothing of when the companion that it
/// names was requested, so that an earlier one can have been missing behind it.
#[test]
fn a_reason_of_a_newer_kind_orders_no_request() {
  for (kind, expected) in [("future_kind", true), ("truncated_input", false)] {
    let told = Told {
      kept: vec![
        of("headers", &cut()),
        at("2", of("tags", &cause(kind))),
        of("companions", &cut()),
      ],
      omitted: 2,
      entries: vec![newer("1"), companion_source("2", "opened")],
      headers: [Some(cause("companion_not_found")), None],
      opened: Some(1),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{kind}");
  }
}

/// The review's fourth finding: a limit of a newer version that a header names can have answered a request whose
/// outcome that version alone knows, whatever was read of it, and otherwise refused a companion, which has a reference.
#[test]
fn a_limit_of_a_newer_version_can_have_answered_a_request() {
  let read = with(newer("1"), "bytes_read", json!(2));
  let stops = [("retained_data", ""), (LATER, "companions")];
  for (entries, opened, expected) in [
    (vec![newer("1")], 0, true),
    (vec![newer("1")], 1, true),
    (vec![read], 1, true),
    (vec![companion_source("1", "opened")], 1, false),
    (vec![missing("1")], 0, false),
    (vec![], 0, false),
  ] {
    for is_listed in [false, true] {
      let gave_none = entries.iter().any(|entry| entry["outcome"] == "not_found");
      let told = Told {
        kept: vec![of("headers", &cut()), of("companions", &cut())],
        omitted: 2 + usize::from(gave_none),
        entries: entries.clone(),
        references: is_listed.then(|| reference(None)).into_iter().collect(),
        headers: [Some(limited_later()), None],
        opened: Some(opened),
        ..Told::default()
      };
      assert_eq!(is_read_with(&told, &stops), expected || is_listed, "{entries:?}");
    }
  }
}

/// The review's fifth finding: a source that gave bytes was opened, whatever its outcome, and so was one that a part
/// was read out of. The usage counts both.
#[test]
fn a_source_that_gave_bytes_was_opened() {
  for (bytes, opened, expected) in [(2, 1, false), (2, 2, true), (0, 1, true)] {
    let told = Told {
      kept: vec![at("2", of("tags", &cut()))],
      entries: vec![with(newer("1"), "bytes_read", json!(bytes)), newer("2")],
      opened: Some(opened),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{bytes} {opened}");
  }
}

/// The review's sixth finding: one request has one ending, also where a limit of a newer version is one of the two that
/// what was established alone gives it.
#[test]
fn a_companion_that_a_newer_limit_stopped_did_not_fail() {
  let answer = at("1", of("companions", &limited_later()));
  for (failed, expected) in [("1", false), ("2", true), ("0", true)] {
    let failure = at(failed, of("tags", &cause("source_failed")));
    for kept in [vec![answer.clone(), failure.clone()], vec![failure, answer.clone()]] {
      let told = Told {
        kept,
        ..Told::default()
      };
      let completeness = stopping(told.completeness(), &[(LATER, "companions")]);
      assert_eq!(reads::<Completeness>(&completeness), expected, "{failed}");
    }
  }
}

/// The review's seventh finding: a failure that names a stream is that of a header which was read in the companion, so
/// this one had been opened, and it is no reason of a companion that was not.
#[test]
fn a_failure_that_names_a_stream_came_behind_the_opening() {
  let failure = at("1", of("companions", &cause("source_failed")));
  let of_a_stream = with(failure.clone(), "stream", json!(0));
  for (reason, opened, omitted, expected) in [
    (&failure, 0, 0, true),
    (&failure, 1, 0, true),
    (&of_a_stream, 0, 0, false),
    (&of_a_stream, 0, 1, false),
    (&of_a_stream, 1, 0, true),
  ] {
    let told = Told {
      kept: vec![reason.clone()],
      omitted,
      entries: vec![companion_source("1", "failed")],
      opened: Some(opened),
      ..Told::default()
    };
    let mut report = told.report();
    report["sources"][0] = primary_source();
    assert_eq!(reads::<MediaReport>(&report), expected, "{reason} {opened} {omitted}");
  }
}

/// A reason of a newer kind can be the one by which a limit stopped its part, where it stands ahead of the other parts'
/// reasons that name the limit. Behind those, one more was counted.
#[test]
fn a_reason_of_a_newer_kind_names_a_limit_where_it_stands() {
  let (own, other) = (
    of("tags", &cause("future_kind")),
    of("discovery", &limited("working_memory")),
  );
  let first = of("tags", &cut());
  for (kept, unkept, omitted, expected) in [
    (vec![own.clone(), other.clone()], vec![], 0, true),
    (vec![other.clone(), own.clone()], vec![], 1, false),
    (vec![other.clone(), own.clone()], vec![first.clone()], 1, false),
    (vec![other, own], vec![first], 2, true),
  ] {
    let told = Told {
      kept,
      unkept,
      omitted,
      stops: [Some("tags"), None],
      ..Told::default()
    };
    assert_eq!(told.reads(), [expected; 2], "{:?} {omitted}", told.kept);
  }
}

/// A limit that only lookup charges was exhausted by a refusal or an answer, ahead of the failure that ended lookup, as
/// what was established alone says too.
#[test]
fn a_limit_of_lookup_was_met_ahead_of_a_failure() {
  let failure = |part: &str| at("1", of(part, &cause("source_failed")));
  for limit in ["companion_requests", "sources_opened"] {
    for (kept, expected) in [
      (vec![failure("companions")], false),
      (vec![failure("tags"), of("companions", &cut())], false),
      (vec![of("companions", &cut()), failure("tags")], true),
    ] {
      let told = Told {
        kept,
        omitted: 1,
        ..Told::default()
      };
      let completeness = stopping(told.completeness(), &[("retained_data", ""), (limit, "companions")]);
      assert_eq!(
        reads::<Completeness>(&completeness),
        expected,
        "{limit} {:?}",
        told.kept
      );
    }
  }
}

/// The header of another stream can have named the limit ahead of the companions' first reason. It has a reason then,
/// and the companions have their own of the same refusal, which came ahead of the failure that ended lookup.
#[test]
fn a_header_and_its_companion_have_a_reason_each() {
  let ahead = [of("headers", &cut()), of("discovery", &limited("working_memory"))];
  let first = of("companions", &cut());
  let failure = at("0", of("companions", &cause("source_failed")));
  for (behind, omitted, expected) in [
    (vec![first.clone()], 1, false),
    (vec![first.clone()], 2, true),
    (vec![first, refused("working_memory")], 1, true),
    (vec![failure], 2, false),
  ] {
    let told = Told {
      kept: [&ahead[..], &behind].concat(),
      omitted,
      stops: [Some("companions"), None],
      ..Told::default()
    };
    assert_eq!(told.reads()[1], expected, "{behind:?} {omitted}");
  }
}

/// Only its version knows what a reason of a header records beside others of its stream that names a limit of a newer
/// version, whether that reason was kept or counted.
#[test]
fn a_header_of_a_newer_limit_is_held_to_no_order() {
  let stops = [
    ("working_memory", "headers"),
    ("retained_data", ""),
    (LATER, "companions"),
  ];
  let lost = of_a_header(0, &limited("working_memory"));
  for is_kept in [true, false] {
    let own = is_kept.then(|| of_a_header(0, &limited_later()));
    let told = Told {
      kept: [lost.clone()]
        .into_iter()
        .chain(own)
        .chain([of("companions", &limited_later())])
        .collect(),
      omitted: usize::from(!is_kept),
      references: vec![reference(None)],
      headers: [Some(limited_later()), None],
      states: [PARTIAL, None],
      ..Told::default()
    };
    assert!(is_read_with(&told, &stops), "{is_kept}");
  }
}

/// Where the companions never ran, none was requested, so no reason names the source of one.
#[test]
fn no_companion_is_named_where_none_ran() {
  for status in ["not_applicable", "not_enabled", "complete"] {
    for (source, kind, is_a_companions) in [
      ("0", "truncated_input", false),
      ("1", "truncated_input", true),
      ("1", "future_kind", false),
    ] {
      let mut completeness = completeness_of(status, &[at(source, of("tags", &cause(kind)))]);
      completeness["tags"] = json!("incomplete");
      if status == "not_enabled" {
        let off = of("companions", &cause("companions_not_enabled"));
        completeness["reasons"].as_array_mut().unwrap().push(off.clone());
        completeness["record"]["first_reasons"]
          .as_array_mut()
          .unwrap()
          .push(off);
      }
      let expected = status == "complete" || !is_a_companions;
      assert_eq!(
        reads::<Completeness>(&completeness),
        expected,
        "{status} {source} {kind}"
      );
    }
  }
}
