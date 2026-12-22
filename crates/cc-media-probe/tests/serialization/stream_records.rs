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

//! A stream's header state against its codec, its protection and the report's record (`api.md` sections 5.4, 6.3
//! and 6.4), as the fourth review of the third slice's first part asked, which read an MP4 stream without every
//! candidate beside a parsed header, a protected header without a protection, a header stopped by the read limit
//! beside no exhausted limit, and codec candidates of descriptions that their streams cannot have; and against its
//! codec's details, as the second review of plan Phase 4, task 1, asked, which read a FLAC streaminfo field beside an
//! unsupported version; and a newer writer's FLAC details of a configuration version that this version does not read,
//! as the review of revision 163 of that task asked, which read a report of version 1.1 refused for that version alone,
//! and whose members that this version does not define are not written back, as the review of revision 164 read.

use cc_media_probe::details::CodecDetails;
use cc_media_probe::{MediaReport, Stream};
use serde_json::{Value, json};

use crate::fixtures::{report, stream, with};

pub(super) fn reads(report: &Value) -> bool {
  serde_json::from_value::<MediaReport>(report.clone()).is_ok()
}

pub(super) fn reads_stream(stream: &Value) -> bool {
  serde_json::from_value::<Stream>(stream.clone()).is_ok()
}

/// A report of that format with those streams.
pub(super) fn report_of(format: &str, streams: &[&Value]) -> Value {
  let streams = streams.iter().map(|stream| (*stream).clone()).collect();
  with(with(report("1.0"), "format", json!(format)), "streams", streams)
}

/// A reason of the headers of that stream.
pub(super) fn headers(index: usize, reason: &Value) -> Value {
  json!({ "part": "headers", "stream": index, "reason": reason })
}

/// The report with its headers cut short at stream 0 by the input's end, kept and first.
fn headers_cut(mut report: Value) -> Value {
  let truncated = headers(0, &json!({ "kind": "truncated_input" }));
  report["completeness"]["headers"] = json!("incomplete");
  report["completeness"]["reasons"] = json!([truncated]);
  report["completeness"]["record"]["first_reasons"] = json!([truncated]);
  report
}

/// That stream, with its header cut short by that reason before any field was read.
fn cut(stream: Value, reason: &Value) -> Value {
  with(
    stream,
    "header_status",
    json!({ "state": "not_found_within_budget", "reason": reason }),
  )
}

/// The information of an H.264 codec whose candidates are of those descriptions.
fn candidates(indexes: &[u64], every: bool) -> Value {
  let identifier = json!({ "namespace": "iso_sample_entry", "value": "61766331" });
  let candidates: Vec<Value> = indexes
    .iter()
    .map(|index| json!({ "sample_description_index": index, "codec": "h264", "raw_identifiers": [identifier] }))
    .collect();
  let mut codec = json!({ "has_every_candidate": every, "raw_identifiers": vec![identifier; indexes.len()] });
  codec["candidates"] = Value::Array(candidates);
  if every && !indexes.is_empty() {
    codec["codec"] = json!("h264");
  }
  codec
}

#[test]
fn a_missing_description_leaves_the_header_state_not_final() {
  // The review's case: an MP4 stream without every candidate and without one, beside a parsed header.
  let missing = with(stream(0, "video"), "codec", candidates(&[], false));
  assert!(!reads_stream(&missing));
  assert!(!reads(&report_of("mp4", &[&missing])));
  let truncated = json!({ "kind": "truncated_input" });
  let missing = cut(missing, &truncated);
  assert!(reads_stream(&missing));
  assert!(reads(&headers_cut(report_of("mp4", &[&missing]))));
  // A state of a newer version is not final.
  assert!(reads_stream(&with(
    missing,
    "header_status",
    json!({ "state": "decoded" })
  )));
}

#[test]
fn a_protected_header_needs_a_protection() {
  let protected = with(stream(0, "audio"), "header_status", json!({ "state": "protected" }));
  assert!(!reads_stream(&protected));
  let protection =
    json!({ "declarations": [], "fully_examined": false, "has_sample_descriptions": false, "sample_descriptions": [] });
  assert!(reads_stream(&with(protected, "protection", protection)));
}

