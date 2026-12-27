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

//! The counters of companion lookup beside the source table (`api.md` sections 6.14 and 6.15; `json-output.md` sections
//! 7.13 and 10), as the maintainer chose at the review of plan revision 287: every request has an entry, so the usage
//! counts as many requests as the table lists companions, and as many sources opened as they opened. As the maintainer
//! chose at the review of revision 288, every source that was opened counts, whatever became of it: an alias, one of a
//! companion that failed after it gave a byte, and one closed again since the working memory could not hold its
//! identity token. A companion that failed and gave none was opened first or not. An error counts what its partial
//! report counts, of which that review read one open beside none.

use cc_media_probe::MediaReport;
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::source::{SourceEntry, SourceOutcome};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::companion_lookup::{completeness_of, reads_or_says};
use crate::fixtures::{
  companion_source, error_record, failed_primary, observing, partial_report, primary_source, report, with,
  with_partial, with_sources, without,
};

/// The entry of a companion for each thing that can have become of its request.
fn entry(identifier: &str, case: &str) -> Value {
  let entry = |outcome: &str| companion_source(identifier, outcome);
  let limited = |limit: &str| {
    let reason = json!({ "kind": "companion_limited", "limit": limit });
    with(entry("limit_reached"), "reason", reason)
  };
  match case {
    "alias" => with(entry("opened"), "alias_of", json!("0")),
    "alias_of_the_first" => with(entry("opened"), "alias_of", json!("1")),
    "newer_alias" => with(entry("future_outcome"), "alias_of", json!("0")),
    "newer_alias_of_the_first" => with(entry("future_outcome"), "alias_of", json!("1")),
    "not_found_newer" | "declined_newer" | "declined_after_open_newer" => {
      let outcome = case.trim_end_matches("_newer");
      with(
        companion_source(identifier, outcome),
        "reason",
        json!({ "kind": "future_kind" }),
      )
    }
    "future_kind" => {
      let reason = json!({ "kind": "future_kind", "limit": "working_memory" });
      with(entry("limit_reached"), "reason", reason)
    }
    "failed_later" => with(entry("failed"), "bytes_read", json!(1)),
    "not_found" => with(entry(case), "reason", json!({ "kind": "companion_not_found" })),
    "declined" | "declined_after_open" => with(entry(case), "reason", json!({ "kind": "companion_declined" })),
    "bytes_read" | "working_memory" | "future_limit" => limited(case),
    _ => entry(case),
  }
}

/// The value whose usage counts that many requests and sources opened, beside the byte that a source gave.
fn counting(mut value: Value, requests: usize, opened: usize) -> Value {
  value["usage"]["bytes_read"] = json!(1);
  value["usage"]["companion_requests"] = json!(requests);
  value["usage"]["sources_opened"] = json!(opened);
  value
}

/// Whether the value reads, where nothing but its counters keeps it from being read.
fn counts<Type: DeserializeOwned>(value: &Value) -> bool {
  let message = "a usage counts other companion requests or sources opened than the source table beside it lists";
  reads_or_says::<Type>(value, message)
}

