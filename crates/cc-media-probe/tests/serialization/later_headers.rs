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

//! Headers of another form that a later phase reads for a codec whose details this version knows (JSON guide section 9;
//! plan Phase 8, task 2), as the review of revision 276 of the plan asked, which read such details refused for 28 of
//! the 29 kinds. A later version keeps their fields in members of their own, so that no member that this version knows
//! is there, and this version reads the details beside any header state but that of a header which the report could not
//! keep. Where a stream has headers of both forms, a reason for what the other lacks stands against the part that holds
//! it, as the review of revision 277 asked: the companions for a companion, and discovery for the probed file itself,
//! whatever cut it, the per-stream header limit among them, as the review of revision 278 asked.

use cc_media_probe::MediaReport;
use serde_json::{Value, json};

use crate::ac3::{parsed, truncated, unsupported};
use crate::fixtures::{primary_source, stream, with, without};
use crate::given::{Verdict, gives_stream, verdict};
use crate::stream_records::{headers, reads_stream, report_of};
use crate::vp::malformed;

/// Each kind of codec details, with its stream's kind and codec, and the lists that it writes when empty.
pub(super) const KINDS: [(&str, &str, &str, &[&str]); 29] = [
  ("flac", "audio", "flac", &[]),
  ("aac", "audio", "aac", &[]),
  ("mpeg_audio", "audio", "mpeg_audio", &[]),
  ("ac3", "audio", "ac3", &[]),
  ("enhanced_ac3", "audio", "enhanced_ac3", &["substreams"]),
  ("truehd", "audio", "truehd", &[]),
  ("dts", "audio", "dts", &["presentations", "assets"]),
  (
    "ac4",
    "audio",
    "ac4",
    &["presentations", "substream_groups", "substreams", "targets"],
  ),
  ("audio_specific_configuration", "audio", "unknown", &[]),
  ("opus", "audio", "opus", &[]),
  ("vorbis", "audio", "vorbis", &[]),
  ("alac", "audio", "alac", &[]),
  ("pcm", "audio", "pcm", &[]),
  ("vp8", "video", "vp8", &[]),
  ("vp9", "video", "vp9", &[]),
  ("av1", "video", "av1", &["operating_points"]),
  ("prores", "video", "prores", &[]),
  ("motion_jpeg", "video", "motion_jpeg", &["components"]),
  ("mpeg_video", "video", "mpeg2_video", &[]),
  ("dv", "video", "dv", &[]),
  ("ffv1", "video", "ffv1", &[]),
  (
    "h264",
    "video",
    "h264",
    &["sequence_parameter_sets", "picture_parameter_sets"],
  ),
  (
    "h265",
    "video",
    "h265",
    &[
      "configuration_arrays",
      "video_parameter_sets",
      "sequence_parameter_sets",
      "picture_parameter_sets",
    ],
  ),
  (
    "h266",
    "video",
    "h266",
    &[
      "video_parameter_sets",
      "sequence_parameter_sets",
      "picture_parameter_sets",
    ],
  ),
  ("three_gpp_timed_text", "subtitle", "three_gpp_timed_text", &["fonts"]),
  ("webvtt", "subtitle", "webvtt", &["style_blocks", "regions"]),
  ("vobsub", "subtitle", "vobsub", &["palette", "settings"]),
  ("pgs", "subtitle", "pgs", &[]),
  ("dvb_subtitle", "subtitle", "dvb_subtitle", &[]),
];

pub(super) fn protected() -> Value {
  json!({ "state": "protected" })
}

pub(super) fn not_found() -> Value {
  json!({ "state": "not_found_within_budget", "reason": { "kind": "truncated_input" } })
}

/// A stream of the codec of that kind, in packets that are encrypted, whose header has `status` and whose details have
/// the kind's empty lists and `members`.
pub(super) fn header(kind: &str, status: &Value, members: &Value) -> Value {
  let (_, stream_kind, codec, lists) = KINDS.iter().find(|(known, ..)| *known == kind).expect("a known kind");
  let mut details = json!({ "kind": kind, "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for list in *lists {
    details[list] = json!([]);
  }
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, stream_kind), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  stream["protection"] = json!({
    "declarations": [{ "scope": "packets" }],
    "fully_examined": true,
    "has_sample_descriptions": false,
    "sample_descriptions": [],
  });
  with(stream, "codec_details", details)
}