#[test]
fn a_header_states_reason_finds_its_counter_and_is_kept_first_or_counted() {
  let truncated = json!({ "kind": "truncated_input" });
  let limited = json!({ "kind": "limit_exhausted", "limit": "bytes_read" });
  let cut_streams = report_of(
    "matroska",
    &[&cut(stream(0, "video"), &truncated), &cut(stream(1, "audio"), &limited)],
  );
  let with_record = |kept: Value, exhausted: &[&str], omitted: &str| {
    let mut report = headers_cut(cut_streams.clone());
    report["completeness"]["reasons"] = kept;
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = exhausted.iter().map(|limit| json!(limit)).collect();
    record["first_stopped"] = exhausted
      .iter()
      .map(|limit| json!({ "limit": limit, "part": "headers" }))
      .collect();
    record["omitted_reasons"] = json!(omitted);
    report
  };
  let first = || headers(0, &truncated);
  let both = || json!([first(), headers(1, &limited)]);
  assert!(reads(&with_record(both(), &["bytes_read"], "0")));
  // The review's case: a header stopped by the read limit beside no exhausted limit, with only the input's end kept.
  assert!(!reads(&with_record(json!([first()]), &[], "0")));
  // The limit is exhausted, and the reason was neither kept nor counted.
  assert!(!reads(&with_record(json!([first()]), &["bytes_read"], "0")));
  assert!(reads(&with_record(
    json!([first()]),
    &["bytes_read", "retained_data"],
    "1"
  )));
  // Neither kept: the first is counted among the first reasons that the kept ones lack, and the second once more.
  assert!(!reads(&with_record(json!([]), &["bytes_read", "retained_data"], "1")));
  assert!(reads(&with_record(json!([]), &["bytes_read", "retained_data"], "2")));
  // The read limit stopped the headers, so the record pairs it, as the maintainer chose at the fifth review of that
  // part; the retained data, which only kept a reason from being stored, needs no pair.
  let mut unpaired = with_record(json!([first()]), &["bytes_read", "retained_data"], "1");
  unpaired["completeness"]["record"]["first_stopped"] = json!([{ "limit": "retained_data", "part": "headers" }]);
  assert!(!reads(&unpaired));
  unpaired["completeness"]["record"]["first_stopped"] = json!([{ "limit": "bytes_read", "part": "headers" }]);
  assert!(reads(&unpaired));
  // A state of a newer version is not checked.
  let mut newer = with_record(json!([first()]), &[], "0");
  newer["streams"][1]["header_status"] = json!({ "state": "decoded", "reason": limited });
  assert!(reads(&newer));
}

#[test]
fn a_codec_candidate_names_a_description_that_its_stream_can_have() {
  let protection = |count: u64| {
    json!({
      "declarations": [],
      "fully_examined": false,
      "has_sample_descriptions": true,
      "sample_description_count": count,
      "sample_descriptions": [],
    })
  };
  let video = |codec: Value| with(stream(0, "video"), "codec", codec);
  let counted = |codec: Value, count: u64| with(video(codec), "protection", protection(count));
  assert!(reads(&report_of("mp4", &[&video(candidates(&[1, 2], true))])));
  assert!(reads(&report_of("mp4", &[&counted(candidates(&[1, 2], true), 2)])));
  // The review's cases: a candidate of description 2 in a Matroska stream, and in an MP4 stream that declares one.
  assert!(!reads(&report_of("matroska", &[&video(candidates(&[2], true))])));
  assert!(!reads(&report_of("mp4", &[&counted(candidates(&[2], true), 1)])));
  // A stream of a format without sample descriptions misses no candidate, since it has none.
  let missing = cut(video(candidates(&[], false)), &json!({ "kind": "truncated_input" }));
  assert!(reads(&headers_cut(report_of("mp4", &[&missing]))));
  assert!(!reads(&headers_cut(report_of("matroska", &[&missing]))));
  // A format of a newer version is not checked.
  assert!(reads(&report_of("future_format", &[&video(candidates(&[2], true))])));
}

/// An audio stream of FLAC whose header has that status, with details of those members.
fn flac(status: &Value, members: &Value) -> Value {
  codec_header("flac", status, members)
}

pub(super) fn codec_header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": codec, "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "audio"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", details)
}

