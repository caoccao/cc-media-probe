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

//! What a report needs of the sources that were opened and of the limits that stopped its companions, beside every
//! other way in which it can have come (`api.md` sections 5.3 to 5.5 and 6.12; `json-output.md` sections 7.2 and 7.14),
//! as the review of plan revision 299 asked. Each of its cases stands beside those that differ from it in one thing:
//!
//! - **A byte came from a source that was opened,** one that an alias gave through the source which it names too, and a
//!   header was read in a companion that was opened, though its failure names no source.
//! - **A limit of a newer version** is held to what this version knows of a refusal: it has a reason of its own, in
//!   whatever order the record lists the limits, and a reference that no earlier request had asked for.
//! - **The header of a stream that nothing tells of** ended for a companion that its limit can have stopped, behind the
//!   request for that one.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{Completeness, LimitRecord};
use cc_media_probe::error::ErrorRecord;
use serde_json::{Value, json};

use crate::companion_courses::{Told, cut, limited, of, read_out_of, reference};
use crate::companion_endings::{at, cause, is_read, newer};
use crate::companion_lookup::{completeness_of, reads, refused};
use crate::companion_needs::{is_read_with, stopping};
use crate::fixtures::{companion_source, failed_primary, failure_of, primary_source, stream, with, with_partial};

/// Two limits of a newer version.
const LATER: [&str; 2] = ["future_limit", "other_limit"];

/// The entry of that request, which that limit ended.
fn ended_by(source: &str, limit: &str) -> Value {
  with(
    companion_source(source, "limit_reached"),
    "reason",
    json!({ "kind": "companion_limited", "limit": limit }),
  )
}

/// The review's first finding: as many streams as limits of a newer version, each of whose headers ended for another of
/// them, beside entries of a newer outcome, any of which can have given each answer. There are more ways of it than can
/// be made at once, and the first one explains the report.
#[test]
fn a_report_of_many_limits_is_read_by_one_way_after_another() {
  const COUNT: usize = 48;
  let limits: Vec<String> = (0..COUNT).map(|number| format!("limit_{number}")).collect();
  let stops: Vec<(&str, &str)> = std::iter::once(("retained_data", ""))
    .chain(limits.iter().map(|limit| (limit.as_str(), "companions")))
    .collect();
  let told = Told {
    kept: vec![of("headers", &cut()), of("companions", &cut())],
    omitted: 2 * COUNT,
    entries: (1..=9).map(|source: u64| newer(&source.to_string())).collect(),
    references: vec![reference(None)],
    opened: Some(0),
    ..Told::default()
  };
  for (omitted, expected) in [(2 * COUNT, true), (2 * COUNT - 1, false)] {
    let mut report = told.report();
    report["completeness"] = stopping(told.completeness(), &stops);
    report["completeness"]["record"]["omitted_reasons"] = json!(omitted.to_string());
    report["streams"] = limits
      .iter()
      .enumerate()
      .map(|(index, limit)| {
        let reason = json!({ "kind": "companion_limited", "limit": limit });
        let status = json!({ "state": "not_attempted", "reason": reason });
        with(stream(index, "audio"), "header_status", status)
      })
      .collect();
    assert_eq!(reads::<MediaReport>(&report), expected, "{omitted}");
  }
}

/// The review's second finding: one limit of a newer version ended a request, and the other refused a companion that no
/// entry requested, each with a reason of its own that was counted. The record lists them in either order.
#[test]
fn two_limits_of_a_newer_version_stand_in_either_order() {
  let [first, second] = LATER;
  for limits in [[first, second], [second, first]] {
    for ended in LATER {
      for (omitted, is_listed, expected) in [(2, true, true), (1, true, false), (2, false, true), (1, false, false)] {
        let told = Told {
          kept: vec![at("1", of("companions", &cut()))],
          omitted,
          entries: vec![companion_source("1", "opened"), ended_by("2", ended)],
          references: is_listed.then(|| reference(None)).into_iter().collect(),
          opened: Some(1),
          ..Told::default()
        };
        let [one, other] = limits.map(|limit| (limit, "companions"));
        let is_read = is_read_with(&told, &[("retained_data", ""), one, other]);
        assert_eq!(is_read, expected, "{limits:?} {ended} {omitted} {is_listed}");
      }
    }
  }
}

