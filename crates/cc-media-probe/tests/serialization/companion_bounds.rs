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

//! What a result rules out whichever of its open entries did what, as the review of plan revision 300 asked
//! (`json-output.md` sections 7.2 and 7.13; `api.md` sections 5.3 and 5.4). It found results taken that no lookup
//! gives, some since there were too many ways to try. Each of its cases stands beside those that differ from it in one
//! thing:
//!
//! - **The counts** of the sources opened, of the bytes and of the reasons omitted hold in every way, so they are held
//!   ahead of the ways.
//! - **A header lies in a companion that was requested ahead of its reason,** one that nothing tells of too, and one
//!   whose reason stands against the companions and names no source.
//! - **An alias of an outcome of a newer version** can have been read through the source that it names, whatever became
//!   of it.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::Completeness;
use cc_media_probe::error::ErrorRecord;
use serde_json::{Value, json};

use crate::companion_courses::{Told, cut, limited, of, of_a_header, reference};
use crate::companion_endings::{at, cause, is_read, missing, newer};
use crate::companion_lookup::{completeness_of, reads};
use crate::companion_needs::stopping;
use crate::fixtures::{companion_source, failure_of, primary_source, stream, with, with_partial};

/// A limit of a newer version.
const LATER: &str = "future_limit";

/// As many requests of outcomes of a newer version, of which every second one gave no byte, so that no two that follow
/// one another say the same.
fn of_newer_outcomes(count: usize) -> Vec<Value> {
  let entries = (1..=count).map(|source| (source, newer(&source.to_string())));
  entries
    .map(|(source, entry)| match source % 2 {
      0 => with(entry, "bytes_read", json!(0)),
      _ => entry,
    })
    .collect()
}

/// Whether a report reads whose streams have those causes for a header that was never attempted, each counted for the
/// headers and for the companions, beside those entries and as many sources opened. The limits stopped the companions.
fn reads_beside(causes: &[Value], entries: Vec<Value>, opened: usize) -> bool {
  let limits = causes.iter().filter_map(|cause| cause["limit"].as_str());
  let mut stops: Vec<(&str, &str)> = limits.map(|limit| (limit, "companions")).collect();
  let place = usize::from(stops.first().is_some_and(|(limit, _)| *limit == "bytes_read"));
  stops.insert(place, ("retained_data", ""));
  let told = Told {
    kept: vec![of("headers", &cut()), of("companions", &cut())],
    omitted: causes.len().saturating_mul(2),
    entries,
    references: vec![reference(None)],
    opened: Some(opened),
    ..Told::default()
  };
  let mut report = told.report();
  report["completeness"] = stopping(told.completeness(), &stops);
  let streams = causes.iter().enumerate().map(|(index, cause)| {
    let status = json!({ "state": "not_attempted", "reason": cause });
    with(stream(index, "audio"), "header_status", status)
  });
  report["streams"] = streams.collect();
  reads::<MediaReport>(&report)
}

/// The causes of as many headers, each for another limit of a newer version.
fn of_newer_limits(count: usize) -> Vec<Value> {
  let limits = (0..count).map(|number| json!({ "kind": "companion_limited", "limit": format!("limit_{number}") }));
  limits.collect()
}

/// The review's third finding: a header was partly read ahead of a companion that was not found, so another one was
/// opened, whichever of the many that was.
#[test]
fn a_part_of_a_header_was_read_in_one_of_many() {
  for count in [2, 9, 59, 121] {
    let last = count.to_string();
    let mut entries = of_newer_outcomes(count);
    entries[count - 1] = missing(&last);
    for opened in 0..=2 {
      let own = cause("companion_not_found");
      let told = Told {
        kept: vec![at(&last, of_a_header(0, &own)), at(&last, of("companions", &own))],
        entries: entries.clone(),
        headers: [Some(own), None],
        states: [Some("partially_parsed_for_lack_of_bytes"), None],
        opened: Some(opened),
        ..Told::default()
      };
      assert_eq!(is_read(&told), (1..count).contains(&opened), "{count} {opened}");
    }
  }
}