/// A report of that format of `stream`, its headers cut short where the stream's state has a reason.
pub(super) fn report_with(format: &str, stream: &Value) -> Value {
  let mut report = report_of(format, &[stream]);
  if let Some(reason) = stream["header_status"].get("reason") {
    let reasons = json!([headers(0, reason)]);
    report["completeness"]["headers"] = json!("incomplete");
    report["completeness"]["reasons"] = reasons.clone();
    report["completeness"]["record"]["first_reasons"] = reasons;
  }
  report
}

#[test]
fn a_kind_without_a_known_member_reads_beside_every_header_state() {
  let states = [
    parsed(),
    json!({ "state": "partially_parsed_by_design" }),
    truncated(),
    malformed(),
    unsupported(),
    protected(),
    not_found(),
    json!({ "state": "not_attempted" }),
  ];
  for (kind, ..) in KINDS {
    for status in &states {
      let later = header(kind, status, &json!({ "a_later_form": { "size": 1 } }));
      assert!(gives_stream(&later), "{kind} {status}");
    }
    // A known member that is missing is no later form where the kind always writes it.
    for list in KINDS.iter().find(|(known, ..)| *known == kind).unwrap().3 {
      let mut incomplete = header(kind, &parsed(), &json!({}));
      incomplete["codec_details"] = without(incomplete["codec_details"].clone(), list);
      assert!(!reads_stream(&incomplete), "{kind} {list}");
    }
  }
}

#[test]
fn the_other_forms_of_known_headers_that_later_phases_read_are_taken() {
  let services = json!({
    "services": [{
      "language": "eng", "subtitling_type": 16, "composition_page_identifier": "1", "ancillary_page_identifier": "2"
    }]
  });
  let transport = "mpeg_transport_stream";
  let program = "mpeg_program_stream";
  for (format, kind, status, members) in [
    // Phase 10: a DVD sub-picture unit, a DVD LPCM header, the control header of Opus and AC-4's sync frame
    (
      program,
      "vobsub",
      parsed(),
      json!({ "sub_picture_size": 1024, "control_sequence_offset": 400 }),
    ),
    (
      program,
      "vobsub",
      truncated(),
      json!({ "sub_picture_size": 1024, "control_sequence_offset": 400 }),
    ),
    (
      program,
      "pcm",
      parsed(),
      json!({ "quantization_word_length": 0, "audio_sampling_frequency": 0, "disc_channel_count_minus_one": 1 }),
    ),
    (
      transport,
      "opus",
      parsed(),
      json!({ "access_unit_size": 960, "start_trim": 312 }),
    ),
    (transport, "ac4", parsed(), json!({ "sync_frame_bitstream_version": 2 })),
    // The subtitling descriptor of a DVB stream, whose segments are encrypted, come late or are cut short
    (transport, "dvb_subtitle", parsed(), services.clone()),
    (transport, "dvb_subtitle", protected(), services.clone()),
    (transport, "dvb_subtitle", not_found(), services.clone()),
    (transport, "dvb_subtitle", truncated(), services),
    // Phase 9: the mapping header of FLAC in Ogg, of a version that its reader does not know
    ("ogg", "flac", unsupported(), json!({ "mapping_major_version": 2 })),
    // Phase 11: the header of an ADIF file
    ("adif", "aac", parsed(), json!({ "adif_bit_rate": 128_000 })),
  ] {
    let written = report_with(format, &header(kind, &status, &members));
    let read: MediaReport =
      serde_json::from_value(written.clone()).unwrap_or_else(|error| panic!("{format} {kind} {status}: {error}"));
    // Read and written again, the report lacks the members that this version does not know, and it still reads.
    let again = serde_json::to_value(&read).unwrap();
    let known = report_with(format, &header(kind, &status, &json!({})));
    assert_eq!(again, known, "{format} {kind} {status}");
    serde_json::from_value::<MediaReport>(again).unwrap_or_else(|error| panic!("{format} {kind} {status}: {error}"));
  }
}