#[test]
fn the_usage_counts_the_companions_that_the_table_lists() {
  // Each case with the fewest and the most sources that its companions can have opened, which differ only where one
  // failed and gave no byte, or where a newer version says what became of it.
  for (cases, fewest, most) in [
    (&[][..], 0, 0),
    (&["opened"], 1, 1),
    (&["opened", "opened"], 2, 2),
    (&["alias"], 1, 1),
    (&["opened", "alias"], 2, 2),
    (&["failed"], 0, 1),
    (&["failed_later"], 1, 1),
    // One that failed at its opening ended the probe, so one that failed ahead of a request was opened, as the review
    // of revision 293 asked.
    (&["failed", "alias"], 2, 2),
    (&["failed", "not_found"], 1, 1),
    (&["not_found", "failed"], 0, 1),
    (&["future_outcome"], 0, 1),
    (&["working_memory"], 1, 1),
    (&["future_limit"], 0, 1),
    (&["working_memory", "failed"], 1, 2),
    // The two that the review of revision 289 read otherwise: an alias tells that the source it names was open, and
    // what a reason of a newer kind says of its source is not known, whatever limit it names.
    (&["failed", "alias_of_the_first"], 2, 2),
    (&["future_outcome", "alias_of_the_first"], 2, 2),
    (&["future_kind"], 0, 1),
    // One that was not found or declined was not opened, whatever its reason, as the review of revision 291 asked.
    (&["not_found_newer"], 0, 0),
    (&["declined_newer"], 0, 0),
    (&["declined_after_open"], 1, 1),
    (&["declined_after_open_newer"], 1, 1),
    (&["declined", "declined_after_open"], 1, 1),
    (&["bytes_read"], 0, 0),
    (&["not_found", "declined"], 0, 0),
    (&["not_found", "opened"], 1, 1),
    // What an alias of a newer outcome says of the source that it names, only its version knows, as that review asked.
    (&["future_outcome", "newer_alias_of_the_first"], 0, 2),
  ] {
    let entries: Vec<Value> = ["1", "2"]
      .iter()
      .zip(cases)
      .map(|(one, case)| entry(one, case))
      .collect();
    // The companion that failed, or the probed file where none did, is the source of the error.
    let failed = entries.iter().find(|entry| entry["outcome"] == "failed");
    let probed = if failed.is_some() {
      primary_source()
    } else {
      failed_primary()
    };
    let sources: Value = [probed].iter().chain(&entries).cloned().collect();
    let naming = |error: Value| {
      let Some(failed) = failed else { return error };
      let error = with(error, "source_identifier", failed["identifier"].clone());
      with(error, "attempted_identity", failed["attempted_identity"].clone())
    };
    let of_a_request = |entry: &Value| {
      let (source, reason) = (&entry["identifier"], entry.get("reason")?);
      Some(json!({ "part": "companions", "source_identifier": source, "reason": reason }))
    };
    let reasons: Vec<Value> = entries.iter().filter_map(of_a_request).collect();
    let failure = failed.map(|entry| {
      let source = &entry["identifier"];
      json!({ "part": "companions", "source_identifier": source, "reason": { "kind": "source_failed" } })
    });
    let reasons: Vec<Value> = reasons.into_iter().chain(failure).collect();
    let completeness = match (cases, &reasons[..]) {
      ([], _) => completeness_of("not_applicable", &[]),
      (_, []) => completeness_of("complete", &[]),
      _ => completeness_of("cut_short", &reasons),
    };
    let partial = with(report("1.0"), "completeness", completeness.clone());
    let partial = with_sources(partial, sources.clone());
    let observed = observing(with(error_record("1.0"), "format", json!("matroska")), &sources);
    let observed = naming(with(observed, "record", completeness["record"].clone()));
    for (requests, opened) in (0..4).flat_map(|requests| (0..4).map(move |opened| (requests, opened))) {
      let expected = requests == cases.len() && (fewest..=most).contains(&opened);
      let case = format!("{cases:?} {requests} {opened}");
      let counted = |value: &Value| counting(value.clone(), requests, opened);
      assert_eq!(counts::<MediaReport>(&counted(&partial)), expected, "{case}");
      assert_eq!(counts::<ErrorRecord>(&counted(&observed)), expected, "{case}");
      let failed = with_partial(naming(error_record("1.0")), counted(&partial));
      let failed = with(failed, "record", completeness["record"].clone());
      assert_eq!(counts::<ErrorRecord>(&counted(&failed)), expected, "{case}");
    }
  }
}

/// Whether the error reads, where nothing but its usage beside that of its partial report keeps it from being read.
fn follows(error: &Value) -> bool {
  let message = "an error's usage counts less than its partial report, other companions, or fewer bytes than its \
                 sources read";
  reads_or_says::<ErrorRecord>(error, message)
}