/// The review's third finding: a failure of the companions that names a stream is that of a header which was read in
/// the companion that failed, though it does not name that one, in a report and in what an error holds.
#[test]
fn a_failure_of_a_header_came_behind_the_opening_whatever_it_names() {
  let own = of("companions", &cause("source_failed"));
  let of_a_stream = with(own.clone(), "stream", json!(0));
  let sources = json!([primary_source(), companion_source("1", "failed")]);
  for (opened, more, expected) in [
    (0, None, true),
    (0, Some(&of_a_stream), false),
    (1, Some(&of_a_stream), true),
  ] {
    let told = Told {
      kept: std::iter::once(at("1", own.clone())).chain(more.cloned()).collect(),
      entries: vec![companion_source("1", "failed")],
      opened: Some(opened),
      ..Told::default()
    };
    let mut report = told.report();
    report["sources"] = sources.clone();
    assert_eq!(reads::<MediaReport>(&report), expected, "{opened} {more:?}");
    let identity = sources[1].get("attempted_identity");
    let mut error = failure_of("1", identity, &sources);
    error.as_object_mut().unwrap().remove("observations");
    error["record"] = report["completeness"]["record"].clone();
    let mut error = with_partial(error, report);
    error["usage"]["sources_opened"] = json!(opened);
    error["usage"]["bytes_read"] = json!(64);
    assert_eq!(reads::<ErrorRecord>(&error), expected, "{opened} {more:?}");
  }
  // The probed file is no companion, so no header of one was read in it.
  for (failed, expected) in [("0", false), ("1", true)] {
    let told = Told {
      kept: vec![at(failed, of("tags", &cause("source_failed"))), of_a_stream.clone()],
      ..Told::default()
    };
    assert_eq!(reads::<Completeness>(&told.completeness()), expected, "{failed}");
  }
}

/// The review's fourth finding: an alias of a newer outcome that gave no byte of its own was read through the source
/// that it names, so that one was opened too.
#[test]
fn an_alias_was_read_through_a_source_that_was_opened() {
  let damaged = at("2", of("companions", &cause("damaged_structure")));
  let ended = at("2", of("companions", &cut()));
  for (own, first, opened, reason, expected) in [
    (Some(0), None, 1, &damaged, false),
    (Some(0), None, 2, &damaged, true),
    // It can have given a byte itself, or none was needed.
    (None, None, 1, &damaged, true),
    (Some(1), None, 1, &damaged, true),
    (Some(0), None, 1, &ended, true),
    // The other one gave none either.
    (Some(0), Some(0), 2, &damaged, false),
    (None, Some(0), 1, &damaged, true),
  ] {
    let with_bytes = |entry: Value, bytes: Option<u64>| match bytes {
      Some(bytes) => with(entry, "bytes_read", json!(bytes)),
      None => entry,
    };
    let told = Told {
      kept: vec![reason.clone()],
      entries: vec![
        with_bytes(newer("1"), first),
        with_bytes(with(newer("2"), "alias_of", json!("1")), own),
      ],
      opened: Some(opened),
      ..Told::default()
    };
    assert_eq!(is_read(&told), expected, "{own:?} {first:?} {opened} {reason}");
  }
}

