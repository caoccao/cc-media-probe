/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! counts as many requests as the table lists companions, and as many sources opened as they can have opened. The
//! opened ones that are no alias were, and those that a resolver found can have been: an alias, a companion that failed
//! and one whose identity token the working memory could not hold.

use cc_media_probe::MediaReport;
use cc_media_probe::error::ErrorRecord;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::companion_lookup::{completeness_of, reads_or_says};
use crate::fixtures::{
  companion_source, error_record, failed_primary, observing, report, with, with_partial, with_sources,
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
    "not_found" => with(entry(case), "reason", json!({ "kind": "companion_not_found" })),
    "declined" => with(entry(case), "reason", json!({ "kind": "companion_declined" })),
    "bytes_read" | "working_memory" | "future_limit" => limited(case),
    _ => entry(case),
  }
}

/// The value whose usage counts that many requests and sources opened.
fn counting(mut value: Value, requests: usize, opened: usize) -> Value {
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
  // Each case with the fewest and the most sources that its companions can have opened.
  for (cases, fewest, most) in [
    (&[][..], 0, 0),
    (&["opened"], 1, 1),
    (&["opened", "opened"], 2, 2),
    (&["alias"], 0, 1),
    (&["opened", "alias"], 1, 2),
    (&["failed"], 0, 1),
    (&["future_outcome"], 0, 1),
    (&["working_memory"], 0, 1),
    (&["future_limit"], 0, 1),
    (&["bytes_read"], 0, 0),
    (&["not_found", "declined"], 0, 0),
    (&["not_found", "opened"], 1, 1),
  ] {
    let entries: Vec<Value> = ["1", "2"]
      .iter()
      .zip(cases)
      .map(|(one, case)| entry(one, case))
      .collect();
    let sources: Value = [failed_primary()].iter().chain(&entries).cloned().collect();
    let of_a_request = |entry: &Value| {
      let (source, reason) = (&entry["identifier"], entry.get("reason")?);
      Some(json!({ "part": "companions", "source_identifier": source, "reason": reason }))
    };
    let reasons: Vec<Value> = entries.iter().filter_map(of_a_request).collect();
    let completeness = match (cases, &reasons[..]) {
      ([], _) => completeness_of("not_applicable", &[]),
      (_, []) => completeness_of("complete", &[]),
      _ => completeness_of("cut_short", &reasons),
    };
    let partial = with(report("1.0"), "completeness", completeness.clone());
    let partial = with_sources(partial, sources.clone());
    let observed = observing(with(error_record("1.0"), "format", json!("matroska")), &sources);
    let observed = with(observed, "record", completeness["record"].clone());
    let failed = with_partial(error_record("1.0"), counting(partial.clone(), cases.len(), fewest));
    let failed = with(failed, "record", completeness["record"].clone());
    for (requests, opened) in (0..4).flat_map(|requests| (0..4).map(move |opened| (requests, opened))) {
      let expected = requests == cases.len() && (fewest..=most).contains(&opened);
      let case = format!("{cases:?} {requests} {opened}");
      let counted = |value: &Value| counting(value.clone(), requests, opened);
      assert_eq!(counts::<MediaReport>(&counted(&partial)), expected, "{case}");
      assert_eq!(counts::<ErrorRecord>(&counted(&observed)), expected, "{case}");
      assert_eq!(counts::<ErrorRecord>(&counted(&failed)), expected, "{case}");
    }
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
