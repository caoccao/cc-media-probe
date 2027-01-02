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

//! A header whose fields the report could not keep (`api.md` section 5.4, "A header that the report cannot keep"), as
//! the maintainer chose at the review of revision 243 of plan Phase 4, task 8: one read whole is partially parsed for
//! the limit that refused its fields, and one that a limit cut keeps that limit as its reason, beside a second reason of
//! the headers for its stream. As the review of revision 244 asked, which read each of its three cases accepted, the
//! reasons that name a stream follow its state, and a stream whose header the report could not keep holds nothing that
//! the header alone gives.

use cc_media_probe::Stream;
use serde_json::{Value, json};

use crate::fixtures::{stream, with};
use crate::given::gives_stream;
use crate::stream_records::{codec_header, headers, reads, reads_stream, report_of};

/// A reason that names that limit.
fn exhausted(limit: &str) -> Value {
  json!({ "kind": "limit_exhausted", "limit": limit })
}

/// The status of a header partially parsed for `reason`.
fn short(reason: &Value) -> Value {
  json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": reason })
}

/// The review's streams: a video stream whose header was read whole and an audio stream whose header the work units cut,
/// the fields of neither kept.
fn lost_streams() -> [Value; 2] {
  [
    with(stream(0, "video"), "header_status", short(&exhausted("retained_data"))),
    with(stream(1, "audio"), "header_status", short(&exhausted("work_units"))),
  ]
}

/// The reasons of the headers of those streams, in the order recorded.
fn every_reason() -> [Value; 3] {
  let (lost, work) = (exhausted("retained_data"), exhausted("work_units"));
  [headers(0, &lost), headers(1, &work), headers(1, &lost)]
}

/// A report of those two streams, whose headers have the reasons `kept`, `omitted` more counted, and the first of all
/// `first`, beside the retained data exhausted and each limit that a header state or a reason names, which stopped the
/// headers.
fn report(streams: &[Value; 2], kept: &[Value], first: &Value, omitted: &str) -> Value {
  let mut report = report_of("ogg", &[&streams[0], &streams[1]]);
  let named: Vec<&Value> = streams
    .iter()
    .map(|stream| &stream["header_status"])
    .chain(kept)
    .chain([first])
    .map(|holder| &holder["reason"]["limit"])
    .collect();
  let stopping: Vec<&str> = ["working_memory", "retained_data", "work_units"]
    .into_iter()
    .filter(|limit| named.iter().any(|name| *name == limit))
    .collect();
  let completeness = &mut report["completeness"];
  completeness["headers"] = json!("incomplete");
  completeness["reasons"] = json!(kept);
  let record = &mut completeness["record"];
  record["first_reasons"] = json!([first]);
  record["exhausted"] = if stopping.contains(&"working_memory") {
    json!(["working_memory", "retained_data", "work_units"])
  } else {
    json!(["retained_data", "work_units"])
  };
  record["first_stopped"] = stopping
    .iter()
    .map(|limit| json!({ "limit": limit, "part": "headers" }))
    .collect();
  record["omitted_reasons"] = json!(omitted);
  report
}

#[test]
fn a_header_whose_fields_the_report_could_not_keep_reads_beside_its_limits() {
  let (streams, every) = (lost_streams(), every_reason());
  // Stream 0 was read whole and stream 1 cut by the work units, and the report kept the fields of neither.
  assert!(reads(&report(&streams, &every, &every[0], "0")));
  // The retained data, which is full, may hold none of the reasons, which are then counted.
  assert!(reads(&report(&streams, &[], &every[0], "3")));
  // The second reason of stream 1 does not stand in for its first, which its state gives.
  let second_alone = [every[0].clone(), every[2].clone()];
  assert!(!reads(&report(&streams, &second_alone, &every[0], "0")));
  assert!(reads(&report(&streams, &second_alone, &every[0], "1")));
  // The state that the maintainer did not choose, a parsed header beside incomplete headers, is refused.
  let parsed = [stream(0, "video"), stream(1, "audio")];
  assert!(!reads(&report(&parsed, &every, &every[0], "0")));
}

#[test]
fn a_final_header_has_no_reason_of_the_headers() {
  // The review's first case: stream 0 parsed beside its recorded reason, while stream 1 is incomplete.
  let ([_, audio], every) = (lost_streams(), every_reason());
  for state in ["parsed", "partially_parsed_by_design"] {
    let video = with(stream(0, "video"), "header_status", json!({ "state": state }));
    let streams = [video, audio.clone()];
    assert!(!reads(&report(&streams, &every, &every[0], "0")), "{state}");
    // The record's first reason names the stream, though the list keeps no reason, or none of that stream.
    assert!(!reads(&report(&streams, &[], &every[0], "3")), "{state}");
    assert!(!reads(&report(&streams, &every[1..], &every[0], "1")), "{state}");
    // Without a reason that names it, the stream is final beside the other one's shortfall.
    assert!(reads(&report(&streams, &every[1..], &every[1], "0")), "{state}");
  }
}