/// Nothing was opened ahead of the first request, so no header that ended there had been read in part, whichever of the
/// many behind it were opened, and whatever became of those that other headers need.
#[test]
fn no_header_was_read_ahead_of_the_first_of_many() {
  for (count, limits) in [(9, 0), (121, 0), (121, 2), (30, 48)] {
    for place in [1, count] {
      let (source, own) = (place.to_string(), cause("companion_not_found"));
      let mut entries = of_newer_outcomes(count);
      entries[place - 1] = missing(&source);
      let mut causes = of_newer_limits(limits);
      causes.insert(0, own.clone());
      let told = Told {
        kept: vec![at(&source, of_a_header(0, &own)), at(&source, of("companions", &own))],
        omitted: limits.saturating_mul(2),
        entries,
        references: vec![reference(None)],
        opened: Some(2),
        ..Told::default()
      };
      let stops: Vec<&str> = causes.iter().filter_map(|cause| cause["limit"].as_str()).collect();
      let stops = stops.into_iter().map(|limit| (limit, "companions"));
      let stops: Vec<(&str, &str)> = [("retained_data", "")].into_iter().chain(stops).collect();
      for state in ["partially_parsed_for_lack_of_bytes", "not_found_within_budget"] {
        let mut report = told.report();
        if limits == 0 {
          report["external_references"] = json!([]);
        }
        report["completeness"] = stopping(told.completeness(), &stops);
        let streams = causes.iter().enumerate().map(|(index, cause)| {
          let state = if index == 0 { state } else { "not_attempted" };
          let status = json!({ "state": state, "reason": cause });
          with(stream(index, "audio"), "header_status", status)
        });
        report["streams"] = streams.collect();
        let is_read = reads::<MediaReport>(&report);
        assert_eq!(is_read, place == count, "{count} {limits} {place} {state}");
      }
    }
  }
}

/// The three answers need distinct requests. A decline can follow an open, but a missing companion and
/// a resolver's refusal for the read limit cannot.
#[test]
fn as_many_requests_gave_none_as_the_headers_need() {
  const COUNT: usize = 80;
  let answers = [
    json!({ "kind": "companion_limited", "limit": "bytes_read" }),
    cause("companion_not_found"),
    cause("companion_declined"),
  ];
  for (opened, expected) in [
    (0, true),
    (COUNT - 3, true),
    (COUNT - 2, true),
    (COUNT - 1, false),
    (COUNT, false),
  ] {
    let entries = of_newer_outcomes(COUNT);
    assert_eq!(reads_beside(&answers, entries, opened), expected, "{opened}");
  }
  // Those that gave a byte gave a companion, and the limits can have refused one.
  let causes = [of_newer_limits(48), answers[1..].to_vec()].concat();
  for (count, expected) in [(0, false), (1, false), (2, true), (3, true)] {
    let read = (1..=8).map(|source: usize| with(newer(&source.to_string()), "bytes_read", json!(1)));
    let others = (9..9 + count).map(|source: usize| newer(&source.to_string()));
    let is_read = reads_beside(&causes, read.chain(others).collect(), 8);
    assert_eq!(is_read, expected, "{count}");
  }
}

/// The review's fourth finding: the reason of a header names the request that gave it, so the companions have it too,
/// beside one for each limit that ended another header.
#[test]
fn the_reasons_that_every_way_needs_are_counted() {
  for count in [2, 8, 20] {
    for (short, expected) in [(0, true), (1, false)] {
      let mut causes = of_newer_limits(count);
      causes.insert(0, cause("companion_not_found"));
      let told = Told {
        kept: vec![at("1", of_a_header(0, &causes[0])), of("companions", &cut())],
        omitted: 2 * count + 1 - short,
        entries: of_newer_outcomes(count + 4),
        references: vec![reference(None)],
        opened: Some(0),
        ..Told::default()
      };
      let mut report = told.report();
      let limits: Vec<&str> = causes.iter().filter_map(|cause| cause["limit"].as_str()).collect();
      let stops = limits.into_iter().map(|limit| (limit, "companions"));
      let stops: Vec<(&str, &str)> = [("retained_data", "")].into_iter().chain(stops).collect();
      report["completeness"] = stopping(told.completeness(), &stops);
      let streams = causes.iter().enumerate().map(|(index, cause)| {
        let status = json!({ "state": "not_attempted", "reason": cause });
        with(stream(index, "audio"), "header_status", status)
      });
      report["streams"] = streams.collect();
      assert_eq!(reads::<MediaReport>(&report), expected, "{count} {short}");
    }
  }
}

/// The companions named a limit behind the tags, though it had stopped them first, so one reason more was counted,
/// beside those of as many headers as there are limits of a newer version.
#[test]
fn the_reasons_that_the_order_needs_are_counted_beside_all_others() {
  let spent = limited("bytes_read");
  for count in [2, 48] {
    let causes = of_newer_limits(count);
    for (ahead, short, expected) in [(false, 0, true), (false, 1, false), (true, 1, true), (true, 2, false)] {
      let own = at("1", of("companions", &spent));
      let of_the_tags = of("tags", &spent);
      let behind = if ahead {
        vec![own, of_the_tags]
      } else {
        vec![of_the_tags, own]
      };
      let told = Told {
        kept: [vec![of("headers", &cut()), at("1", of("companions", &cut()))], behind].concat(),
        omitted: 2 * count + 1 - short,
        entries: std::iter::once(companion_source("1", "opened"))
          .chain(of_newer_outcomes(count + 9).into_iter().skip(1))
          .collect(),
        references: vec![reference(None)],
        opened: Some(1),
        ..Told::default()
      };
      let limits: Vec<&str> = causes.iter().filter_map(|cause| cause["limit"].as_str()).collect();
      let stops = [("bytes_read", "companions"), ("retained_data", "")].into_iter();
      let stops: Vec<(&str, &str)> = stops
        .chain(limits.into_iter().map(|limit| (limit, "companions")))
        .collect();
      let mut report = told.report();
      report["completeness"] = stopping(told.completeness(), &stops);
      let streams = causes.iter().enumerate().map(|(index, cause)| {
        let status = json!({ "state": "not_attempted", "reason": cause });
        with(stream(index, "audio"), "header_status", status)
      });
      report["streams"] = streams.collect();
      assert_eq!(reads::<MediaReport>(&report), expected, "{count} {ahead} {short}");
    }
  }
}