#[test]
fn a_known_member_belongs_to_the_form_that_gives_it_now() {
  // The page of a descriptor in the member of a page composition segment, which no such segment gives alone, and no
  // header at all where its state says that none was read.
  let page = json!({ "composition_page_identifier": "1" });
  for (status, refused) in [
    (parsed(), Verdict::Later),
    (protected(), Verdict::Malformed),
    (not_found(), Verdict::Malformed),
  ] {
    let report = report_with("mpeg_transport_stream", &header("dvb_subtitle", &status, &page));
    assert_eq!(verdict::<MediaReport>(&report), refused, "{status}");
  }
  // The new members beside a known one change nothing for it.
  let sizes = json!({ "frame_width": 720, "frame_height": 480, "sub_picture_size": 1024 });
  assert!(gives_stream(&header("vobsub", &parsed(), &sizes)));
  assert!(!gives_stream(&header("vobsub", &truncated(), &sizes)));
}

/// The members of a VobSub index that was read whole, and of a sub-picture packet that was read in part.
fn index_members() -> Value {
  json!({ "frame_width": 720, "frame_height": 480, "sub_picture_size": 1024 })
}

/// A report of such an index beside the data file that holds the packet, the header in that state.
fn index_with_its_data_file(status: &Value) -> Value {
  let mut report = report_of(
    "vobsub",
    &[&without(header("vobsub", status, &index_members()), "protection")],
  );
  report["external_references"] = json!([{
    "kind": "expected_companion", "identifier": "movie", "location": "movie.sub", "role": "vobsub_data"
  }]);
  report["sources"] = json!([
    primary_source(),
    {
      "identifier": "1", "role": "vobsub_data", "outcome": "opened", "bytes_read": 4096,
      "attempted_identity": { "identifier": "movie", "requested_name": "movie.sub" }
    },
  ]);
  report["usage"]["bytes_read"] = json!(4096);
  report["usage"]["companion_requests"] = json!(1);
  report["usage"]["sources_opened"] = json!(1);
  report["completeness"]["companions"] = json!("complete");
  report
}

/// The report whose part falls short for the reason, which names the part and what it stands against, with that status
/// of the part and the limit that the reason names, if any.
fn falling_short(mut report: Value, status: &str, reason: &Value) -> Value {
  let part = reason["part"].as_str().unwrap();
  report["completeness"][part] = json!(status);
  report["completeness"]["reasons"] = json!([reason]);
  report["completeness"]["record"]["first_reasons"] = json!([reason]);
  if let Some(limit) = reason["reason"].get("limit") {
    report["completeness"]["record"]["exhausted"] = json!([limit]);
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": part }]);
  }
  report
}

#[test]
fn what_the_other_form_lacks_is_a_reason_of_the_part_that_holds_it() {
  for cause in [
    json!({ "kind": "truncated_input" }),
    json!({ "kind": "damaged_structure" }),
    json!({ "kind": "limit_exhausted", "limit": "work_units" }),
    json!({ "kind": "limit_exhausted", "limit": "header_bytes_per_stream" }),
  ] {
    // The packet of the data file, which the companions hold: the reason names the stream of the packet too, since a
    // data file can hold several, as the review of revision 279 asked.
    let beside = json!({ "part": "companions", "stream": 0, "source_identifier": "1", "reason": cause });
    // That of a track that holds both forms in the probed file, which discovery holds, as a later sample description.
    let within = json!({ "part": "discovery", "stream": 0, "reason": cause });
    let track = report_with("ogg", &header("vobsub", &parsed(), &index_members()));
    for report in [
      falling_short(index_with_its_data_file(&parsed()), "cut_short", &beside),
      falling_short(track, "incomplete", &within),
    ] {
      let read: MediaReport = serde_json::from_value(report.clone()).unwrap_or_else(|error| panic!("{cause}: {error}"));
      assert!(!read.completeness().is_complete(), "{cause}");
      assert!(read.streams()[0].header_status().is_parsed(), "{cause}");
      // The report reads back but for the packet's member, which this version does not know.
      let mut known = report;
      let details = known["streams"][0]["codec_details"].as_object_mut().unwrap();
      assert!(details.remove("sub_picture_size").is_some(), "{cause}");
      assert_eq!(serde_json::to_value(&read).unwrap(), known, "{cause}");
    }
  }
}

