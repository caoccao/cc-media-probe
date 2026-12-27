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

//! What a report says of missing streams (`api.md` section 5.3), asked as the example of `DiscoveryStatus` asks it,
//! so that the example answers each case as the specification does. The review of plan revision 280 read a discovery
//! status of a newer version without a reason, of which the example had said that no stream is missing. That of
//! revision 281 read three more: a declaration that was not kept, a stream limit that stopped discovery and a program
//! whose map was never found, each beside a reason of one stream alone. Reading refuses them now, so that the reasons
//! alone answer the question, and so it does the two that the review of revision 282 read, in which the stream limit's
//! only reason was one of a newer kind of one stream, or the limit was paired with a part of a newer version beside
//! complete discovery. The stream limit is exhausted by refusing a declaration alone, so one is always counted beside
//! it, which the review of revision 283 read as none. What the first frame of a DV stream says of its audio stands in
//! `dv_frames.rs`.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{Completeness, DiscoveryStatus, LimitRecord, Part, PartReason, ReasonKind};
use serde_json::{Value, json};

use crate::fixtures::{report, stream, with};

/// The example of `DiscoveryStatus`.
fn streams_may_be_missing(completeness: &Completeness) -> bool {
  match completeness.discovery() {
    DiscoveryStatus::Complete => false,
    DiscoveryStatus::Incomplete => {
      completeness.record().omitted_reasons() > 0
        || completeness
          .reasons()
          .iter()
          .any(|reason| matches!(reason.part(), Part::Discovery) && reason.stream().is_none())
    }
    _ => true,
  }
}

/// A reason of discovery of that kind, which names the first stream where it is of one.
pub(crate) fn reason(of_a_stream: bool, cause: &Value) -> Value {
  if of_a_stream {
    json!({ "part": "discovery", "stream": 0, "reason": cause })
  } else {
    json!({ "part": "discovery", "reason": cause })
  }
}

pub(crate) fn exhausted(limit: &str) -> Value {
  json!({ "kind": "limit_exhausted", "limit": limit })
}

/// A report of one stream whose discovery has that status and those reasons, the first of them in the record.
pub(crate) fn discovered(status: &str, reasons: &[Value]) -> Value {
  let mut report = report("1.0");
  report["streams"] = json!([stream(0, "video")]);
  report["completeness"]["discovery"] = json!(status);
  report["completeness"]["reasons"] = json!(reasons);
  report["completeness"]["record"]["first_reasons"] = reasons.first().into_iter().cloned().collect();
  report
}

/// The report whose discovery that limit stopped first, with the declaration that the stream limit refuses.
pub(crate) fn stopped(mut report: Value, limit: &str) -> Value {
  let record = &mut report["completeness"]["record"];
  record["exhausted"] = json!([limit]);
  record["first_stopped"] = json!([{ "limit": limit, "part": "discovery" }]);
  if limit == "streams" {
    record["omitted_declarations"] = json!("1");
  }
  report
}

/// The report with one of what `omitted` counts not kept.
pub(crate) fn omitting(mut report: Value, omitted: &str) -> Value {
  report["completeness"]["record"][omitted] = json!("1");
  report
}

/// The report whose retained data was full, with one of what `omitted` counts not kept.
fn full(report: Value, omitted: &str) -> Value {
  omitting(stopped(report, "retained_data"), omitted)
}

/// The report with a program whose map has that state.
fn with_program(report: Value, map_state: &str) -> Value {
  let program = json!({ "program_identifier": "1", "streams": [], "map_state": map_state });
  with(report, "programs", json!([program]))
}

/// What the example answers for the report, where it reads.
pub(crate) fn answer(report: &Value) -> Result<bool, String> {
  serde_json::from_value::<MediaReport>(report.clone())
    .map(|read| streams_may_be_missing(read.completeness()))
    .map_err(|error| error.to_string())
}