/// The review's fifth finding, of a completeness alone: a header of a stream that nothing tells of ended for the bytes
/// of a companion ahead of the tags, so that companion was requested ahead of them, and it has a reason of its own
/// behind the companions' first and ahead of the next request.
#[test]
fn a_header_that_nothing_tells_of_needs_its_request() {
  let not_found = |source: &str| at(source, of("companions", &cause("companion_not_found")));
  let ended_in = |source: &str| at(source, of("companions", &cut()));
  let behind_the_tags = |limit: &str, first: Value| vec![of("headers", &cut()), of("tags", &limited(limit)), first];
  let ahead = vec![
    of("headers", &cut()),
    not_found("1"),
    of("tags", &limited("bytes_read")),
  ];
  for (limit, omitted, kept, expected) in [
    // The first answer came behind the tags, so nothing was answered ahead of them, and no request went unanswered.
    ("bytes_read", 2, behind_the_tags("bytes_read", not_found("1")), false),
    ("bytes_read", 2, behind_the_tags("bytes_read", not_found("2")), false),
    ("bytes_read", 1, ahead.clone(), true),
    // One that was opened leaves room for the request behind it, whose answer came behind the companions' first reason.
    ("bytes_read", 2, behind_the_tags("bytes_read", ended_in("1")), true),
    ("bytes_read", 2, behind_the_tags("bytes_read", ended_in("2")), true),
    ("bytes_read", 1, behind_the_tags("bytes_read", ended_in("1")), false),
    // The storage refuses a companion before its request.
    (
      "working_memory",
      2,
      behind_the_tags("working_memory", not_found("1")),
      true,
    ),
    (
      "working_memory",
      1,
      behind_the_tags("working_memory", not_found("1")),
      false,
    ),
  ] {
    let told = Told {
      kept,
      omitted,
      ..Told::default()
    };
    let stops = [(limit, "companions"), ("retained_data", "")];
    let completeness = stopping(told.completeness(), &stops);
    assert_eq!(
      reads::<Completeness>(&completeness),
      expected,
      "{omitted} {:?}",
      told.kept
    );
  }
}

/// The fifth and sixth findings together. Before the tags, one request met the byte limit. Its answer came after
/// the first reason of the companions and before the missing companion. The header in an unnamed companion needs
/// another request. It can come after the missing companion only if the header ended later too.
#[test]
fn an_opened_companion_and_a_counted_answer_need_distinct_requests() {
  for own in [cause("damaged_structure"), cut()] {
    let header = with(of("companions", &own), "stream", json!(0));
    for missing in 1..=4 {
      let absent = at(&missing.to_string(), of("companions", &cause("companion_not_found")));
      let first = of("companions", &cut());
      for (reasons, needed) in [
        (vec![first.clone(), absent.clone()], 1),
        (vec![header.clone(), absent.clone()], 2),
        (vec![first.clone(), header.clone(), absent.clone()], 2),
        (vec![first, absent, header.clone()], 1),
      ] {
        let mut kept = vec![of("headers", &cut()), of("tags", &limited("bytes_read"))];
        kept.extend(reasons);
        let told = Told {
          kept,
          omitted: 2,
          ..Told::default()
        };
        let stops = [("bytes_read", "companions"), ("retained_data", "")];
        let completeness = stopping(told.completeness(), &stops);
        assert_eq!(
          reads::<Completeness>(&completeness),
          missing > needed,
          "{:?}",
          told.kept
        );
      }
    }
  }
}

