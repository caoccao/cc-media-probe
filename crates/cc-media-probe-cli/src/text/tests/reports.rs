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

//! The block of a report (`docs/design/cli.md` sections 8.2 and 8.3): every file-level value and the parts of each
//! kind of stream; estimates beside absent values; a report of no streams; each status of a section; and codecs
//! that the input never named, that a newer version wrote, that are unknown, and that a file wrote as it is.

use serde_json::{Value, json};

use super::builders::{completeness, document, entry, in_language, report, stream, titled, with};
use super::harness::check_document;

/// A size and its provenance.
fn size(width: u64, height: u64) -> Value {
  json!({ "width": width, "height": height })
}

/// A rational.
fn rational(numerator: i64, denominator: u64) -> Value {
  json!({ "numerator": numerator, "denominator": denominator })
}

/// An entry of a report for that input.
fn report_entry(input: &str, report: Value) -> Value {
  let outcome = if report["completeness"]["reasons"] == json!([]) && report["completeness"]["tags"] == "complete" {
    "ok"
  } else {
    "partial"
  };
  entry(input, outcome, "report", report)
}

#[test]
fn every_value_of_a_report() {
  let mut video = stream(0, "video", "h264");
  video["video"] = json!({
    "visible_size": size(1920, 1080), "visible_size_provenance": "bitstream",
    "display_size": size(1920, 800), "display_size_provenance": "declared",
    "frame_rate": rational(24000, 1001), "frame_rate_provenance": "declared",
    "frame_rate_mode": "constant",
  });
  video["disposition"] = json!({ "default": true, "forced": true, "enabled": true });
  let video = in_language(video, "eng", "en");
  let mut audio = stream(1, "audio", "aac");
  audio["audio"] = json!({
    "sample_rate": rational(48000, 1), "sample_rate_provenance": "declared",
    "channel_count": 2, "channel_count_provenance": "declared",
  });
  audio["disposition"] = json!({
    "default": false, "enabled": false, "hearing_impaired": true, "visually_impaired": true,
    "has_text_descriptions": true, "original_language": true, "commentary": true,
  });
  let audio = in_language(audio, "fre", "fr");
  let mut mono = stream(2, "audio", "opus");
  mono["audio"] = json!({ "channel_count": 1, "channel_count_provenance": "declared" });
  let undetermined = json!({ "as_written": "und", "code_system": "iso639_alpha3" });
  mono["language"] = undetermined.clone();
  mono["languages"] = json!([{ "language": undetermined, "roles": [] }]);
  let mut subtitle = titled(stream(3, "subtitle", "subrip"), "Français");
  subtitle["embedded_in"] = json!(0);
  let mut protected = stream(4, "video", "vp9");
  protected["protection"] = json!({
    "declarations": [{
      "scheme": { "namespace": "matroska_content_encryption_algorithm", "value": "5" },
      "scope": "packets",
    }],
    "fully_examined": true,
    "has_sample_descriptions": false,
    "sample_descriptions": [],
  });
  let titles = |text: &str| json!([{ "text": text, "languages": [], "countries": [] }]);
  let edition = |chapters: Value| json!({ "origin": "matroska_edition", "chapters": chapters });
  let mut every = report();
  every["media_type"] = json!("video/matroska");
  every["duration"] = rational(90, 1);
  every["duration_provenance"] = json!("declared");
  every["size"] = json!(12_345_678);
  every["bit_rate"] = rational(2_194_785, 2);
  every["bit_rate_provenance"] = json!("derived");
  every["streams"] = json!([video, audio, mono, subtitle, protected]);
  every["chapter_editions"] = json!([
    edition(json!([
      { "titles": titles("Act one") },
      { "parent": 0, "titles": [] },
      { "parent": 1, "titles": [] },
      { "titles": titles("Act two") },
    ])),
    edition(json!([{ "titles": [] }])),
  ]);
  every["tag_sets"] = json!([{
    "stream_targets": [], "edition_targets": [], "chapter_targets": [], "attachment_targets": [],
    "target_scope": "whole_file", "superseded": false,
    "tags": [
      { "name": { "as_written": "TITLE" }, "key": "title", "languages": [], "countries": [] },
      { "name": { "as_written": "ARTIST" }, "languages": [], "countries": [] },
      { "parent": 1, "name": { "as_written": "SORT_WITH" }, "languages": [], "countries": [] },
    ],
  }]);
  every["attachments"] = json!([{ "name": "cover.jpg" }, { "name": "font.ttf" }]);
  check_document("every-value", &document("1.0", vec![report_entry("movie.mkv", every)]));
}

#[test]
fn estimates_beside_absent_values() {
  let mut estimated = report();
  let estimate = |value: Value| json!({ "value": value, "method": "constant_bit_rate_over_size" });
  estimated["estimated_duration"] = estimate(rational(720_001, 2));
  estimated["estimated_bit_rate"] = estimate(rational(1, 2));
  let mut long = report();
  long["duration"] = rational(1_799_999_999, 5000);
  long["duration_provenance"] = json!("declared");
  long["bit_rate"] = rational(3, 2);
  long["bit_rate_provenance"] = json!("declared");
  let entries = vec![report_entry("estimated.mkv", estimated), report_entry("long.mkv", long)];
  check_document("estimates", &document("1.0", entries));
}

#[test]
fn a_report_of_no_streams() {
  check_document(
    "no-streams",
    &document("1.0", vec![report_entry("empty.mkv", report())]),
  );
}

#[test]
fn each_status_of_a_section() {
  let mut statuses = report();
  let mut sections = completeness();
  sections["chapters"] = json!("not_requested");
  sections["attachments"] = json!("not_applicable");
  sections["tags"] = json!("skipped");
  statuses["completeness"] = sections;
  statuses["schema_version"] = json!("1.1");
  statuses["attachments"] = json!([{ "name": "cover.jpg" }]);
  let entries = vec![entry("statuses.mkv", "partial", "report", statuses)];
  check_document("section-statuses", &document("1.1", entries));
}

#[test]
fn codecs_named_read_unknown_and_written() {
  let mut not_read = stream(0, "video", "h264");
  not_read["codec"] = json!({ "candidates": [], "has_every_candidate": true, "raw_identifiers": [] });
  let newer = with(stream(1, "audio", "future_codec"), "audio", json!({}));
  let unknown = stream(2, "audio", "unknown");
  let mut written = stream(3, "audio", "unknown");
  written["codec"]["raw_identifiers"] =
    json!([{ "namespace": "matroska_codec_identifier", "value": "A_FUTURE/CODEC" }]);
  let mut codecs = report();
  codecs["schema_version"] = json!("1.1");
  codecs["streams"] = json!([not_read, newer, unknown, written]);
  check_document(
    "codecs",
    &document("1.1", vec![entry("codecs.mkv", "ok", "report", codecs)]),
  );
}