#[test]
fn flac_details_agree_with_the_header_state() {
  let whole = json!({
    "minimum_block_size": 4096, "maximum_block_size": 4096, "minimum_frame_size": 15, "maximum_frame_size": 15,
    "sample_rate": 44100, "number_of_channels_minus_one": 1, "bits_per_sample_minus_one": 15,
    "total_interchannel_samples": "1", "md5_checksum": "3e84b41807dc690307586a3dad1a2e0f",
  });
  let cut = json!({ "minimum_block_size": 4096 });
  let other_version = json!({ "configuration_version": 1 });
  let version_zero = json!({ "configuration_version": 0 });
  let flags_after = json!({ "configuration_version": 1, "configuration_flags": 0 });
  let none = json!({});
  let truncated = json!({ "kind": "truncated_input" });
  let parsed = json!({ "state": "parsed" });
  let unsupported = json!({ "state": "identified", "identification": "unsupported_version" });
  let partially = json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": truncated });
  let malformed = json!({ "state": "malformed", "reason": { "kind": "damaged_structure" } });
  let not_found = json!({ "state": "not_found_within_budget", "reason": truncated });
  let not_attempted = json!({ "state": "not_attempted" });
  let pending = json!({ "state": "identified", "identification": "pending_parser" });
  // The review's case: version 0, its flags and a streaminfo field beside an unsupported version.
  let decoded = json!({ "configuration_version": 0, "configuration_flags": 0, "minimum_block_size": 4096 });
  assert!(!reads_stream(&flac(&unsupported, &decoded)));
  let cases = [
    (&parsed, &whole, true),
    (&parsed, &cut, false),
    (&parsed, &none, false),
    (&unsupported, &other_version, true),
    (&unsupported, &none, false),
    (&unsupported, &cut, false),
    (&unsupported, &version_zero, false),
    (&unsupported, &flags_after, false),
    (&partially, &cut, true),
    (&partially, &none, false),
    (&partially, &other_version, true),
    (&malformed, &cut, true),
    (&malformed, &none, true),
    (&malformed, &other_version, true),
    (&not_found, &none, true),
    (&not_found, &cut, false),
    (&not_found, &other_version, false),
    (&not_attempted, &none, true),
    (&not_attempted, &cut, false),
    (&pending, &cut, false),
  ];
  for (status, members, expected) in cases {
    assert_eq!(reads_stream(&flac(status, members)), expected, "{status} {members}");
  }
  // A state or an identification of a newer version is not checked.
  let newer = json!({ "state": "decoded" });
  assert!(reads_stream(&flac(&newer, &cut)));
  let licensed = json!({ "state": "identified", "identification": "licensed" });
  assert!(reads_stream(&flac(&licensed, &cut)));
}

/// A report of version 1.1, which a newer writer wrote, of an MP4 file whose one stream is of FLAC, its header of that
/// status, with details of those members.
fn newer_report(status: &Value, members: &Value) -> Value {
  let streams = json!([flac(status, members)]);
  with(with(report("1.1"), "format", json!("mp4")), "streams", streams)
}

#[test]
fn a_newer_writer_reports_the_fields_of_a_configuration_version_that_it_reads() {
  // A writer of version 1.1 that reads the FLAC-specific box's version 1 parses the header and reports its fields
  // under the same kind; the binding keeps another version for incompatible changes (`xiph-flac-in-isobmff` 3.3.2),
  // so a reader of the same major checks only their forms, as the maintainer chose at the review of revision 163 of
  // plan Phase 4, task 1, and writes them back unchanged.
  let fields = json!({
    "configuration_version": 1, "configuration_flags": 0, "minimum_block_size": 4096, "maximum_block_size": 4096,
    "minimum_frame_size": 15, "maximum_frame_size": 15, "sample_rate": 44100, "number_of_channels_minus_one": 1,
    "bits_per_sample_minus_one": 15, "total_interchannel_samples": "1",
    "md5_checksum": "3e84b41807dc690307586a3dad1a2e0f", "channel_mask": 3,
  });
  let written = newer_report(&json!({ "state": "parsed" }), &fields);
  let read: MediaReport = serde_json::from_value(written.clone()).unwrap();
  let Some(CodecDetails::Flac(flac)) = read.streams()[0].codec_details() else {
    panic!("the details of FLAC")
  };
  assert_eq!(
    (flac.configuration_version(), flac.sample_rate(), flac.channel_mask()),
    (Some(1), Some(44100), Some(3))
  );
  let again = serde_json::to_value(&read).unwrap();
  assert_eq!(
    again["streams"][0]["codec_details"],
    written["streams"][0]["codec_details"]
  );
  // A member that this version does not define, such as a field that only version 1 gives, is ignored and not
  // written back, as in every record of a known kind (`json-output.md` sections 2, 8.1 and 9), which the review of
  // revision 164 of that task asked that guide to state.
  let mut extended = written.clone();
  extended["streams"][0]["codec_details"]["future_field"] = json!(7);
  let read: MediaReport = serde_json::from_value(extended).unwrap();
  let again = serde_json::to_value(&read).unwrap();
  assert_eq!(
    again["streams"][0]["codec_details"],
    written["streams"][0]["codec_details"]
  );
  // Cut short or malformed in that version, with fields that version 0's layout never gives together.
  let truncated = json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": { "kind": "truncated_input" } });
  let unordered = json!({ "configuration_version": 1, "md5_checksum": "3e84b41807dc690307586a3dad1a2e0f" });
  let mut cut = headers_cut(newer_report(&truncated, &unordered));
  cut["completeness"]["record"]["first_reasons"][0]["stream"] = json!(0);
  assert!(reads(&cut));
  let malformed = json!({ "state": "malformed", "reason": { "kind": "damaged_structure" } });
  let mut broken = newer_report(&malformed, &json!({ "configuration_version": 1, "sample_rate": 44100 }));
  let damaged = headers(0, &json!({ "kind": "damaged_structure" }));
  broken["completeness"]["headers"] = json!("incomplete");
  broken["completeness"]["reasons"] = json!([damaged]);
  broken["completeness"]["record"]["first_reasons"] = json!([damaged]);
  assert!(reads(&broken));
  // Each field keeps its form beside another version, so a sample rate beyond its 20 bits is refused.
  let beyond = json!({ "configuration_version": 1, "sample_rate": 1_048_576 });
  assert!(!reads(&newer_report(&json!({ "state": "parsed" }), &beyond)));
  // A writer of version 1.1 that reports `unsupported_version` stopped after the version byte, which that reader
  // still checks: the version alone, other than 0.
  let unsupported = json!({ "state": "identified", "identification": "unsupported_version" });
  assert!(reads(&newer_report(
    &unsupported,
    &json!({ "configuration_version": 2 })
  )));
  for members in [
    json!({ "configuration_version": 2, "configuration_flags": 0 }),
    json!({ "configuration_version": 2, "minimum_block_size": 4096 }),
    json!({ "configuration_version": 0 }),
    fields,
  ] {
    assert!(!reads(&newer_report(&unsupported, &members)), "{members}");
  }
}