/// The review's sixth finding: a reason of the companions that names a stream is that of a header in one of them, so
/// lookup was on, one was opened ahead of it, and it is not the probed file.
#[test]
fn a_header_in_a_companion_needs_one_that_was_opened() {
  let of_a_stream = |own: &Value| with(of("companions", own), "stream", json!(0));
  let off = of("companions", &cause("companions_not_enabled"));
  let kinds = [
    cause("damaged_structure"),
    cut(),
    limited("retained_data"),
    cause("future_kind"),
  ];
  let alone = |status: &str, own: &Value, reasons: &[Value]| {
    let is_of_a_limit = own["kind"] == "limit_exhausted";
    let stops = is_of_a_limit.then_some(("retained_data", "companions"));
    reads::<Completeness>(&stopping(completeness_of(status, reasons), stops.as_slice()))
  };
  for own in &kinds {
    let is_newer = own["kind"] == "future_kind";
    for status in ["not_enabled", "future_status"] {
      let of_the_file = of("companions", own);
      assert!(alone(status, own, &[off.clone(), of_the_file]), "{status} {own}");
      let is_read = alone(status, own, &[off.clone(), of_a_stream(own)]);
      assert_eq!(is_read, is_newer, "{status} {own}");
    }
    for (source, expected) in [("0", is_newer), ("1", true)] {
      let is_read = alone("cut_short", own, &[at(source, of_a_stream(own))]);
      assert_eq!(is_read, expected, "{source} {own}");
    }
  }
  let not_found = |source: &str| at(source, of("companions", &cause("companion_not_found")));
  let dry = with(newer("1"), "bytes_read", json!(0));
  let [damaged, ended] = [&kinds[0], &kinds[1]].map(of_a_stream);
  for (kept, entries, opened, expected) in [
    (vec![ended.clone()], vec![], 0, false),
    (vec![ended.clone()], vec![newer("1")], 0, false),
    (vec![ended.clone()], vec![newer("1")], 1, true),
    // A structure was read, which gave its bytes.
    (vec![damaged.clone()], vec![newer("1")], 1, true),
    (vec![damaged], vec![dry.clone()], 1, false),
    (vec![ended.clone()], vec![dry], 1, true),
    // The one that was opened was requested once the first had not been found.
    (
      vec![not_found("1"), ended.clone()],
      vec![missing("1"), companion_source("2", "opened")],
      1,
      true,
    ),
    (
      vec![ended.clone(), not_found("1")],
      vec![missing("1"), companion_source("2", "opened")],
      1,
      false,
    ),
  ] {
    let told = Told {
      kept,
      entries,
      opened: Some(opened),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{:?} {:?} {opened}", told.kept, told.entries);
  }
  // Alone, one can have been opened that no reason names, where a number is left for it ahead.
  for (kept, expected) in [
    (vec![ended.clone(), not_found("1")], false),
    (vec![ended.clone(), not_found("2")], true),
    (vec![not_found("1"), ended.clone(), not_found("2")], false),
    (vec![not_found("1"), ended.clone(), not_found("3")], true),
    (vec![not_found("1"), ended], true),
  ] {
    let told = Told {
      kept,
      ..Told::default()
    };
    assert_eq!(reads::<Completeness>(&told.completeness()), expected, "{:?}", told.kept);
  }
}

/// The review's seventh finding: an alias of a newer outcome that gave no byte of its own was damaged, so it was read
/// through the source that it names, and then it failed, or a limit of a newer version stopped it.
#[test]
fn an_alias_was_read_through_its_source_whatever_became_of_it() {
  let bytes = |entry: Value, bytes: u64| with(entry, "bytes_read", json!(bytes));
  let damaged = at("2", of("companions", &cause("damaged_structure")));
  let stopped = json!({ "kind": "companion_limited", "limit": LATER });
  for (first, own, opened, expected) in [(2, 0, 2, true), (0, 1, 2, true), (0, 0, 2, false), (2, 0, 1, false)] {
    let entries = vec![
      bytes(companion_source("1", "opened"), first),
      with(bytes(newer("2"), own), "alias_of", json!("1")),
    ];
    for ending in [cause("source_failed"), stopped.clone()] {
      let told = Told {
        kept: vec![damaged.clone(), at("2", of("companions", &ending))],
        entries: entries.clone(),
        opened: Some(opened),
        ..Told::default()
      };
      let mut report = told.report();
      report["sources"][0] = primary_source();
      report["completeness"] = stopping(
        told.completeness(),
        if ending == stopped {
          &[(LATER, "companions")]
        } else {
          &[]
        },
      );
      let case = format!("{first} {own} {opened} {ending}");
      assert_eq!(reads::<MediaReport>(&report), expected, "{case}");
      if ending == stopped {
        continue;
      }
      let sources = report["sources"].clone();
      let mut error = failure_of("2", sources[2].get("attempted_identity"), &sources);
      error.as_object_mut().unwrap().remove("observations");
      error["record"] = report["completeness"]["record"].clone();
      let mut error = with_partial(error, report);
      error["usage"]["sources_opened"] = json!(opened);
      error["usage"]["bytes_read"] = json!(64);
      assert_eq!(reads::<ErrorRecord>(&error), expected, "{case}");
    }
  }
}
