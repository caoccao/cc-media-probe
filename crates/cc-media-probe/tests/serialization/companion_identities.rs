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

//! The identity of a companion (`api.md` sections 6.12, 6.15 and 13; `json-output.md` sections 7.11, 7.14 and 10), as
//! the review of plan revision 285 asked, which read an expected companion of an identifier without a name, and one of
//! an empty name without an identifier: an identifier and the name built from it, neither of them empty, for a request
//! and for a companion that one could ask for, and neither of the two where no name could be built. What else a name
//! may hold is the writer's rule, as the maintainer chose at that review. And a reason of a companion that was never
//! requested names no source, nor does a companion that was not read give the companions a reason of one stream.
//!
//! The review of plan revision 286 read more of them that no probe gives: an error whose identity is not that of the
//! source that it names, and a companion's reason that names the primary input.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::PartReason;
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::model::ExternalReference;
use cc_media_probe::source::{AttemptedIdentity, SourceEntry};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::companion_lookup::{completeness_of, refused};
use crate::fixtures::{
  companion_source, error_record, failed_primary, failure_of, partial_report, primary_source, with, with_partial,
  with_sources, without,
};
use crate::later_formats::{self, report_of};

fn reads<Type: DeserializeOwned>(value: &Value) -> bool {
  serde_json::from_value::<Type>(value.clone()).is_ok()
}

/// Each pair of an identifier and a name of which each is absent, empty or given, under those members, and whether the
/// pair is whole.
fn pairs(members: [&str; 2]) -> Vec<(Value, bool)> {
  let texts = [None, Some(""), Some("movie")];
  let mut pairs = Vec::new();
  for identifier in texts {
    for name in texts {
      let mut pair = json!({});
      for (member, text) in members.iter().zip([identifier, name]) {
        if let Some(text) = text {
          pair[*member] = json!(text);
        }
      }
      pairs.push((pair, identifier == Some("movie") && name == Some("movie")));
    }
  }
  pairs
}

#[test]
fn an_expected_companion_has_its_identifier_and_its_name_or_neither() {
  for (pair, whole) in pairs(["identifier", "location"]) {
    let nameless = pair == json!({});
    let companion = with(pair.clone(), "kind", json!("expected_companion"));
    assert_eq!(reads::<ExternalReference>(&companion), whole || nameless, "{pair}");
    // A reference of another kind is as its file wrote it, and one of a newer kind as its version did.
    for kind in ["linked_segment", "future_kind"] {
      assert!(
        reads::<ExternalReference>(&with(pair.clone(), "kind", json!(kind))),
        "{kind} {pair}"
      );
    }
  }
}

/// The review's two reports: the title set of a companion without a name that has an identifier, and that of a refused
/// one whose name is empty.
#[test]
fn a_report_with_half_an_identity_is_refused() {
  let nameless = json!({ "kind": "companion_name_unavailable" });
  let refused = json!({ "kind": "companion_limited", "limit": "sources_opened" });
  for (cause, member, text) in [(nameless, "identifier", "01_1"), (refused, "location", "")] {
    let mut report = later_formats::title_set("not_attempted", "cut_short", &cause, None);
    if let Some(limit) = cause.get("limit") {
      report["completeness"]["record"]["exhausted"] = json!([limit]);
      report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
    }
    assert!(later_formats::reads(&report), "{cause}");
    let reference = json!({ "kind": "expected_companion", member: text });
    report["external_references"] = json!([reference]);
    assert!(!later_formats::reads(&report), "{cause}");
  }
}

#[test]
fn a_request_asked_for_an_identifier_and_a_name() {
  for (pair, whole) in pairs(["identifier", "requested_name"]) {
    assert_eq!(reads::<AttemptedIdentity>(&pair), whole, "{pair}");
    let entry = with(companion_source("1", "opened"), "attempted_identity", pair.clone());
    assert_eq!(reads::<SourceEntry>(&entry), whole, "{pair}");
  }
}

/// The review's cases: the identity of an error is what the request of the source that it names asked for, as that
/// source's entry keeps it, and none beside the primary input, which nothing requested.
#[test]
fn an_error_has_the_identity_of_the_source_that_it_names() {
  let [own, other] = ["1", "2"].map(|source| companion_source(source, "opened")["attempted_identity"].clone());
  // The source that the error names failed, and no other did.
  let sources_of = |concerned: &str| {
    let of_a_companion = |source| companion_source(source, if source == concerned { "failed" } else { "opened" });
    let primary = if concerned == "0" {
      failed_primary()
    } else {
      primary_source()
    };
    json!([primary, of_a_companion("1"), of_a_companion("2")])
  };
  let renamed = with(own.clone(), "requested_name", json!("MOVIE_1.IDX"));
  let retold = with(own.clone(), "identifier", json!("movie"));
  for (concerned, identity, expected) in [
    ("0", None, true),
    ("0", Some(&own), false),
    ("1", Some(&own), true),
    ("1", None, false),
    ("1", Some(&other), false),
    ("1", Some(&renamed), false),
    ("1", Some(&retold), false),
    ("2", Some(&other), true),
  ] {
    let sources = sources_of(concerned);
    let failure = failure_of(concerned, identity, &sources);
    assert_eq!(reads::<ErrorRecord>(&failure), expected, "{concerned} {identity:?}");
    // The identity says the same whatever the kind of the error, and where its partial report holds the table.
    let newer = with(failure, "kind", json!("future_kind"));
    assert_eq!(reads::<ErrorRecord>(&newer), expected, "{concerned} {identity:?}");
    let mut partial = with_sources(partial_report("1.0"), sources.clone());
    let cause = json!({ "part": "tags", "source_identifier": concerned, "reason": { "kind": "source_failed" } });
    partial["completeness"]["tags"] = json!("incomplete");
    partial["completeness"]["companions"] = json!("complete");
    let partial = later_formats::short_of(partial, &[cause]);
    let mut reported = with_partial(error_record("1.0"), partial);
    reported["record"] = reported["partial_report"]["completeness"]["record"].clone();
    reported["source_identifier"] = json!(concerned);
    if let Some(identity) = identity {
      reported["attempted_identity"] = identity.clone();
    }
    assert_eq!(reads::<ErrorRecord>(&reported), expected, "{concerned} {identity:?}");
  }
  // Without a table only the primary input can be named, and an error that names no source has no identity.
  let unopened = error_record("1.0");
  assert!(reads::<ErrorRecord>(&unopened));
  assert!(!reads::<ErrorRecord>(&with(
    unopened.clone(),
    "attempted_identity",
    own.clone()
  )));
  let unnamed = with(without(unopened, "source_identifier"), "kind", json!("future_kind"));
  assert!(reads::<ErrorRecord>(&unnamed));
  assert!(!reads::<ErrorRecord>(&with(unnamed, "attempted_identity", own)));
}