/// The review's fifth and sixth findings, where a completeness alone leaves open whether the header of another stream
/// said ahead of the companions that a limit had stopped them. The limit is one that can stop a companion, and the
/// header stands behind the request that the limit answered.
#[test]
fn a_header_that_nothing_tells_of_ended_for_a_companion_that_was_met() {
  let answered = |source: &str, limit: &str| {
    let own = json!({ "kind": "companion_limited", "limit": limit });
    at(source, of("companions", &own))
  };
  let missing = at("1", of("companions", &cause("companion_not_found")));
  let ahead = |limit: &str| vec![of("headers", &cut()), of("tags", &limited(limit))];
  for (limit, behind, omitted, expected) in [
    ("work_units", vec![of("companions", &cut())], 2, false),
    ("nesting_depth", vec![of("companions", &cut())], 2, false),
    ("decompressed_output", vec![of("companions", &cut())], 2, false),
    ("bytes_read", vec![of("companions", &cut())], 1, false),
    ("bytes_read", vec![of("companions", &cut())], 2, true),
    // The header was that of the only request, or of one behind another that had not been answered.
    ("bytes_read", vec![answered("1", "bytes_read")], 1, true),
    (
      "bytes_read",
      vec![missing.clone(), answered("2", "bytes_read")],
      1,
      false,
    ),
    (
      "bytes_read",
      vec![of("companions", &cut()), answered("2", "bytes_read")],
      1,
      true,
    ),
    // A reason more of the companions leaves room for a companion that nothing else tells of.
    (
      "working_memory",
      vec![missing.clone(), answered("2", "working_memory")],
      1,
      false,
    ),
    (
      "working_memory",
      vec![missing, answered("2", "working_memory")],
      2,
      true,
    ),
  ] {
    let told = Told {
      kept: [ahead(limit), behind].concat(),
      omitted,
      ..Told::default()
    };
    let mut stops = vec![(limit, "companions"), ("retained_data", "")];
    if !["bytes_read", "working_memory"].contains(&limit) {
      stops.reverse();
    }
    let completeness = stopping(told.completeness(), &stops);
    assert_eq!(
      reads::<Completeness>(&completeness),
      expected,
      "{limit} {omitted} {:?}",
      told.kept
    );
  }
}

/// The review's seventh finding: lookup that was off requested nothing, so no reason names a companion beside one that
/// says so, whatever the status of the companions, in a completeness, in its record and in an error.
#[test]
fn no_companion_is_named_beside_lookup_that_was_off() {
  let off = of("companions", &cause("companions_not_enabled"));
  for status in ["not_enabled", "future_status"] {
    for (source, kind, expected) in [
      ("0", "truncated_input", true),
      ("1", "truncated_input", false),
      ("1", "future_kind", true),
    ] {
      let own = at(source, of("tags", &cause(kind)));
      let mut completeness = completeness_of(status, &[own.clone(), off.clone()]);
      completeness["tags"] = json!("incomplete");
      completeness["record"]["first_reasons"] = json!([own, off]);
      let record = completeness["record"].clone();
      assert_eq!(
        reads::<Completeness>(&completeness),
        expected,
        "{status} {source} {kind}"
      );
      assert_eq!(reads::<LimitRecord>(&record), expected, "{source} {kind}");
      let sources = json!([failed_primary(), companion_source("1", "opened")]);
      let mut error = failure_of("0", None, &sources);
      error["format"] = json!("dvd_video");
      error["record"] = record;
      // Its source table holds the request.
      assert!(!reads::<ErrorRecord>(&error), "{source} {kind}");
    }
  }
}

/// The review's eighth finding: a companion that a limit of a newer version refused has a reference that no request
/// ahead of the refusal had asked for, as for any other limit that can have room again (`api.md` section 6.12).
#[test]
fn a_refusal_by_a_newer_limit_has_its_reference() {
  let entry = |source: &str| companion_source(source, "opened");
  for limit in [LATER[0], "working_memory"] {
    let stops = if limit == LATER[0] {
      vec![("retained_data", ""), (limit, "companions")]
    } else {
      vec![(limit, "companions"), ("retained_data", "")]
    };
    for (kept, entries, references, expected) in [
      (
        vec![read_out_of("1"), refused(limit)],
        vec![entry("1")],
        vec![reference(Some(&entry("1")))],
        false,
      ),
      (
        vec![refused(limit), read_out_of("1")],
        vec![entry("1")],
        vec![reference(Some(&entry("1")))],
        true,
      ),
      (
        vec![read_out_of("1"), refused(limit)],
        vec![entry("1")],
        vec![reference(Some(&entry("1"))), reference(None)],
        true,
      ),
      (
        vec![read_out_of("1"), refused(limit)],
        vec![entry("1"), entry("2")],
        vec![reference(Some(&entry("2")))],
        true,
      ),
      (
        vec![read_out_of("2"), refused(limit)],
        vec![entry("1"), entry("2")],
        vec![reference(Some(&entry("1"))), reference(Some(&entry("2")))],
        false,
      ),
    ] {
      let told = Told {
        opened: Some(entries.len()),
        kept,
        entries,
        references,
        ..Told::default()
      };
      assert_eq!(is_read_with(&told, &stops), expected, "{limit} {:?}", told.kept);
    }
  }
}