/// The stream as one of FLAC whose header gave its block size alone, kept in its codec details.
fn detailed(mut stream: Value) -> Value {
  stream["codec"]["codec"] = json!("flac");
  let details = json!({
    "kind": "flac", "conflicts": [], "observed_lower_bounds": [], "exact_values": [], "minimum_block_size": 4096,
  });
  with(stream, "codec_details", details)
}

#[test]
fn a_header_that_the_report_could_not_keep_leaves_no_codec_details() {
  let (streams, every) = (lost_streams(), every_reason());
  let [_, cut] = &streams;
  // The review's second case, as the state of a stream says it, which a stream read alone tells too.
  let lost = with(cut.clone(), "header_status", short(&exhausted("retained_data")));
  assert!(gives_stream(&lost));
  assert!(!reads_stream(&detailed(lost)));
  // And as the second reason of a stream whose header the work units cut, which only the report tells.
  let kept = detailed(cut.clone());
  assert!(gives_stream(&kept));
  let streams = [streams[0].clone(), kept];
  assert!(!reads(&report(&streams, &every, &every[0], "0")));
  assert!(reads(&report(&streams, &every[..2], &every[0], "0")));
  // The working memory can cut a header whose fields are kept, so a state that names it alone does not tell.
  let memory = with(cut.clone(), "header_status", short(&exhausted("working_memory")));
  assert!(gives_stream(&detailed(memory)));
}

#[test]
fn a_header_that_the_report_could_not_keep_leaves_no_field_that_it_alone_gives() {
  let lost = |kind: &str| with(stream(0, kind), "header_status", short(&exhausted("retained_data")));
  let size = json!({ "width": 320, "height": 240 });
  let rational = json!({ "numerator": 1, "denominator": 3 });
  // Each place of a stream that holds a value beside its provenance: the path to its record, the member and a value.
  let cases: [(&str, &[&str], &str, Value); 12] = [
    ("audio", &["audio"], "sample_rate", rational.clone()),
    ("audio", &[], "sample_count", json!(48000)),
    ("video", &["codec"], "level", json!({ "code": "30", "name": "3" })),
    ("video", &["video"], "coded_size", size.clone()),
    ("video", &["video", "color"], "primaries", json!(9)),
    (
      "video",
      &["video", "content_light_level"],
      "maximum_content",
      json!(1000),
    ),
    (
      "video",
      &["video", "mastering_display"],
      "maximum_luminance",
      rational.clone(),
    ),
    (
      "video",
      &["video", "mastering_display", "red"],
      "x_coordinate",
      rational.clone(),
    ),
    (
      "video",
      &["video", "mastering_display", "green"],
      "y_coordinate",
      rational.clone(),
    ),
    (
      "video",
      &["video", "mastering_display", "blue"],
      "x_coordinate",
      rational.clone(),
    ),
    (
      "video",
      &["video", "mastering_display", "white_point"],
      "y_coordinate",
      rational,
    ),
    ("subtitle", &["subtitle"], "canvas_size", size),
  ];
  for (kind, path, member, value) in cases {
    for (provenance, stands) in [("declared", true), ("derived", true), ("bitstream", false)] {
      let mut stream = lost(kind);
      stream["codec"]["codec"] = json!("h264");
      let mut record = &mut stream;
      for name in path {
        if record.get(name).is_none() {
          record[name] = json!({});
        }
        record = &mut record[name];
      }
      record[member] = value.clone();
      record[format!("{member}_provenance")] = json!(provenance);
      assert_eq!(reads_stream(&stream), stands, "{path:?} {member} {provenance}");
      // Beside a header cut for another reason, whose fields were kept, each stands.
      stream["header_status"] = short(&exhausted("work_units"));
      assert!(gives_stream(&stream), "{path:?} {member} {provenance}");
    }
  }
}

#[test]
fn the_second_reason_distinguishes_kept_audio_fields_from_a_storage_refusal() {
  let (mut streams, every) = (lost_streams(), every_reason());
  streams[1]["audio"]["immersive"] = json!({"kinds": []});
  for (origin, survives) in [("bitstream", false), ("declared", true)] {
    streams[1]["audio"]["immersive_provenance"] = json!(origin);
    assert!(gives_stream(&streams[1]));
    assert!(reads(&report(&streams, &every[..2], &every[0], "0")));
    assert_eq!(reads(&report(&streams, &every, &every[0], "0")), survives);
  }
}

