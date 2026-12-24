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

//! Reports as the formats of later phases will write them, read before the form is frozen (plan Phase 8, task 2), as
//! the review of revision 265 of the plan asked, which read such reports by hand and found two that the form had no
//! room for: a DVD title set whose streams' headers lie in object files that were not read, and a program of a
//! transport stream whose map was never found. Each report here stands beside the ones that contradict it:
//!
//! - a header in a companion that was not read (`api.md` section 5.4; plan Phase 15);
//! - a program whose map was cut short or never found (section 6.11; plan Phase 10);
//! - media in another file, which the library never opens (section 5.4; plan Phase 6);
//! - a part that a limit of the streams or of one stream's header cut short: the later links of an Ogg chain, a comment
//!   header, and the timing of an FLV file or a transport stream (section 4.5; plan Phases 9, 10 and 13), which the
//!   review of revision 269 of the plan read refused.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{HeaderState, Identification, ReasonKind};
use cc_media_probe::model::MapState;
use serde_json::{Value, json};

use crate::fixtures::{primary_source, report, stream, with, without};

fn read(report: &Value) -> Result<MediaReport, String> {
  serde_json::from_value(report.clone()).map_err(|error| error.to_string())
}

fn reads(report: &Value) -> bool {
  read(report).is_ok()
}

/// A complete report of that format.
fn report_of(format: &str) -> Value {
  with(report("1.0"), "format", json!(format))
}

/// The report with those reasons, each the first of its part, in the order of the parts.
fn short_of(mut report: Value, reasons: &[Value]) -> Value {
  report["completeness"]["reasons"] = json!(reasons);
  report["completeness"]["record"]["first_reasons"] = json!(reasons);
  report
}

/// A DVD title set of one audio stream whose header lies in the title's object file, which was not read for `reason`:
/// the header in that state, the companions in that status, and both parts with the reason, which names the request
/// at `source` where one was made.
fn title_set(state: &str, status: &str, reason: &Value, source: Option<&str>) -> Value {
  let mut report = report_of("dvd_video");
  let audio = with(
    stream(0, "audio"),
    "header_status",
    json!({ "state": state, "reason": reason }),
  );
  report["streams"] = json!([audio]);
  report["external_references"] =
    json!([{ "kind": "expected_companion", "identifier": "01", "location": "VTS_01_1.VOB" }]);
  report["completeness"]["headers"] = json!("incomplete");
  report["completeness"]["companions"] = json!(status);
  let mut reasons = [
    json!({ "part": "headers", "stream": 0, "reason": reason }),
    json!({ "part": "companions", "reason": reason }),
  ];
  if let Some(source) = source {
    for reason in &mut reasons {
      reason["source_identifier"] = json!(source);
    }
  }
  short_of(report, &reasons)
}

/// The title set after a request for its object file, whose entry has that outcome.
fn requested(state: &str, outcome: &str, reason: &Value) -> Value {
  let mut report = title_set(state, "cut_short", reason, Some("1"));
  report["sources"] = json!([
    primary_source(),
    {
      "identifier": "1",
      "role": "dvd_title_object_file",
      "outcome": outcome,
      "attempted_identity": { "identifier": "01", "requested_name": "VTS_01_1.VOB" },
      "reason": reason,
    },
  ]);
  report["usage"]["companion_requests"] = json!(1);
  report
}

/// The title set whose object file the source limit refused, before its request or after it.
fn limited(requested_before: bool) -> Value {
  let reason = json!({ "kind": "companion_limited", "limit": "sources_opened" });
  let mut report = if requested_before {
    requested("not_attempted", "limit_reached", &reason)
  } else {
    title_set("not_attempted", "cut_short", &reason, None)
  };
  report["completeness"]["record"]["exhausted"] = json!(["sources_opened"]);
  report["completeness"]["record"]["first_stopped"] = json!([{ "limit": "sources_opened", "part": "companions" }]);
  report
}

#[test]
fn a_header_in_a_companion_that_was_not_read_gives_the_companions_reason() {
  let off = json!({ "kind": "companions_not_enabled" });
  let read = read(&title_set("not_attempted", "not_enabled", &off, None)).expect("lookup is off");
  let status = read.streams()[0].header_status();
  assert_eq!(status.state(), &HeaderState::NotAttempted);
  assert_eq!(
    status.reason().map(cc_media_probe::completeness::Reason::kind),
    Some(&ReasonKind::CompanionsNotEnabled)
  );
  assert_eq!(status.to_string(), "not attempted (companion lookup, which is off)");
  assert!(!read.completeness().is_complete());
  for (outcome, kind) in [("not_found", "companion_not_found"), ("declined", "companion_declined")] {
    let reason = json!({ "kind": kind });
    // The header was not begun, or a companion read before this one gave none of it, or a part of it.
    for state in [
      "not_attempted",
      "not_found_within_budget",
      "partially_parsed_for_lack_of_bytes",
    ] {
      assert!(reads(&requested(state, outcome, &reason)), "{state} {kind}");
    }
  }
  assert!(reads(&limited(false)));
  assert!(reads(&limited(true)));
  let nameless = json!({ "kind": "companion_name_unavailable" });
  assert!(reads(&title_set("not_attempted", "cut_short", &nameless, None)));
}

