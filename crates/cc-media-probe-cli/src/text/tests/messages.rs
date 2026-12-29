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

//! The lines on standard error (`docs/design/cli.md` sections 8.6 and 8.7): an error without a partial report, with
//! its cause chain; an error that carries one, whose block the error heads; an error before its inventory whose
//! observations hold a warning, with the count of the error's record; diagnostics of each severity with the parts
//! of their location, and the count in the singular and in the plural; a companion's diagnostic and reason, which
//! name source 1; and text that holds control characters and bidirectional controls, escaped wherever it is
//! written, a backslash as it is.

use serde_json::{Value, json};

use super::builders::{document, entry, error_record, in_language, record, report, stream, titled, usage, with};
use super::harness::check_document;

/// A diagnostic of that severity, code and message, of the primary input, without a location.
fn diagnostic(severity: &str, code: &str, message: &str) -> Value {
  json!({ "severity": severity, "code": code, "message": message, "source_identifier": "0" })
}

/// A record whose diagnostics limit kept `omitted` diagnostics from being stored.
fn omitting_diagnostics(omitted: &str) -> Value {
  let mut fixed = record();
  fixed["exhausted"] = json!(["diagnostics"]);
  fixed["omitted_diagnostics"] = json!(omitted);
  fixed
}

#[test]
fn errors_with_and_without_partial_data() {
  let missing = error_record(&["No such file or directory (os error 2)", "the volume is gone"]);
  let source_failed = json!({ "kind": "source_failed" });
  let cut = |part: &str| json!({ "part": part, "source_identifier": "0", "reason": source_failed });
  let mut partial = report();
  let mut video = stream(0, "video", "h264");
  video["video"] = json!({
    "visible_size": { "width": 1920, "height": 1080 }, "visible_size_provenance": "bitstream",
    "frame_rate": { "numerator": 24000, "denominator": 1001 }, "frame_rate_provenance": "declared",
    "frame_rate_mode": "constant",
  });
  partial["streams"] = json!([video]);
  partial["size"] = json!(4_194_304);
  partial["sources"] = json!([{ "identifier": "0", "role": "primary", "outcome": "failed" }]);
  partial["diagnostics"] = json!([diagnostic("warning", "matroska.void", "a void element was skipped")]);
  for part in ["tags", "chapters", "attachments"] {
    partial["completeness"][part] = json!("incomplete");
  }
  let reasons = json!([cut("tags"), cut("chapters"), cut("attachments")]);
  partial["completeness"]["reasons"] = reasons.clone();
  partial["completeness"]["record"]["first_reasons"] = reasons;
  let mut broken = error_record(&["Input/output error (os error 5)"]);
  broken["message"] = json!("the source failed at byte 1048576");
  broken["source_failure_kind"] = json!("other");
  broken["offset"] = json!(1_048_576);
  broken["format"] = partial["format"].clone();
  broken["record"] = partial["completeness"]["record"].clone();
  broken["partial_report"] = partial;
  let mut early = error_record(&[]);
  early["kind"] = json!("no_stream_inventory");
  early["message"] = json!("the stream inventory was not reached");
  early["reason"] = json!({ "kind": "truncated_input" });
  early["format"] = json!("matroska");
  early["record"] = omitting_diagnostics("2");
  early["observations"] = json!({
    "diagnostics": [with(diagnostic("warning", "matroska.size", "an element's size is unknown"), "offset", json!(40))],
    "sources": [{ "identifier": "0", "role": "primary", "outcome": "opened" }],
  });
  for member in ["source_identifier", "source_failure_kind"] {
    early.as_object_mut().unwrap().remove(member);
  }
  let entries = vec![
    entry("missing.mkv", "error", "error", missing),
    entry("broken.mkv", "error", "error", broken),
    entry("early.mkv", "error", "error", early),
  ];
  check_document("errors", &document("1.0", entries));
}

#[test]
fn diagnostics_of_each_severity_and_their_counts() {
  let mut one = report();
  one["streams"] = json!([
    stream(0, "video", "h264"),
    stream(1, "audio", "aac"),
    stream(2, "audio", "opus")
  ]);
  let located = json!({
    "severity": "warning", "code": "matroska.lacing", "message": "a lace is longer than its block",
    "source_identifier": "0", "offset": 4096, "stream": 2,
  });
  one["diagnostics"] = json!([
    located,
    diagnostic("error", "matroska.cues", "the cues point past the segment"),
    diagnostic("information", "matroska.crc", "a CRC-32 element was checked"),
  ]);
  one["completeness"]["record"] = omitting_diagnostics("1");
  let mut three = report();
  three["diagnostics"] = json!([diagnostic("warning", "matroska.void", "a void element was skipped")]);
  three["completeness"]["record"] = omitting_diagnostics("3");
  let entries = vec![
    entry("one.mkv", "ok", "report", one),
    entry("three.mkv", "ok", "report", three),
  ];
  check_document("diagnostics", &document("1.0", entries));
}

#[test]
fn a_companion_names_its_source() {
  let mut movie = report();
  movie["format"] = json!("toy");
  movie["streams"] = json!([stream(0, "video", "toy")]);
  movie["sources"] = json!([
    { "identifier": "0", "role": "primary", "outcome": "opened" },
    {
      "identifier": "1", "role": "companion", "outcome": "opened",
      "attempted_identity": { "identifier": "movie", "requested_name": "movie.sub" },
    },
  ]);
  movie["diagnostics"] = json!([{
    "severity": "warning", "code": "toy.bad_body", "message": "a body does not have its code's form",
    "source_identifier": "1", "offset": 4096, "logical_offset": 1_052_672, "stream": 0,
  }]);
  let reason = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "truncated_input" } });
  movie["completeness"]["companions"] = json!("cut_short");
  movie["completeness"]["reasons"] = json!([reason]);
  movie["completeness"]["record"]["first_reasons"] = json!([reason]);
  movie["usage"] = with(
    with(usage(), "companion_requests", json!(1)),
    "sources_opened",
    json!(1),
  );
  let entries = vec![entry("movie.toy", "partial", "report", movie)];
  check_document("companion", &document("1.0", entries));
}

#[test]
fn text_from_media_and_from_the_command_line_is_escaped() {
  let controls = "\u{1b}[2J\u{7}\u{9b}\u{202e}\u{2066}\\";
  // A namespace of a newer version keeps its code as written, whatever its characters.
  let mut written = stream(0, "audio", "unknown");
  written["codec"]["raw_identifiers"] =
    json!([{ "namespace": "future_codec_identifier", "value": format!("A_{controls}") }]);
  let titled_stream = titled(
    in_language(stream(1, "video", "h264"), "eng", "en"),
    &format!("Title{controls}"),
  );
  let mut escaped = report();
  escaped["schema_version"] = json!("1.1");
  escaped["streams"] = json!([written, titled_stream]);
  escaped["diagnostics"] = json!([diagnostic(
    "warning",
    "matroska.void",
    &format!("void{controls}\nnext line")
  )]);
  let entries = vec![entry(&format!("name{controls}.mkv"), "ok", "report", escaped)];
  check_document("escaping", &document("1.1", entries));
}