#[test]
fn the_reasons_of_a_stream_stand_in_the_order_recorded_each_once() {
  let (streams, every) = (lost_streams(), every_reason());
  let [first, own, refusal] = &every;
  let kept = |reasons: &[&Value]| reasons.iter().map(|&reason| reason.clone()).collect::<Vec<_>>();
  // The review's third case: the refusal before the reason that ended the search, whatever was omitted besides.
  for omitted in ["0", "1"] {
    let turned = kept(&[first, refusal, own]);
    assert!(!reads(&report(&streams, &turned, first, omitted)), "{omitted}");
  }
  // Each once: a stream's own reason, and the limit that refused its fields.
  assert!(!reads(&report(
    &streams,
    &kept(&[first, own, own, refusal]),
    first,
    "0"
  )));
  assert!(!reads(&report(
    &streams,
    &kept(&[first, own, refusal, refusal]),
    first,
    "0"
  )));
  // The reasons of the streams can alternate, since only those of one stream follow each other.
  assert!(reads(&report(&streams, &kept(&[own, first, refusal]), own, "0")));
  // The record's first reason of the headers is a stream's own, never the limit that refused its fields.
  assert!(!reads(&report(&streams, &kept(&[first, own, refusal]), refusal, "1")));
  // No other reason follows a stream's own, and none follows a state that names the retained data itself.
  let truncated = headers(1, &json!({ "kind": "truncated_input" }));
  assert!(!reads(&report(&streams, &kept(&[first, own, &truncated]), first, "0")));
  let memory = headers(0, &exhausted("working_memory"));
  assert!(!reads(&report(
    &streams,
    &kept(&[first, &memory, own, refusal]),
    first,
    "0"
  )));
}

#[test]
fn the_first_reason_of_the_headers_leads_them_where_the_list_keeps_it() {
  // The case of the review of revision 245: two streams cut by one limit, the first reason of all stream 0's, kept
  // below stream 1's as though it had been omitted.
  let work = exhausted("work_units");
  let streams = lost_streams().map(|stream| with(stream, "header_status", short(&work)));
  let [first, second] = [headers(0, &work), headers(1, &work)];
  for omitted in ["0", "1", "2"] {
    let turned = [second.clone(), first.clone()];
    assert!(!reads(&report(&streams, &turned, &first, omitted)), "{omitted}");
  }
  // In the order recorded, whichever came first, and where the first reason was omitted and counted.
  assert!(reads(&report(&streams, &[first.clone(), second.clone()], &first, "0")));
  assert!(reads(&report(&streams, &[second.clone(), first.clone()], &second, "0")));
  for (omitted, counted) in [("0", false), ("1", true)] {
    let kept = std::slice::from_ref(&second);
    assert_eq!(reads(&report(&streams, kept, &first, omitted)), counted, "{omitted}");
  }
}

#[test]
fn a_limit_refuses_the_fields_of_a_header_that_gave_some() {
  let ([video, audio], [first, _, refusal]) = (lost_streams(), every_reason());
  let damaged = json!({ "kind": "damaged_structure" });
  let truncated = json!({ "kind": "truncated_input" });
  let cases = [
    (json!({ "state": "malformed", "reason": damaged }), &damaged, true),
    (short(&truncated), &truncated, true),
    // No field was read, so none was refused.
    (
      json!({ "state": "not_found_within_budget", "reason": truncated }),
      &truncated,
      false,
    ),
  ];
  for (status, own, gave_fields) in cases {
    let streams = [video.clone(), with(audio.clone(), "header_status", status)];
    let own = headers(1, own);
    let both = [first.clone(), own.clone(), refusal.clone()];
    assert_eq!(reads(&report(&streams, &both, &first, "0")), gave_fields, "{own}");
    assert!(reads(&report(&streams, &both[..2], &first, "0")), "{own}");
  }
}