#[test]
fn a_header_reason_of_a_companion_contradicts_companions_that_fell_short_for_another_cause() {
  let off = json!({ "kind": "companions_not_enabled" });
  let mut switched_off = title_set("not_attempted", "not_enabled", &off, None);
  // The companions of a newer status and their first reason, which the newer status cannot erase.
  switched_off["completeness"]["companions"] = json!("future_status");
  assert!(reads(&switched_off));
  // Lookup that was off beside companions that were cut short, and the reverse.
  assert!(!reads(&title_set("not_attempted", "cut_short", &off, None)));
  let nameless = json!({ "kind": "companion_name_unavailable" });
  assert!(!reads(&title_set("not_attempted", "not_enabled", &nameless, None)));
  // A header in a companion of an input that expects none, or whose companions were all read.
  for status in ["not_applicable", "complete"] {
    let mut without_shortfall = title_set("not_attempted", "not_enabled", &off, None);
    without_shortfall["external_references"] = json!([]);
    without_shortfall["completeness"]["companions"] = json!(status);
    without_shortfall["completeness"]["reasons"] = json!([{ "part": "headers", "stream": 0, "reason": off }]);
    without_shortfall["completeness"]["record"]["first_reasons"] = without_shortfall["completeness"]["reasons"].clone();
    assert!(!reads(&without_shortfall), "{status}");
  }
}

#[test]
fn a_companions_reason_of_the_headers_names_its_stream_and_its_request() {
  let off = json!({ "kind": "companions_not_enabled" });
  let mut streamless = title_set("not_attempted", "not_enabled", &off, None);
  streamless["completeness"]["reasons"][0] = without(streamless["completeness"]["reasons"][0].clone(), "stream");
  streamless["completeness"]["record"]["first_reasons"][0] = streamless["completeness"]["reasons"][0].clone();
  assert!(!reads(&streamless));
  let missing = json!({ "kind": "companion_not_found" });
  let mut unnamed = requested("not_attempted", "not_found", &missing);
  unnamed["completeness"]["reasons"][0] = without(unnamed["completeness"]["reasons"][0].clone(), "source_identifier");
  unnamed["completeness"]["record"]["first_reasons"][0] = unnamed["completeness"]["reasons"][0].clone();
  assert!(!reads(&unnamed));
  // The limit of a companion refused stops the companions first, not the headers.
  let mut stopping_the_headers = limited(false);
  stopping_the_headers["completeness"]["record"]["first_stopped"][0]["part"] = json!("headers");
  assert!(!reads(&stopping_the_headers));
  // The tags of a file lie in no companion.
  let mut tags = title_set("not_attempted", "not_enabled", &off, None);
  tags["completeness"]["tags"] = json!("incomplete");
  let reasons = [
    tags["completeness"]["reasons"][0].clone(),
    json!({ "part": "tags", "reason": off }),
    tags["completeness"]["reasons"][1].clone(),
  ];
  assert!(!reads(&short_of(tags, &reasons)));
}

/// A transport stream of two programs: the first with a stream and a complete map, the second as given.
fn programs(second: &Value, discovery: &str) -> Value {
  let mut report = report_of("mpeg_transport_stream");
  report["streams"] = json!([stream(0, "audio")]);
  report["programs"] = json!([
    { "program_identifier": "1", "streams": [0], "map_state": "complete" },
    second,
  ]);
  report["completeness"]["discovery"] = json!(discovery);
  if discovery == "complete" {
    report
  } else {
    let reason = json!({ "part": "discovery", "reason": { "kind": "future_reason" } });
    short_of(report, &[reason])
  }
}

#[test]
fn a_program_whose_map_was_not_read_in_full_leaves_the_discovery_incomplete() {
  let missing = json!({ "program_identifier": "2", "name": "News", "streams": [], "map_state": "not_found" });
  let read = read(&programs(&missing, "incomplete")).expect("a program whose map was never seen");
  assert_eq!(read.programs()[1].map_state(), &MapState::NotFound);
  assert_eq!(read.programs()[1].name(), Some("News"));
  let cut = json!({ "program_identifier": "2", "streams": [0], "map_state": "incomplete" });
  let newer = json!({ "program_identifier": "2", "streams": [0], "map_state": "future_state" });
  assert!(reads(&programs(&cut, "incomplete")));
  assert!(reads(&programs(&newer, "incomplete")));
  assert!(reads(&programs(&newer, "complete")));
  for program in [&missing, &cut] {
    assert!(!reads(&programs(program, "complete")), "{program}");
    // Beside a discovery of a newer status, its first reason says that it fell short.
    let mut newer_status = programs(program, "incomplete");
    newer_status["completeness"]["discovery"] = json!("future_status");
    assert!(reads(&newer_status), "{program}");
    newer_status["completeness"]["reasons"] = json!([]);
    newer_status["completeness"]["record"]["first_reasons"] = json!([]);
    assert!(!reads(&newer_status), "{program}");
  }
}