#[test]
fn the_audio_header_kinds_follow_their_versions_and_their_streams() {
  let unsupported = json!({ "state": "identified", "identification": "unsupported_version" });
  let parsed = json!({ "state": "parsed" });
  let cut = json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": { "kind": "truncated_input" } });
  for (kind, prefix, future, extra) in [
    (
      "opus",
      json!({"version": 1}),
      json!({"version": 16}),
      "output_channel_count",
    ),
    (
      "opus",
      json!({"configuration_version": 0}),
      json!({"configuration_version": 1}),
      "pre_skip",
    ),
    ("vorbis", json!({"version": 0}), json!({"version": 1}), "audio_channels"),
    (
      "alac",
      json!({"frame_length": 4096}),
      json!({"frame_length": 4096, "compatible_version": 1}),
      "bit_depth",
    ),
    (
      "alac",
      json!({"wrapper_version": 0}),
      json!({"wrapper_version": 1}),
      "wrapper_flags",
    ),
    (
      "pcm",
      json!({"data_format": "6c70636d", "sound_version": 2}),
      json!({"data_format": "6c70636d", "sound_version": 3}),
      "audio_channels",
    ),
    (
      "pcm",
      json!({"data_format": "6970636d", "configuration_version": 0}),
      json!({"data_format": "6970636d", "configuration_version": 1}),
      "format_flags",
    ),
  ] {
    assert!(reads_stream(&codec_header(kind, &cut, &prefix)));
    assert!(!reads_stream(&codec_header(kind, &parsed, &prefix)));
    assert!(!reads_stream(&codec_header(kind, &unsupported, &prefix)));
    assert!(reads_stream(&codec_header(kind, &unsupported, &future)));
    let extended = with(future, extra, json!(7));
    assert!(!reads_stream(&codec_header(kind, &unsupported, &extended)));
    let mut later = codec_header(kind, &parsed, &extended);
    let read = serde_json::from_value::<Stream>(later.clone()).unwrap();
    assert_eq!(
      serde_json::to_value(read).unwrap()["codec_details"],
      later["codec_details"]
    );
    later["codec"]["codec"] = json!("flac");
    assert!(!reads_stream(&later));
  }
}