#[test]
fn a_state_or_a_reason_that_does_not_tell_is_not_compared() {
  let ([video, audio], every) = (lost_streams(), every_reason());
  // A state of a newer version, whose reasons only its version knows, in any order.
  let newer = with(audio.clone(), "header_status", json!({ "state": "decoded" }));
  let turned = [every[0].clone(), every[2].clone(), every[1].clone()];
  assert!(reads(&report(&[video.clone(), newer], &turned, &every[0], "0")));
  // A reason of a newer version, before a stream's own, or as its own.
  let licensed = json!({ "kind": "licensed" });
  let mut before = every.to_vec();
  before.insert(1, headers(1, &licensed));
  assert!(reads(&report(&[video.clone(), audio.clone()], &before, &every[0], "0")));
  let own = with(audio.clone(), "header_status", short(&licensed));
  let kept = [every[0].clone(), every[2].clone(), headers(1, &licensed)];
  assert!(reads(&report(&[video.clone(), own], &kept, &every[0], "0")));
  // A stream whose turn never came holds no reason, and a reason of the headers can name no stream.
  let waiting = with(audio, "header_status", json!({ "state": "not_attempted" }));
  let mut whole = every[1].clone();
  whole.as_object_mut().unwrap().remove("stream");
  assert!(reads(&report(
    &[video, waiting],
    &[every[0].clone(), whole],
    &every[0],
    "0"
  )));
}

#[test]
fn even_a_negative_embedded_alpha_flag_needs_a_retained_header() {
  for status in [
    json!({"state":"not_attempted"}),
    crate::vp::malformed(),
    short(&exhausted("retained_data")),
  ] {
    let mut video = with(stream(0, "video"), "header_status", status);
    video["video"]["supplemental_alpha"] = json!(true);
    assert!(gives_stream(&video));
    for flag in [true, false] {
      video["video"]["embedded_alpha"] = json!(flag);
      assert!(!reads_stream(&video), "{video}");
    }
  }
}

/// A refusal names the broken rule, and the header state only where it is at fault (the review of plan revision 360).
#[test]
fn each_fault_of_what_a_header_gives_has_a_message_of_its_own() {
  let parsed = json!({"state":"parsed"});
  let unread = json!({"state":"not_attempted"});
  let exact = |index: usize| {
    json!({"exact_values": [{
      "field":"sample_rate", "owner":{"kind":"stream", "index":index, "chapter_path":[]}, "stream":index,
      "numerator":"9007199254740993", "denominator":"1", "inputs":[]
    }]})
  };
  let mut deep = with(stream(0, "video"), "header_status", unread.clone());
  deep["video"]["bit_depth"] = json!({"common":8, "components":[]});
  deep["video"]["bit_depth_provenance"] = json!("bitstream");
  let mut transparent = with(stream(0, "video"), "header_status", crate::vp::malformed());
  transparent["video"]["embedded_alpha"] = json!(true);
  let mut sampled = codec_header("vorbis", &parsed, &exact(0));
  assert!(reads_stream(&sampled));
  sampled["audio"]["sample_rate"] = json!({"numerator":48_000, "denominator":1});
  sampled["audio"]["sample_rate_provenance"] = json!("declared");
  let mut immersive = codec_header("truehd", &parsed, &json!({}));
  immersive["audio"]["immersive"] = json!({"kinds":["objects", "height_channels"]});
  immersive["audio"]["immersive_provenance"] = json!("bitstream");
  let given_nothing = "a stream holds a value of the bitstream beside a codec header that is malformed or was not read";
  for (refused, message) in [
    (deep, given_nothing),
    (transparent, given_nothing),
    (
      codec_header("vorbis", &parsed, &exact(1)),
      "an exact value of codec details is not of the stream that holds them",
    ),
    (
      sampled,
      "a stream's field stands beside its value beyond the exact range",
    ),
    (
      immersive,
      "the immersive kinds of a stream's bitstream are repeated or out of order",
    ),
    (
      crate::vp::header("vp8", &unread, &crate::vp::key_frame()),
      "codec details hold fields that no header of the stream's header state gives",
    ),
    (
      codec_header("vorbis", &short(&exhausted("retained_data")), &json!({})),
      "a stream holds what its codec header gave beside a header state that says that the report could not keep it",
    ),
  ] {
    let error = serde_json::from_value::<Stream>(refused.clone()).expect_err(message);
    assert_eq!(error.to_string(), message, "{refused}");
  }
}

#[test]
fn the_second_headers_reason_also_excludes_embedded_alpha() {
  let (mut streams, mut every) = (lost_streams(), every_reason());
  streams[1] = with(stream(1, "video"), "header_status", short(&exhausted("work_units")));
  streams[1]["video"]["supplemental_alpha"] = json!(false);
  assert!(reads(&report(&streams, &every, &every[0], "0")));
  streams[1]["video"]["embedded_alpha"] = json!(false);
  assert!(gives_stream(&streams[1]));
  for limit in ["working_memory", "retained_data"] {
    every[2] = headers(1, &exhausted(limit));
    let mut refused = report(&streams, &every, &every[0], "0");
    assert!(!reads(&refused));
    refused["streams"][1]["video"]
      .as_object_mut()
      .unwrap()
      .remove("embedded_alpha");
    assert!(reads(&refused), "{refused}");
  }
}