/// A data file that was not read has one reason, which names its request and no stream, however many languages the
/// index declares, as the review of plan revision 280 asked, and the streams of the index, read whole, stay parsed.
/// Their details hold what the index gave and no member of a packet, as the review of revision 281 asked.
#[test]
fn a_companion_that_was_not_read_has_one_reason_that_names_no_stream() {
  let reason = json!({ "part": "companions", "source_identifier": "1", "reason": { "kind": "companion_not_found" } });
  let mut report = falling_short(index_with_its_data_file(&parsed()), "cut_short", &reason);
  let details = report["streams"][0]["codec_details"].take();
  report["streams"][0]["codec_details"] = without(details, "sub_picture_size");
  let second = with(report["streams"][0].clone(), "index", json!(1));
  report["streams"].as_array_mut().unwrap().push(second);
  report["sources"][1] = json!({
    "identifier": "1", "role": "vobsub_data", "outcome": "not_found",
    "attempted_identity": { "identifier": "movie", "requested_name": "movie.sub" },
    "reason": { "kind": "companion_not_found" }
  });
  report["usage"]["bytes_read"] = json!(0);
  report["usage"]["sources_opened"] = json!(0);
  let read: MediaReport = serde_json::from_value(report.clone()).expect("a data file that was not found");
  assert_eq!(serde_json::to_value(&read).unwrap(), report);
  assert!(read.streams().iter().all(|stream| stream.header_status().is_parsed()));
  assert!(!read.completeness().is_complete());
  let [reason] = read.completeness().reasons() else {
    panic!("one reason for one companion");
  };
  assert_eq!(reason.stream(), None);
  assert!(reason.source_identifier().is_some());
}

#[test]
fn what_the_other_form_lacks_is_no_reason_of_the_headers() {
  let report = |status: &Value| {
    let reason = headers(0, &json!({ "kind": "truncated_input" }));
    falling_short(index_with_its_data_file(status), "incomplete", &reason)
  };
  // A final state has no reason of the headers, and an index that was read whole is not cut.
  let refused = serde_json::from_value::<MediaReport>(report(&parsed())).expect_err("a reason of the headers");
  let message = "a report's headers status disagrees with the header states of its streams";
  assert!(refused.to_string().starts_with(message), "{refused}");
  assert_eq!(verdict::<MediaReport>(&report(&truncated())), Verdict::Later);
}

#[test]
fn a_header_that_the_report_could_not_keep_leaves_no_later_form_either() {
  let exhausted = |limit: &str| json!({ "kind": "limit_exhausted", "limit": limit });
  let short = |limit: &str| json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": exhausted(limit) });
  let services = json!({ "services": [{ "composition_page_identifier": "1" }] });
  // As the state's own reason, which a stream read alone tells.
  let lost = header("dvb_subtitle", &short("retained_data"), &services);
  assert!(!reads_stream(&lost));
  assert!(gives_stream(&without(lost, "codec_details")));
  // As a second reason beside the limit that had cut the header, which only the report tells.
  let cut = header("dvb_subtitle", &short("work_units"), &services);
  let mut report = report_with("ogg", &cut);
  let work = headers(0, &exhausted("work_units"));
  report["completeness"]["record"]["exhausted"] = json!(["retained_data", "work_units"]);
  report["completeness"]["record"]["first_stopped"] = json!([
    { "limit": "retained_data", "part": "headers" },
    { "limit": "work_units", "part": "headers" },
  ]);
  report["completeness"]["reasons"] = json!([work, headers(0, &exhausted("retained_data"))]);
  let read = |report: &Value| serde_json::from_value::<MediaReport>(report.clone());
  assert!(read(&report).is_err());
  report["streams"][0] = without(cut.clone(), "codec_details");
  read(&report).expect("the stream without its details");
  // The work units alone leave what the container states.
  let mut kept = report_with("ogg", &cut);
  kept["completeness"]["record"]["exhausted"] = json!(["work_units"]);
  kept["completeness"]["record"]["first_stopped"] = json!([{ "limit": "work_units", "part": "headers" }]);
  read(&kept).expect("the services beside a header that the work units cut");
}