#[test]
fn audio_details_check_table_lengths_field_widths_and_alternative_forms() {
  let parsed = json!({ "state": "parsed" });
  let opus = json!({
    "version": 1, "output_channel_count": 4, "pre_skip": 312, "input_sample_rate": 44100,
    "output_gain": -256, "channel_mapping_family": 3, "stream_count": 1, "coupled_count": 1,
    "demixing_matrix_rows": 4, "demixing_matrix_columns": 2
  });
  assert!(reads_stream(&codec_header("opus", &parsed, &opus)));
  for (name, value) in [
    ("configuration_version", json!(0)),
    ("demixing_matrix_columns", json!(1)),
    ("demixing_matrix_rows", json!(3)),
    ("channel_mapping", json!("00010203")),
    ("channel_mapping_family", json!(1)),
    ("output_gain", json!(32768)),
  ] {
    assert!(!reads_stream(&codec_header(
      "opus",
      &parsed,
      &with(opus.clone(), name, value)
    )));
  }
  let future = with(opus.clone(), "channel_mapping_family", json!(240));
  assert!(reads_stream(&codec_header("opus", &parsed, &future)));
  let invalid = with(future.clone(), "demixing_matrix_columns", json!(3));
  assert!(!reads_stream(&codec_header("opus", &parsed, &invalid)));
  let mixed = with(future.clone(), "channel_mapping", json!("00010001"));
  assert!(!reads_stream(&codec_header("opus", &parsed, &mixed)));
  let mut prefix = future;
  for key in ["demixing_matrix_rows", "demixing_matrix_columns"] {
    prefix.as_object_mut().unwrap().remove(key);
  }
  let custom = with(prefix.clone(), "future_table", json!("ff"));
  assert!(reads_stream(&codec_header("opus", &parsed, &custom)));
  let wide = with(custom, "stream_count", json!(256));
  assert!(!reads_stream(&codec_header("opus", &parsed, &wide)));
  for (table, valid) in [("00010001", true), ("00", false)] {
    let fields = with(prefix.clone(), "channel_mapping", json!(table));
    assert_eq!(reads_stream(&codec_header("opus", &parsed, &fields)), valid);
  }
  for key in ["stream_count", "coupled_count"] {
    prefix.as_object_mut().unwrap().remove(key);
  }
  assert!(reads_stream(&codec_header("opus", &parsed, &prefix)));
  let wave = json!({
    "format_tag": "65534", "channels": 2, "samples_per_second": 48000, "average_bytes_per_second": 288_000,
    "block_alignment": 6, "bits_per_sample": 24, "extra_size": 22, "samples": 20, "channel_mask": 3,
    "subformat": "0100000000001000800000aa00389b71",
    "extra_format_bytes": "1400030000000100000000001000800000aa00389b71"
  });
  assert!(reads_stream(&codec_header("pcm", &parsed, &wave)));
  for (name, value) in [
    ("extra_size", json!(21)),
    ("samples", json!(24)),
    ("channel_mask", json!(1)),
    ("subformat", json!("0300000000001000800000aa00389b71")),
    ("data_format", json!("6970636d")),
    ("sound_version", json!(0)),
  ] {
    assert!(!reads_stream(&codec_header(
      "pcm",
      &parsed,
      &with(wave.clone(), name, value)
    )));
  }
  let cut = json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": { "kind": "truncated_input" } });
  assert!(!reads_stream(&codec_header(
    "vorbis",
    &cut,
    &json!({"version": 0, "audio_sample_rate": 48000})
  )));
  let invalid = json!({"wrapper_version": 0, "wrapper_flags": 16_777_216});
  assert!(!reads_stream(&codec_header("alac", &cut, &invalid)));
}

#[test]
fn an_exact_audio_clock_belongs_to_the_stream_and_excludes_a_normalized_rate() {
  let cut = json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": { "kind": "truncated_input" } });
  let fields = json!({
    "data_format": "6c70636d", "sound_version": 2, "revision_level": 0, "vendor": 0,
    "always_3": 3, "always_16": 16, "always_minus_2": -2, "always_0": 0, "always_65536": 65536,
    "structure_size": 72, "audio_sample_rate": {"width": "double", "bits": "4340000000000000"},
    "exact_values": [{
      "field": "sample_rate", "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0,
      "numerator": "9007199254740992", "denominator": "1",
      "inputs": [{"name": "audio_sample_rate_bits", "value": "4845873199050653696"}]
    }]
  });
  let mut value = codec_header("pcm", &cut, &fields);
  assert!(reads_stream(&value));
  value["index"] = json!(1);
  assert!(!reads_stream(&value));
  value["index"] = json!(0);
  value["audio"] = json!({"sample_rate": {"numerator": 48000, "denominator": 1}, "sample_rate_provenance": "declared"});
  assert!(!reads_stream(&value));
  value["codec_details"]["exact_values"] = json!([]);
  assert!(!reads_stream(&value));
  value["codec_details"]["audio_sample_rate"]["bits"] = json!("40e7700000000000");
  assert!(reads_stream(&value));
}
