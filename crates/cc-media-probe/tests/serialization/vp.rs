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

//! VP8 and VP9 details with the VP codec configuration box, JSON guide and `consistency-check.md` section 8.8.

use cc_media_probe::details::VpCodecConfigurationDetails;
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::{stream, with};
use crate::given::{Verdict, gives_stream, verdict_of};
use crate::mixed_headers::check;
use crate::stream_records::reads_stream;

/// A video stream of `codec` whose header has `status` and whose details have `members`.
pub(crate) fn header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": codec, "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "video"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", details)
}

pub(crate) fn malformed() -> Value {
  json!({"state": "malformed", "reason": {"kind": "damaged_structure"}})
}

pub(crate) fn without(mut value: Value, field: &str) -> Value {
  value.as_object_mut().unwrap().remove(field);
  value
}

pub(super) fn key_frame() -> Value {
  json!({
    "frame_type": 0, "version": 0, "show_frame": true, "first_partition_size": 4, "width": 176,
    "horizontal_scale": 0, "height": 144, "vertical_scale": 0
  })
}

pub(super) fn configuration() -> Value {
  json!({
    "version": 1, "flags": 0, "profile": 2, "level": 10, "bit_depth": 10, "chroma_subsampling": 1,
    "video_full_range_flag": true, "color_primaries": 9, "transfer_characteristics": 16, "matrix_coefficients": 9,
    "initialization_data_size": 0
  })
}

pub(super) fn vp9_key_frame() -> Value {
  json!({
    "profile": 0, "show_existing_frame": false, "frame_type": 0, "show_frame": true, "error_resilient_mode": false,
    "color_space": 2, "color_range": false, "frame_width_minus_one": 351, "frame_height_minus_one": 287,
    "render_and_frame_size_different": false
  })
}

#[test]
fn bitstream_primaries_and_transfer_need_their_own_configuration_fields() {
  let mut record = configuration();
  record["profile"] = json!(0);
  record["bit_depth"] = json!(8);
  for (codec, frame) in [("vp9", vp9_key_frame()), ("vp8", key_frame())] {
    for (field, stored, code) in [
      ("primaries", "color_primaries", 9),
      ("transfer_characteristics", "transfer_characteristics", 16),
    ] {
      let origin = format!("{field}_provenance");
      for state in crate::header_evidence::with_newer_statuses(parsed()) {
        let mut stream = header(codec, &state, &frame);
        stream["video"]["color"] = json!({field:code, (&origin):"bitstream"});
        check(&stream, false);
        stream["codec_details"]["configuration"] = json!({"version":2});
        check(&stream, true);
        stream["codec_details"]["configuration"] = record.clone();
        check(&stream, true);
        stream["video"]["color"][field] = json!(1);
        check(&stream, false);
        stream["codec_details"]["configuration"][stored] = json!(2);
        check(&stream, false);
        stream["video"]["color"][&origin] = json!("declared");
        check(&stream, true);
        stream["video"]["color"][&origin] = json!("bitstream");
        stream["codec_details"]["configuration"][stored] = json!(255);
        stream["video"]["color"][field] = json!(255);
        check(&stream, true);
        let mut boxed = header(codec, &state, &json!({"configuration":record}));
        boxed["video"]["color"] = json!({field:code, (&origin):"bitstream"});
        check(&boxed, true);
        boxed["video"]["color"][field] = json!(1);
        check(&boxed, false);
      }
    }
  }
}

#[test]
fn a_cut_configuration_can_supply_primaries_before_transfer() {
  let prefix = without(
    without(configuration(), "initialization_data_size"),
    "matrix_coefficients",
  );
  let mut stream = header("vp9", &truncated(), &json!({"configuration":prefix}));
  stream["video"]["color"] = json!({
    "primaries":9, "primaries_provenance":"bitstream",
    "transfer_characteristics":16, "transfer_characteristics_provenance":"bitstream"
  });
  check(&stream, true);
  stream["codec_details"]["configuration"] = without(prefix, "transfer_characteristics");
  check(&stream, false);
  stream["video"]["color"]["transfer_characteristics_provenance"] = json!("declared");
  check(&stream, true);
}