/// The review's case, in both directions: the error and its partial report count the sources that one companion opened,
/// which failed and can have been opened or not, so that each count alone fits the table.
#[test]
fn an_error_counts_the_companions_of_its_partial_report() {
  let companion = entry("1", "failed");
  let partial = with_sources(partial_report("1.0"), json!([primary_source(), companion]));
  let failure = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "source_failed" } });
  let short = completeness_of("cut_short", &[failure]);
  let partial = with(partial, "completeness", short.clone());
  let naming = with(error_record("1.0"), "source_identifier", json!("1"));
  let naming = with(naming, "attempted_identity", companion["attempted_identity"].clone());
  let naming = with(naming, "record", short["record"].clone());
  for (reported, opened) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
    let failed = with_partial(naming.clone(), counting(partial.clone(), 1, reported));
    let failed = counting(failed, 1, opened);
    for kind in ["source_failed", "future_kind"] {
      let failed = with(failed.clone(), "kind", json!(kind));
      assert_eq!(follows(&failed), reported == opened, "{kind} {reported} {opened}");
    }
  }
}

/// No counter ever falls, so none of an error's is below that of the report which the probe had built by then.
#[test]
fn no_counter_of_an_error_is_below_that_of_its_partial_report() {
  for counter in [
    "bytes_read",
    "peak_working_memory",
    "retained_data",
    "retained_payloads",
    "decompressed_output",
    "work_units",
  ] {
    let mut partial = partial_report("1.0");
    partial["usage"][counter] = json!(5);
    for (counted, expected) in [(0, false), (4, false), (5, true), (6, true)] {
      let mut failed = with_partial(error_record("1.0"), partial.clone());
      failed["usage"][counter] = json!(counted);
      assert_eq!(follows(&failed), expected, "{counter} {counted}");
    }
  }
}

/// A companion that was not opened gave no bytes, and neither did a source that was closed again before it was read.
/// What a newer version says of one, only that version knows.
#[test]
fn a_source_that_was_not_read_gave_no_bytes() {
  let message = "a source that was not opened, or was closed again at once, has bytes read";
  for (case, was_read) in [
    ("opened", true),
    ("failed", true),
    ("future_outcome", true),
    ("future_limit", true),
    ("alias", false),
    ("newer_alias", true),
    ("future_kind", true),
    ("not_found", false),
    ("not_found_newer", false),
    ("declined", false),
    ("declined_newer", false),
    ("declined_after_open", false),
    ("bytes_read", false),
    ("working_memory", false),
  ] {
    for (bytes, expected) in [(0, true), (1, was_read)] {
      let entry = with(entry("1", case), "bytes_read", json!(bytes));
      assert_eq!(
        reads_or_says::<SourceEntry>(&entry, message),
        expected,
        "{case} {bytes}"
      );
    }
  }
}

/// The built-in resolver closed the file before reading or comparing identities.
#[test]
fn a_decline_after_opening_keeps_its_reason_and_zero_bytes() {
  let mut source = entry("1", "declined_after_open");
  source["reason"]["detail"] = json!("the path changed");
  let parsed: SourceEntry = serde_json::from_value(source.clone()).unwrap();
  assert_eq!(parsed.outcome(), &SourceOutcome::DeclinedAfterOpen);
  assert_eq!(parsed.bytes_read(), Some(0));
  assert_eq!(serde_json::to_value(parsed).unwrap(), source);
  for invalid in [
    without(source.clone(), "bytes_read"),
    without(source.clone(), "reason"),
    with(source.clone(), "reason", json!({ "kind": "companion_not_found" })),
    with(source.clone(), "alias_of", json!("0")),
    with(source.clone(), "role", json!("primary")),
  ] {
    assert!(
      serde_json::from_value::<SourceEntry>(invalid.clone()).is_err(),
      "{invalid}"
    );
  }
}

/// A probe that requested a companion holds a table that lists it, so an error without one counts none. Where a kind of
/// a newer version holds its table, only that version knows.
#[test]
fn an_error_without_a_table_counts_no_companion() {
  let ran = with(error_record("1.0"), "format", json!("matroska"));
  let newer = with(ran.clone(), "kind", json!("future_kind"));
  for (requests, opened) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
    let known = counting(ran.clone(), requests, opened);
    assert_eq!(
      counts::<ErrorRecord>(&known),
      requests + opened == 0,
      "{requests} {opened}"
    );
    assert!(counts::<ErrorRecord>(&counting(newer.clone(), requests, opened)));
  }
}