#[test]
fn a_program_whose_map_was_not_found_holds_nothing_that_the_map_gives() {
  let missing = json!({ "program_identifier": "2", "streams": [], "map_state": "not_found" });
  let duration = with(
    with(
      missing.clone(),
      "duration",
      json!({ "numerator": 60, "denominator": 1 }),
    ),
    "duration_provenance",
    json!("derived"),
  );
  for program in [
    with(missing.clone(), "streams", json!([0])),
    with(missing, "clock_reference_identifier", json!("256")),
    duration,
  ] {
    assert!(!reads(&programs(&program, "incomplete")), "{program}");
  }
}

/// A report of that format of one audio stream, `parts` of which fall short for `limit`, which stopped the first of
/// them first.
fn limited_parts(format: &str, limit: &str, parts: &[&str]) -> Value {
  let mut report = report_of(format);
  report["streams"] = json!([stream(0, "audio")]);
  let mut reasons = Vec::new();
  for part in parts {
    let cut_short = ["timing", "companions"].contains(part);
    report["completeness"][*part] = json!(if cut_short { "cut_short" } else { "incomplete" });
    let mut reason = json!({ "part": part, "reason": { "kind": "limit_exhausted", "limit": limit } });
    if *part == "headers" {
      reason["stream"] = json!(0);
      report["streams"][0]["header_status"] = json!({ "state": "not_found_within_budget", "reason": reason["reason"] });
    }
    reasons.push(reason);
  }
  let mut report = short_of(report, &reasons);
  report["completeness"]["record"]["exhausted"] = json!([limit]);
  report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": parts[0] }]);
  report
}

#[test]
fn a_limit_of_the_streams_or_of_a_header_stops_whatever_it_keeps_from_being_read() {
  let headers = "header_bytes_per_stream";
  for (format, limit, parts) in [
    // The links after the last stream kept, with their comments, and the total duration
    (
      "ogg",
      "streams",
      &["discovery", "tags", "chapters", "attachments", "timing"][..],
    ),
    ("ogg", "streams", &["discovery", "timing"]),
    // A comment header beyond what one stream's header may hold, with its chapters and its pictures
    ("ogg", headers, &["headers", "tags", "chapters", "attachments"]),
    // The last packet's duration, which the codec's header would have given
    ("flv", headers, &["headers", "timing"]),
    ("flv", headers, &["timing"]),
    ("mpeg_transport_stream", headers, &["headers", "timing"]),
  ] {
    let report = limited_parts(format, limit, parts);
    let read = read(&report).unwrap_or_else(|error| panic!("{format} {limit} {parts:?}: {error}"));
    assert!(!read.completeness().is_complete());
    assert_eq!(serde_json::to_value(&read).unwrap(), report);
  }
  // Neither stops detection, and the stream limit neither the companions nor a header of a stream that was kept.
  for (limit, part) in [
    ("streams", "headers"),
    ("streams", "detection"),
    ("streams", "companions"),
    (headers, "detection"),
  ] {
    assert!(!reads(&limited_parts("ogg", limit, &[part])), "{limit} {part}");
  }
}

#[test]
fn a_header_in_another_file_is_a_final_state() {
  let external = |status: Value| {
    let mut report = report_of("quicktime");
    report["streams"] = json!([with(stream(0, "audio"), "header_status", status)]);
    report["external_references"] = json!([{
      "kind": "data_reference",
      "location": "file:///sound.mov",
      "role": "track_data",
      "owner": { "kind": "stream", "index": 0, "chapter_path": [], "sample_description_index": 1 },
    }]);
    report
  };
  let read = read(&external(
    json!({ "state": "identified", "identification": "external_media" }),
  ))
  .expect("a track whose samples lie in another file");
  let status = read.streams()[0].header_status();
  assert_eq!(status.identification(), Some(&Identification::ExternalMedia));
  assert!(status.is_final());
  assert_eq!(status.to_string(), "identified (media in another file)");
  assert!(read.completeness().is_complete());
  // A header that no build of this version can reach is not one whose turn never came.
  assert!(!reads(&external(json!({ "state": "not_attempted" }))));
}