#[test]
fn vp8_details_follow_the_key_frame() {
  round_trip(&header("vp8", &parsed(), &key_frame()));
  for (field, wrong, refused) in [
    ("frame_type", json!(1), Verdict::Later),
    ("version", json!(8), Verdict::Malformed),
    ("first_partition_size", json!(1 << 19), Verdict::Malformed),
    ("width", json!(1 << 14), Verdict::Malformed),
    ("vertical_scale", json!(4), Verdict::Malformed),
  ] {
    let stream = header("vp8", &parsed(), &with(key_frame(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
  // The frame tag's fields come together, and so do a dimension and its scale.
  assert!(!gives_stream(&header(
    "vp8",
    &truncated(),
    &without(key_frame(), "show_frame")
  )));
  assert!(!gives_stream(&header(
    "vp8",
    &parsed(),
    &without(key_frame(), "vertical_scale")
  )));
  let tag = json!({"frame_type": 0, "version": 0, "show_frame": true, "first_partition_size": 4});
  round_trip(&header("vp8", &truncated(), &tag));
  round_trip(&header("vp8", &malformed(), &tag));
  assert!(!gives_stream(&header("vp8", &parsed(), &tag)));
  // A later version keeps its frame tag alone where the reader stopped at it.
  let later = with(tag, "version", json!(5));
  round_trip(&header("vp8", &unsupported(), &later));
  assert!(!gives_stream(&header(
    "vp8",
    &unsupported(),
    &with(key_frame(), "version", json!(5))
  )));
}

#[test]
fn the_box_holds_alone_and_beside_a_frame() {
  let boxed = json!({ "configuration": configuration() });
  round_trip(&header("vp9", &parsed(), &boxed));
  round_trip(&header("vp8", &parsed(), &boxed));
  let read: VpCodecConfigurationDetails = serde_json::from_value(configuration()).unwrap();
  assert_eq!(
    (read.profile(), read.bit_depth(), read.matrix_coefficients()),
    (Some(2), Some(10), Some(9))
  );
  for (field, wrong) in [
    ("flags", json!(1 << 24)),
    ("bit_depth", json!(16)),
    ("chroma_subsampling", json!(8)),
  ] {
    let record = with(configuration(), field, wrong);
    assert!(
      serde_json::from_value::<VpCodecConfigurationDetails>(record.clone()).is_err(),
      "{field}"
    );
    assert!(
      !reads_stream(&header("vp9", &parsed(), &json!({ "configuration": record }))),
      "{field}"
    );
  }
  // The three fields of one byte come together, and the fields in order.
  for field in ["chroma_subsampling", "level"] {
    let record = without(configuration(), field);
    assert!(serde_json::from_value::<VpCodecConfigurationDetails>(record.clone()).is_ok());
    let details = json!({ "configuration": record });
    assert!(!gives_stream(&header("vp9", &parsed(), &details)), "{field}");
  }
  let cut = json!({ "configuration": {"version": 1, "flags": 0, "profile": 2} });
  round_trip(&header("vp9", &truncated(), &cut));
  assert!(!gives_stream(&header("vp9", &parsed(), &cut)));
  round_trip(&header(
    "vp9",
    &unsupported(),
    &json!({ "configuration": {"version": 0} }),
  ));
  // A frame comes after a box read whole, never after a cut one.
  let both = with(key_frame(), "configuration", configuration());
  round_trip(&header("vp8", &parsed(), &both));
  assert!(!gives_stream(&header(
    "vp8",
    &parsed(),
    &with(key_frame(), "configuration", json!({"version": 1}))
  )));
}

#[test]
fn a_box_of_a_newer_version_stands_beside_a_frame_and_an_empty_box_nowhere() {
  // The review of revision 199: a newer reader may read a box of version 2 whole, with members that this version
  // does not know, alone or before a frame (section 9); a box holds its version wherever it is read (section 8.8).
  let newer = with(configuration(), "version", json!(2));
  for (codec, frame) in [("vp8", key_frame()), ("vp9", vp9_key_frame())] {
    for record in [newer.clone(), json!({"version": 2})] {
      round_trip(&header(codec, &parsed(), &json!({ "configuration": record })));
      round_trip(&header(
        codec,
        &parsed(),
        &with(frame.clone(), "configuration", record.clone()),
      ));
      assert!(!gives_stream(&header(
        codec,
        &unsupported(),
        &with(frame.clone(), "configuration", record)
      )));
    }
    assert!(!gives_stream(&header(
      codec,
      &parsed(),
      &with(frame.clone(), "configuration", json!({}))
    )));
    assert!(!gives_stream(&header(
      codec,
      &truncated(),
      &json!({ "configuration": {} })
    )));
  }
  assert!(serde_json::from_value::<VpCodecConfigurationDetails>(json!({})).is_ok());
}

#[test]
fn a_frame_after_a_box_of_a_newer_version_keeps_its_own_completeness() {
  // The review of revision 200: a frame that this version reads keeps beside a newer box the completeness that it
  // has alone, as an E-AC-3 record after a newer one does: a cut frame reads as cut, never as parsed, and a VP8 frame
  // of a later version that stopped at its frame tag as an unsupported version.
  let tag = json!({"frame_type": 0, "version": 0, "show_frame": true, "first_partition_size": 4});
  let before = json!({
    "profile": 0, "show_existing_frame": false, "frame_type": 0, "show_frame": true, "error_resilient_mode": false
  });
  for record in [with(configuration(), "version", json!(2)), json!({"version": 2})] {
    for (codec, cut) in [("vp8", &tag), ("vp9", &before)] {
      let details = with(cut.clone(), "configuration", record.clone());
      assert!(!gives_stream(&header(codec, &parsed(), &details)), "{details}");
      round_trip(&header(codec, &truncated(), &details));
      round_trip(&header(codec, &malformed(), &details));
    }
    let later = with(with(tag.clone(), "version", json!(5)), "configuration", record);
    round_trip(&header("vp8", &unsupported(), &later));
  }
}

#[test]
fn vp9_details_follow_the_branch_of_the_frame() {
  round_trip(&header("vp9", &parsed(), &vp9_key_frame()));
  let intra = json!({
    "profile": 0, "show_existing_frame": false, "frame_type": 1, "show_frame": false, "error_resilient_mode": false,
    "intra_only": true, "reset_frame_context": 0, "refresh_frame_flags": 1, "frame_width_minus_one": 319,
    "frame_height_minus_one": 239, "render_and_frame_size_different": false
  });
  round_trip(&header("vp9", &parsed(), &intra));
  // An intra-only frame of profile 0 has no color configuration, and a key frame no refresh flags.
  assert!(!gives_stream(&header(
    "vp9",
    &parsed(),
    &with(intra.clone(), "color_space", json!(1))
  )));
  assert!(!gives_stream(&header(
    "vp9",
    &parsed(),
    &with(vp9_key_frame(), "refresh_frame_flags", json!(1))
  )));
  // Frames that hold no header keep nothing.
  for (field, value) in [
    ("show_existing_frame", json!(true)),
    ("intra_only", json!(false)),
    ("reserved_zero", json!(false)),
    ("subsampling_x", json!(true)),
  ] {
    assert!(
      !gives_stream(&header("vp9", &parsed(), &with(vp9_key_frame(), field, value))),
      "{field}"
    );
  }
  let shown = with(with(intra, "show_frame", json!(true)), "intra_only", json!(true));
  assert!(!gives_stream(&header("vp9", &parsed(), &shown)));
  // sRGB reads no range.
  let srgb = with(vp9_key_frame(), "color_space", json!(7));
  assert!(!gives_stream(&header("vp9", &parsed(), &srgb)));
  round_trip(&header("vp9", &parsed(), &without(srgb, "color_range")));
  // A cut inside the sync code keeps the fields before it, which need no byte after their own.
  let before = json!({
    "profile": 0, "show_existing_frame": false, "frame_type": 0, "show_frame": true, "error_resilient_mode": false
  });
  round_trip(&header("vp9", &truncated(), &before));
  round_trip(&header("vp9", &malformed(), &before));
  // The render flag shares a byte with the height, so a cut falls before the height and not between them.
  let short = without(vp9_key_frame(), "render_and_frame_size_different");
  assert!(!gives_stream(&header("vp9", &truncated(), &short)));
  round_trip(&header("vp9", &truncated(), &without(short, "frame_height_minus_one")));
  // A render size follows only its flag.
  let rendered = with(vp9_key_frame(), "render_and_frame_size_different", json!(true));
  assert!(!gives_stream(&header("vp9", &parsed(), &rendered)));
  let rendered = with(
    with(rendered, "render_width_minus_one", json!(3)),
    "render_height_minus_one",
    json!(3),
  );
  round_trip(&header("vp9", &parsed(), &rendered));
}

#[test]
fn a_bitstream_claim_must_agree_with_the_vp9_profile() {
  let mut video = header("vp9", &parsed(), &vp9_key_frame());
  video["video"]["bit_depth_provenance"] = json!("bitstream");
  video["video"]["bit_depth"] = json!({"common":8, "components":[]});
  round_trip(&video);
  video["video"]["bit_depth"]["common"] = json!(16);
  assert!(!gives_stream(&video));
}

#[test]
fn exact_chroma_factors_cannot_come_from_a_vp9_header() {
  use crate::given::{Verdict, gives, gives_a, verdict};
  use crate::stream_records::report_of;
  use cc_media_probe::{MediaReport, Stream, details::CodecDetails};
  let other = stream(1, "video");
  let mut video = header("vp9", &parsed(), &vp9_key_frame());
  assert!(gives(&report_of("ogg", &[&video, &other])));
  for field in [
    "chroma_format.blue_difference.horizontal",
    "chroma_format.blue_difference.vertical",
    "chroma_format.red_difference.horizontal",
    "chroma_format.red_difference.vertical",
    "chroma_format.horizontal",
    "chroma_format.vertical",
  ] {
    for index in [1, 0] {
      video["codec_details"]["exact_values"] = json!([{
        "field":field, "owner":{"kind":"stream", "index":index, "chapter_path":[]}, "stream":index,
        "numerator":"9007199254740992", "inputs":[]
      }]);
      let own = if index == 0 { Verdict::Later } else { Verdict::Malformed };
      let report = report_of("ogg", &[&video, &other]);
      assert_eq!(verdict::<MediaReport>(&report), own, "{field} {index}");
      assert_eq!(verdict::<Stream>(&video), own, "{field} {index}");
      assert!(!gives_a::<CodecDetails>(&video["codec_details"]));
    }
  }
}

#[test]
fn a_bitstream_claim_uses_a_configuration_or_the_more_specific_frame() {
  let mut video = header("vp9", &parsed(), &json!({"configuration":configuration()}));
  video["video"]["bit_depth"] = json!({"common":10,"components":[]});
  video["video"]["bit_depth_provenance"] = json!("bitstream");
  video["video"]["chroma_format"] = json!({"kind":"chroma_420"});
  video["video"]["chroma_format_provenance"] = json!("bitstream");
  round_trip(&video);
  let cut = json!({
    "profile":0, "show_existing_frame":false, "frame_type":0, "show_frame":true, "error_resilient_mode":false,
    "configuration":configuration()
  });
  let mut partial = header("vp9", &truncated(), &cut);
  partial["video"] = video["video"].clone();
  assert!(!gives_stream(&partial));
  partial["video"]["bit_depth"]["common"] = json!(8);
  round_trip(&partial);
  partial["codec_details"]
    .as_object_mut()
    .unwrap()
    .remove("configuration");
  assert!(!gives_stream(&partial));
  let frame = with(vp9_key_frame(), "configuration", configuration());
  video["codec_details"] = header("vp9", &parsed(), &frame)["codec_details"].take();
  assert!(!gives_stream(&video));
  video["video"]["bit_depth"]["common"] = json!(8);
  round_trip(&video);
  video["video"]["chroma_format"] = json!({"kind":"chroma_422"});
  assert!(!gives_stream(&video));
}

#[test]
fn a_newer_configuration_leaves_the_known_frame_authoritative() {
  let later = json!({"version": 2});
  for (codec, frame) in [("vp8", key_frame()), ("vp9", vp9_key_frame())] {
    let member = with(frame, "configuration", later.clone());
    let mut video = header(codec, &parsed(), &member);
    video["video"]["bit_depth_provenance"] = json!("bitstream");
    video["video"]["bit_depth"] = json!({"common": 8, "components":[]});
    round_trip(&video);
    video["video"]["bit_depth"]["common"] = json!(12);
    assert!(!gives_stream(&video));
    video["codec_details"] = header(codec, &parsed(), &json!({"configuration":later}))["codec_details"].take();
    round_trip(&video);
  }
  let cut = json!({
    "profile":0, "show_existing_frame":false, "frame_type":0, "show_frame":true, "error_resilient_mode":false,
    "configuration":later
  });
  let mut partial = header("vp9", &truncated(), &cut);
  partial["video"]["chroma_format"] = json!({"kind":"chroma_422"});
  partial["video"]["chroma_format_provenance"] = json!("bitstream");
  round_trip(&partial);
  partial["video"]["bit_depth"] = json!({"common": 12, "components":[]});
  partial["video"]["bit_depth_provenance"] = json!("bitstream");
  assert!(!gives_stream(&partial));
}

#[test]
fn a_newer_configuration_can_add_scan_information_beside_a_known_frame() {
  for (codec, frame) in [("vp8", key_frame()), ("vp9", vp9_key_frame())] {
    let mut stream = header(codec, &parsed(), &frame);
    stream["video"]["scan_type"] = json!("progressive");
    stream["video"]["scan_type_provenance"] = json!("bitstream");
    assert!(!gives_stream(&stream));
    for fields in [json!({}), frame] {
      let members = with(fields, "configuration", json!({"version": 2}));
      stream["codec_details"] = header(codec, &parsed(), &members)["codec_details"].take();
      round_trip(&stream);
    }
  }
}

#[test]
fn a_newer_layout_cannot_reconcile_an_alpha_depth_with_an_absent_embedded_plane() {
  for (codec, fields) in [
    ("vp8", json!({"configuration":{"version":2}})),
    ("vp9", json!({"configuration":{"version":2}})),
    ("ffv1", json!({"version":4})),
  ] {
    let mut stream = header(codec, &parsed(), &fields);
    stream["video"]["bit_depth_provenance"] = json!("bitstream");
    stream["video"]["bit_depth"] = json!({"components":[{"component":"alpha","bits":8}]});
    stream["video"]["supplemental_alpha"] = json!(true);
    round_trip(&stream);
    stream["video"]["embedded_alpha"] = json!(true);
    round_trip(&stream);
    stream["video"]["embedded_alpha"] = json!(false);
    assert!(!reads_stream(&stream), "{codec}");
    stream["video"] = without(stream["video"].take(), "supplemental_alpha");
    assert!(!reads_stream(&stream), "{codec}");
    assert!(serde_json::from_value::<cc_media_probe::model::VideoInformation>(stream["video"].clone()).is_err());
    stream["video"]["bit_depth_provenance"] = json!("declared");
    round_trip(&stream);
  }
}

#[test]
fn recognized_video_and_subtitle_headers_cannot_supply_audio_fields() {
  use crate::stream_records::codec_header;
  let subtitles = json!({"style_blocks":[], "regions":[]});
  for (codec, known, later) in [
    (
      "vp9",
      json!({"configuration":configuration()}),
      json!({"configuration":{"version":2}}),
    ),
    ("vp8", key_frame(), json!({})),
    (
      "webvtt",
      with(subtitles.clone(), "signature_text", json!("sample")),
      subtitles,
    ),
  ] {
    let mut stream = codec_header(codec, &parsed(), &known);
    round_trip(&stream);
    for (field, claim) in [
      ("sample_format", json!({"encoding":"integer"})),
      ("immersive", json!({"kinds":["objects"]})),
    ] {
      let origin = format!("{field}_provenance");
      stream["audio"] = json!({field:claim, &origin:"declared"});
      round_trip(&stream);
      stream["audio"][&origin] = json!("bitstream");
      assert!(!gives_stream(&stream), "{codec} {field}");
      let mut future = codec_header(codec, &parsed(), &later);
      future["audio"] = stream["audio"].clone();
      round_trip(&future);
    }
  }
}