#[test]
fn a_reason_without_a_stream_or_a_newer_status_says_that_streams_may_be_missing() {
  let cut = json!({ "kind": "truncated_input" });
  let refused = exhausted("retained_data");
  let mut reason_not_kept = full(discovered("incomplete", &[reason(true, &refused)]), "omitted_reasons");
  reason_not_kept["completeness"]["reasons"] = json!([]);
  for (case, report, expected) in [
    ("every stream was found", discovered("complete", &[]), false),
    (
      "a protection that was cut short",
      discovered("incomplete", &[reason(true, &cut)]),
      false,
    ),
    (
      "a reference of the stream that was not kept",
      full(
        discovered("incomplete", &[reason(true, &refused)]),
        "omitted_references",
      ),
      false,
    ),
    (
      "a part of the input that was not examined",
      discovered("incomplete", &[reason(false, &cut)]),
      true,
    ),
    (
      "a cut inside a declaration with more to come",
      discovered("incomplete", &[reason(true, &cut), reason(false, &cut)]),
      true,
    ),
    ("a reason that was not kept", reason_not_kept, true),
    ("a newer status without a reason", discovered("partial", &[]), true),
    (
      "a newer status with a reason of a stream",
      discovered("partial", &[reason(true, &cut)]),
      true,
    ),
  ] {
    assert_eq!(answer(&report), Ok(expected), "{case}");
  }
}

/// The review's cases: what says that streams are missing, beside a reason of one stream alone, is refused, whatever
/// the status, and reads beside a reason without a stream or beside one that was counted as omitted.
#[test]
fn what_leaves_streams_out_has_a_reason_that_names_no_stream() {
  let refused = exhausted("retained_data");
  let of_the_stream = || reason(true, &refused);
  for (case, lacking) in [
    (
      "a declaration that was not kept",
      &(|report| omitting(report, "omitted_declarations")) as &dyn Fn(Value) -> Value,
    ),
    ("a program without its map", &|report| with_program(report, "not_found")),
    ("a program with a part of its map", &|report| {
      with_program(report, "incomplete")
    }),
  ] {
    let report = |status: &str, reasons: &[Value]| lacking(stopped(discovered(status, reasons), "retained_data"));
    for status in ["incomplete", "partial"] {
      assert!(answer(&report(status, &[of_the_stream()])).is_err(), "{case}, {status}");
      for reasons in [
        &[reason(false, &refused)][..],
        &[of_the_stream(), reason(false, &refused)],
      ] {
        assert_eq!(answer(&report(status, reasons)), Ok(true), "{case}, {status}");
      }
      let counted = omitting(report(status, &[of_the_stream()]), "omitted_reasons");
      assert_eq!(answer(&counted), Ok(true), "{case}, {status}");
    }
  }
  // One omitted reason can stand for a declaration and a program alike, and for no first reason that was not kept.
  let both = with_program(
    full(discovered("incomplete", &[of_the_stream()]), "omitted_declarations"),
    "not_found",
  );
  let mut both = omitting(both, "omitted_reasons");
  assert_eq!(answer(&both), Ok(true));
  both["completeness"]["reasons"] = json!([]);
  assert!(answer(&both).is_err());
  both["completeness"]["record"]["omitted_reasons"] = json!("2");
  assert_eq!(answer(&both), Ok(true));
}

/// The stream limit refuses a stream's declaration and nothing else, so its reason names no stream, and a record that
/// holds it as exhausted says that it stopped discovery and counts at least one declaration.
#[test]
fn the_stream_limit_always_leaves_streams_out() {
  let streams = exhausted("streams");
  let of_the_limit = |of_a_stream: bool| stopped(discovered("incomplete", &[reason(of_a_stream, &streams)]), "streams");
  assert!(answer(&of_the_limit(true)).is_err());
  assert_eq!(answer(&of_the_limit(false)), Ok(true));
  // The review's case of revision 283: no declaration was refused, which the record alone tells too.
  let mut uncounted = of_the_limit(false);
  uncounted["completeness"]["record"]["omitted_declarations"] = json!("0");
  assert!(answer(&uncounted).is_err());
  let record = |report: &Value| serde_json::from_value::<LimitRecord>(report["completeness"]["record"].clone());
  assert!(record(&uncounted).is_err());
  assert!(record(&of_the_limit(false)).is_ok());
  // Exhausted beside complete discovery, or beside a reason of a stream, without a part that it stopped.
  let cut = json!({ "kind": "truncated_input" });
  for mut unpaired in [
    discovered("complete", &[]),
    discovered("incomplete", &[reason(true, &cut)]),
  ] {
    assert!(answer(&unpaired).is_ok());
    unpaired["completeness"]["record"]["exhausted"] = json!(["streams"]);
    unpaired["completeness"]["record"]["omitted_declarations"] = json!("1");
    assert!(answer(&unpaired).is_err());
  }
}

