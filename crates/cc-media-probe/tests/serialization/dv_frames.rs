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

//! What the first frame of a type-1 DV stream of an AVI file gives discovery and the headers (`api.md` section 5.3;
//! plan Phase 7, task 11). The frame holds the stream's header and alone shows its audio, by an audio source pack, so
//! that whether the pack was read decides discovery, and how the frame's reading ended decides the headers:
//!
//! - a frame that was cut or damaged before a pack leaves both short, for one cause (the review of plan revision 281);
//! - a frame that was read as far as this version reads it, and in which it finds no pack that is valid, leaves
//!   discovery short alone, since its header is final and yet says nothing of the audio (that of revision 282);
//! - a frame that was cut or damaged after the pack leaves the headers short alone;
//! - a limit that had stopped another part before stays that part's in the record (that of revision 282).

use cc_media_probe::completeness::{Completeness, DiscoveryStatus, HeadersStatus, Part, PartReason, ReasonKind};
use cc_media_probe::{Limit, MediaReport};
use serde_json::{Value, json};

use crate::dv::{frame, header_block};
use crate::fixtures::{stream, with, without};
use crate::missing_streams::{answer, discovered, exhausted, omitting, reason, stopped};
use crate::vp::header;

/// The members of a frame that the audio source pack gives.
const AUDIO_MEMBERS: [&str; 8] = [
  "locked_mode_flag",
  "audio_frame_size",
  "channel_mode",
  "audio_mode",
  "audio_fifty_field_system",
  "audio_signal_type",
  "sampling_frequency",
  "quantization",
];

/// The AVI report of those streams, whose headers fell short where `headers` are cut, with those reasons in the order
/// recorded, of which the first of each part is in the record.
fn avi(streams: &[Value], headers: &str, reasons: &[Value]) -> Value {
  let status = |part: &str| {
    let short = reasons.iter().any(|reason| reason["part"] == part);
    json!(if short { "incomplete" } else { "complete" })
  };
  let mut report = with(discovered("complete", &[]), "format", json!("avi"));
  report["streams"] = json!(streams);
  let completeness = &mut report["completeness"];
  completeness["detection"] = status("detection");
  completeness["discovery"] = status("discovery");
  completeness["headers"] = json!(headers);
  completeness["reasons"] = json!(reasons);
  completeness["record"]["first_reasons"] = ["detection", "discovery", "headers"]
    .iter()
    .filter_map(|part| reasons.iter().find(|reason| reason["part"] == *part))
    .cloned()
    .collect();
  report
}

/// The DV stream whose header has that status, with those members read.
fn dv(status: &Value, members: Option<&Value>) -> Value {
  let read = header("dv", status, members.unwrap_or(&json!({})));
  if members.is_some() {
    read
  } else {
    without(read, "codec_details")
  }
}

/// The reason of the headers of that stream.
fn of_the_header(stream: usize, cause: &Value) -> Value {
  json!({ "part": "headers", "stream": stream, "reason": cause })
}

/// The report read, which comes back as it was.
fn round_trip(report: &Value) -> MediaReport {
  let read: MediaReport = serde_json::from_value(report.clone()).unwrap_or_else(|error| panic!("{report}: {error}"));
  assert_eq!(serde_json::to_value(&read).unwrap(), *report);
  read
}

/// The part and the stream of each kept reason.
fn places(completeness: &Completeness) -> Vec<(&Part, Option<usize>)> {
  let reasons = completeness.reasons().iter();
  reasons.map(|reason| (reason.part(), reason.stream())).collect()
}

#[test]
fn a_frame_that_was_cut_before_its_audio_leaves_out_the_audio_and_the_header() {
  let not_found = "not_found_within_budget";
  let partial = "partially_parsed_for_lack_of_bytes";
  let block = header_block();
  for (state, cause, members) in [
    (not_found, json!({ "kind": "truncated_input" }), None),
    (not_found, json!({ "kind": "range_unavailable" }), None),
    (not_found, exhausted("bytes_read"), None),
    (not_found, exhausted("header_bytes_per_stream"), None),
    (partial, json!({ "kind": "truncated_input" }), Some(&block)),
    (partial, exhausted("header_bytes_per_stream"), Some(&block)),
    ("malformed", json!({ "kind": "damaged_structure" }), None),
  ] {
    let stream = dv(&json!({ "state": state, "reason": cause }), members);
    let mut report = avi(
      &[stream],
      "incomplete",
      &[reason(false, &cause), of_the_header(0, &cause)],
    );
    if let Some(limit) = cause["limit"].as_str() {
      report = stopped(report, limit);
    }
    assert_eq!(answer(&report), Ok(true), "{state} {cause}");
    let read = round_trip(&report);
    let completeness = read.completeness();
    assert_eq!(completeness.headers(), &HeadersStatus::Incomplete, "{state} {cause}");
    let expected = [(&Part::Discovery, None), (&Part::Headers, Some(0))];
    assert_eq!(places(completeness), expected, "{state} {cause}");
    if let Some(limit) = read.streams()[0].header_status().reason().and_then(|own| own.limit()) {
      let first = completeness.record().first_stopped(limit);
      assert_eq!(first, Some(&Part::Discovery), "{cause}");
    }
  }
}