#[test]
fn a_new_header_can_supply_known_fields_after_its_own_members_are_ignored() {
  let integer = json!({"sample_format": {"encoding": "integer"}, "sample_format_provenance": "bitstream"});
  let objects = json!({"immersive": {"kinds": ["objects"]}, "immersive_provenance": "bitstream"});
  let sampling = json!({
    "frame_rate_mode": "constant", "bit_depth": {"common": 12, "components": []}, "bit_depth_provenance": "bitstream"
  });
  for (kind, section, fields) in [
    ("pcm", "audio", &integer),
    ("ac4", "audio", &objects),
    ("truehd", "audio", &objects),
    ("ffv1", "video", &sampling),
    ("vp8", "video", &sampling),
    ("vp9", "video", &sampling),
    ("motion_jpeg", "video", &sampling),
    ("prores", "video", &sampling),
  ] {
    let extra = match kind {
      "pcm" => json!({"quantization_word_length": 0, "audio_sampling_frequency": 0, "disc_channel_count_minus_one": 1}),
      "ac4" => json!({"sync_frame_bitstream_version": 2}),
      _ => json!({"later_form": 1}),
    };
    let written = |members: &Value, state: &Value| with(header(kind, state, members), section, fields.clone());
    let stream = written(&extra, &parsed());
    let report = report_with("mpeg_program_stream", &stream);
    let read = serde_json::from_value::<MediaReport>(report).unwrap_or_else(|error| panic!("{kind}: {error}"));
    let again = serde_json::to_value(read).unwrap();
    assert_eq!(
      again,
      report_with("mpeg_program_stream", &written(&json!({}), &parsed()))
    );
    serde_json::from_value::<MediaReport>(again).unwrap();
    assert!(!reads_stream(&written(&extra, &malformed())));
  }
}

#[test]
fn a_new_version_does_not_have_to_supply_fields_like_the_old_version() {
  for (kind, extra) in [
    ("pcm", json!({"sound_version": 3, "data_format": "6c70636d"})),
    ("flac", json!({"configuration_version": 1})),
    ("ac4", json!({"dsi_version": 2})),
  ] {
    let mut later = header(kind, &parsed(), &extra);
    later["audio"] = json!({"sample_format": {"encoding": "integer"}, "sample_format_provenance": "bitstream"});
    assert!(gives_stream(&later), "{kind}");
  }
  let mut later = header("ffv1", &parsed(), &json!({"version": 4}));
  later["video"]["bit_depth"] = json!({"common": 12, "components": []});
  later["video"]["bit_depth_provenance"] = json!("bitstream");
  assert!(gives_stream(&later));
}

#[test]
fn a_known_prefix_still_constrains_audio_beside_an_unfamiliar_member() {
  let signal = json!({"immersive": {"kinds": ["objects"]}, "immersive_provenance": "bitstream"});
  let format = json!({"sample_format": {"encoding": "a_law"}, "sample_format_provenance": "bitstream"});
  for (kind, prefix) in [
    ("flac", json!({"minimum_block_size":4096})),
    ("opus", json!({"version":1})),
    ("vorbis", json!({"version":0})),
    ("alac", json!({"frame_length":4096})),
    ("pcm", json!({"sound_version":2, "data_format":"6c70636d"})),
  ] {
    let extra = with(prefix, "future_member", json!(1));
    let stream = header(kind, &truncated(), &extra);
    assert!(gives_stream(&stream), "{kind}");
    for claim in [&signal, &format] {
      assert!(
        !gives_stream(&with(stream.clone(), "audio", claim.clone())),
        "{kind} {claim}"
      );
    }
  }
}

#[test]
fn a_skipped_presentation_can_add_kinds_only_once_and_in_order() {
  let mut stream = crate::ac4::two_presentations();
  let details = &mut stream["codec_details"];
  details["presentations"][0]["immersive"] = json!(true);
  details["presentations"][0]["channel_groups"] = json!(87);
  details["presentations"][1] = json!({"version":2, "size":18});
  details["substream_groups"].as_array_mut().unwrap().pop();
  details["substreams"].as_array_mut().unwrap().pop();
  stream["audio"]["immersive_provenance"] = json!("bitstream");
  for kinds in [
    json!(["height_channels", "objects"]),
    json!([
      "height_channels",
      "future_kind",
      "intermediate_spatial_format",
      "objects"
    ]),
  ] {
    stream["audio"]["immersive"]["kinds"] = kinds;
    crate::ac3::round_trip(&stream);
  }
  // The known presentation signals objects too.
  stream["audio"]["immersive"]["kinds"] = json!(["height_channels"]);
  assert!(!gives_stream(&stream), "{stream}");
  for wrong in [
    json!(["objects", "height_channels"]),
    json!(["height_channels", "height_channels", "objects"]),
    json!(["height_channels", "objects", "intermediate_spatial_format"]),
  ] {
    stream["audio"]["immersive"]["kinds"] = wrong;
    assert!(!reads_stream(&stream), "{stream}");
  }
}