/// The review's two cases of revision 282, with what makes each of them read: the limit refused a declaration, which
/// discovery lacks, so its reason is of discovery and names no stream, whatever a newer version adds beside it.
#[test]
fn a_newer_kind_or_part_does_not_hide_what_the_stream_limit_left_out() {
  let streams = exhausted("streams");
  let newer = json!({ "kind": "future_kind" });
  // A reason of a newer kind can stand for any limit, but never for one that no reported stream explains.
  let of_a_newer_kind = |reasons: &[Value]| stopped(discovered("incomplete", reasons), "streams");
  let alone = of_a_newer_kind(&[reason(true, &newer)]);
  assert!(answer(&alone).is_err());
  for reasons in [
    &[reason(false, &newer)][..],
    &[reason(true, &newer), reason(false, &streams)],
  ] {
    assert_eq!(answer(&of_a_newer_kind(reasons)), Ok(true), "{reasons:?}");
  }
  let mut counted = omitting(alone, "omitted_reasons");
  counted["completeness"]["record"]["exhausted"] = json!(["retained_data", "streams"]);
  assert_eq!(answer(&counted), Ok(true));
  // The limit can have stopped a part of a newer version before discovery, which lacks the declaration all the same.
  let of_the_newer_part = json!({ "part": "future_part", "reason": streams });
  let paired_with_it = |status: &str, reasons: &[Value]| {
    let mut report = stopped(discovered(status, reasons), "streams");
    let record = &mut report["completeness"]["record"];
    record["first_stopped"][0]["part"] = json!("future_part");
    record["first_reasons"] = json!(reasons);
    report
  };
  for status in ["complete", "partial"] {
    let report = paired_with_it(status, std::slice::from_ref(&of_the_newer_part));
    assert!(answer(&report).is_err(), "{status}");
    // The record alone tells, since it keeps the first reason of every part that fell short.
    let record = report["completeness"]["record"].clone();
    assert!(serde_json::from_value::<LimitRecord>(record).is_err(), "{status}");
  }
  let cut = json!({ "kind": "truncated_input" });
  let both = |own: Value| paired_with_it("incomplete", &[own, of_the_newer_part.clone()]);
  assert!(answer(&both(reason(true, &cut))).is_err());
  // One that names no stream and another cause leaves the limit without its own.
  assert!(answer(&both(reason(false, &cut))).is_err());
  assert_eq!(answer(&both(reason(false, &streams))), Ok(true));
}

/// A reason that speaks of the whole input is none of a stream that the report holds, alone too.
#[test]
fn a_reason_of_the_whole_input_names_no_stream() {
  let reads = |reason: Value| serde_json::from_value::<PartReason>(reason).is_ok();
  for kind in [
    ReasonKind::EndOfInputNotObserved,
    ReasonKind::FurtherSegmentsNotExamined,
    ReasonKind::MediaSegmentWithoutInitializationData,
  ] {
    let cause = json!({ "kind": kind.as_str() });
    assert!(reads(reason(false, &cause)), "{cause}");
    assert!(!reads(reason(true, &cause)), "{cause}");
  }
  for kind in [
    "truncated_input",
    "range_unavailable",
    "damaged_structure",
    "source_failed",
    "future_kind",
  ] {
    assert!(reads(reason(true, &json!({ "kind": kind }))), "{kind}");
  }
}