/// The frame shows no audio, and neither does it show that there is none: the header block's flag marks its audio
/// blocks invalid, none of them holds the pack, or the frame is of a system that this version does not read. No reason
/// of the headers can say so, since each of these states is final.
#[test]
fn a_frame_read_without_a_valid_audio_pack_leaves_discovery_alone_incomplete() {
  let silent = AUDIO_MEMBERS.into_iter().fold(frame(), without);
  let marked_invalid = with(silent.clone(), "audio_transmitting_flag", json!(true));
  let by_design = json!({ "state": "partially_parsed_by_design" });
  let other_system = json!({ "state": "identified", "identification": "unsupported_version" });
  let block = with(header_block(), "track_application_identifier", json!("2"));
  let cause = json!({ "kind": "unsupported_structure" });
  for (case, status, members) in [
    ("no pack", &by_design, &silent),
    ("a pack marked invalid", &by_design, &marked_invalid),
    ("a system that is not read", &other_system, &block),
  ] {
    let stream = || dv(status, Some(members));
    let report = avi(&[stream()], "complete", &[reason(false, &cause)]);
    assert_eq!(answer(&report), Ok(true), "{case}");
    let read = round_trip(&report);
    let completeness = read.completeness();
    assert_eq!(completeness.discovery(), &DiscoveryStatus::Incomplete, "{case}");
    assert_eq!(completeness.headers(), &HeadersStatus::Complete, "{case}");
    assert_eq!(places(completeness), [(&Part::Discovery, None)], "{case}");
    let kind = completeness
      .record()
      .first_reason(&Part::Discovery)
      .map(|first| first.reason().kind());
    assert_eq!(kind, Some(&ReasonKind::UnsupportedStructure), "{case}");
    assert!(
      read.streams()[0].header_status().is_final() && !completeness.is_complete(),
      "{case}"
    );
    // The state is final, so the headers cannot hold the reason.
    let of_the_headers = avi(&[stream()], "incomplete", &[of_the_header(0, &cause)]);
    assert!(answer(&of_the_headers).is_err(), "{case}");
  }
}

/// An audio source pack that was read shows the audio, whatever ends the frame's reading after it.
#[test]
fn a_frame_that_was_cut_after_its_audio_pack_leaves_the_header_alone_incomplete() {
  let embedded = || with(stream(1, "audio"), "embedded_in", json!(0));
  for (state, cause) in [
    (
      "partially_parsed_for_lack_of_bytes",
      json!({ "kind": "truncated_input" }),
    ),
    (
      "partially_parsed_for_lack_of_bytes",
      exhausted("header_bytes_per_stream"),
    ),
    ("malformed", json!({ "kind": "damaged_structure" })),
  ] {
    let cut = dv(&json!({ "state": state, "reason": cause }), Some(&frame()));
    let mut report = avi(&[cut, embedded()], "incomplete", &[of_the_header(0, &cause)]);
    if let Some(limit) = cause.get("limit") {
      let record = &mut report["completeness"]["record"];
      record["exhausted"] = json!([limit]);
      record["first_stopped"] = json!([{ "limit": limit, "part": "headers" }]);
    }
    assert_eq!(answer(&report), Ok(false), "{state} {cause}");
    let read = round_trip(&report);
    assert_eq!(
      places(read.completeness()),
      [(&Part::Headers, Some(0))],
      "{state} {cause}"
    );
    assert_eq!(read.streams()[1].embedded_in(), Some(0), "{state} {cause}");
  }
}

/// The audio of a frame that was read is left out only by a limit on what the report keeps.
#[test]
fn a_header_read_whole_beside_audio_that_a_limit_refused_is_parsed() {
  let stream = dv(&json!({ "state": "parsed" }), Some(&frame()));
  let report = avi(&[stream], "complete", &[reason(false, &exhausted("streams"))]);
  let report = omitting(stopped(report, "streams"), "omitted_declarations");
  assert_eq!(answer(&report), Ok(true));
  let read = round_trip(&report);
  assert!(read.streams()[0].header_status().is_parsed());
  let first = read.completeness().record().first_stopped(&Limit::Streams);
  assert_eq!(first, Some(&Part::Discovery));
}

/// A limit that had stopped detection, or the header of another stream, before it cut the frame stays paired with that
/// part, while discovery and the headers of the DV stream have their reasons all the same.
#[test]
fn a_limit_that_cuts_a_frame_keeps_the_part_that_it_stopped_before() {
  let cut = |cause: &Value| json!({ "state": "not_found_within_budget", "reason": cause });
  let work = exhausted("work_units");
  let of_detection = json!({ "part": "detection", "reason": work });
  let by_detection = avi(
    &[dv(&cut(&work), None)],
    "incomplete",
    &[of_detection, reason(false, &work), of_the_header(0, &work)],
  );
  let bytes = exhausted("header_bytes_per_stream");
  let other = with(stream(0, "audio"), "header_status", cut(&bytes));
  let by_a_header = avi(
    &[other, with(dv(&cut(&bytes), None), "index", json!(1))],
    "incomplete",
    &[
      of_the_header(0, &bytes),
      reason(false, &bytes),
      of_the_header(1, &bytes),
    ],
  );
  for (mut report, limit, part) in [
    (by_detection, "work_units", "detection"),
    (by_a_header, "header_bytes_per_stream", "headers"),
  ] {
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = json!([limit]);
    record["first_stopped"] = json!([{ "limit": limit, "part": part }]);
    assert_eq!(answer(&report), Ok(true), "{limit}");
    let read = round_trip(&report);
    let completeness = read.completeness();
    let of_discovery = completeness
      .reasons()
      .iter()
      .filter(|reason| *reason.part() == Part::Discovery);
    assert_eq!(
      of_discovery.map(PartReason::stream).collect::<Vec<_>>(),
      [None],
      "{limit}"
    );
    let named = completeness.reasons()[0].reason().limit().unwrap();
    let first = completeness.record().first_stopped(named).map(Part::as_str);
    assert_eq!(first, Some(part), "{limit}");
  }
}