/// A companion's entry says what was requested, whatever became of the request, and nothing requested the primary
/// input.
#[test]
fn an_entry_has_an_identity_exactly_where_it_was_requested() {
  for outcome in ["opened", "failed", "future_outcome"] {
    let entry = companion_source("1", outcome);
    assert!(reads::<SourceEntry>(&entry), "{outcome}");
    assert!(
      !reads::<SourceEntry>(&without(entry, "attempted_identity")),
      "{outcome}"
    );
  }
  assert!(reads::<SourceEntry>(&primary_source()));
  let identity = companion_source("1", "opened")["attempted_identity"].clone();
  assert!(!reads::<SourceEntry>(&with(
    primary_source(),
    "attempted_identity",
    identity
  )));
}

/// The case of the review of revision 285: the source of a reason that no request gave, which let its report pass
/// without a reference. And that of the review of revision 286: the primary input as the source of a request's reason.
#[test]
fn a_reason_names_a_source_only_where_a_request_was_made() {
  let of_the_companions = |cause: &Value| json!({ "part": "companions", "reason": cause });
  let of_the_headers = |cause: &Value| json!({ "part": "headers", "stream": 0, "reason": cause });
  let limited = json!({ "kind": "companion_limited", "limit": "sources_opened" });
  for (cause, without_a_request, after_one) in [
    (json!({ "kind": "companions_not_enabled" }), true, false),
    (json!({ "kind": "companion_name_unavailable" }), true, false),
    (json!({ "kind": "companion_not_found" }), false, true),
    (json!({ "kind": "companion_declined" }), false, true),
    (limited, true, true),
  ] {
    for reason in [of_the_companions(&cause), of_the_headers(&cause)] {
      assert_eq!(reads::<PartReason>(&reason), without_a_request, "{reason}");
      let naming = |source: &str| with(reason.clone(), "source_identifier", json!(source));
      assert_eq!(reads::<PartReason>(&naming("1")), after_one, "{reason}");
      assert!(!reads::<PartReason>(&naming("0")), "{reason}");
    }
    // One reason stands for the companion, however many streams have a header in it.
    let mut of_a_stream = with(of_the_companions(&cause), "stream", json!(0));
    assert!(!reads::<PartReason>(&of_a_stream), "{of_a_stream}");
    of_a_stream["source_identifier"] = json!("1");
    assert!(!reads::<PartReason>(&of_a_stream), "{of_a_stream}");
  }
  // One that was opened, and whose bytes ended inside a stream's header, names both.
  let cut = with(
    of_the_companions(&json!({ "kind": "truncated_input" })),
    "stream",
    json!(0),
  );
  assert!(reads::<PartReason>(&with(cut, "source_identifier", json!("1"))));
}

/// The review of plan revision 295: two requests, each for a role of its own, asked for one companion, and a limit
/// refused it between them. The second can have asked for it after that, wherever the table lists its entry.
#[test]
fn a_reference_is_that_of_the_last_request_wherever_the_table_lists_it() {
  let first = companion_source("1", "opened");
  let second = with(first.clone(), "identifier", json!("2"));
  let second = with(second, "role", json!("future_role"));
  let asked = &first["attempted_identity"];
  let reference = json!({
    "kind": "expected_companion", "identifier": asked["identifier"], "location": asked["requested_name"],
  });
  let read_out_of =
    |source: &str| json!({ "part": "tags", "source_identifier": source, "reason": { "kind": "truncated_input" } });
  for (source, expected) in [("1", true), ("2", false)] {
    let mut report = report_of("dvd_video");
    report["completeness"] = completeness_of("cut_short", &[refused("working_memory")]);
    let completeness = &mut report["completeness"];
    completeness["tags"] = json!("incomplete");
    completeness["reasons"] = json!([read_out_of(source), refused("working_memory")]);
    completeness["record"]["first_reasons"] = completeness["reasons"].clone();
    report["external_references"] = json!([reference]);
    for entries in [[&first, &second], [&second, &first]] {
      let report = with_sources(report.clone(), json!([primary_source(), entries[0], entries[1]]));
      assert_eq!(reads::<MediaReport>(&report), expected, "{source} {entries:?}");
    }
  }
}
