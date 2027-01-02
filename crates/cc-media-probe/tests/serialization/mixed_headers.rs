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

//! Evidence spanning records of different versions (JSON guide section 9; `consistency-check.md` section 4, "Newer
//! layouts"). The last record determines whether the header was cut. Each version still governs the fields of its own
//! record.

use serde_json::{Value, json};

use crate::ac3::{dependent, independent, parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
use crate::given::{Verdict, gives_stream, verdict};
use crate::later_headers::report_with;
use crate::stream_records::{codec_header, reads, reads_stream};
use crate::vp::{configuration, header, key_frame, malformed, vp9_key_frame, without};

fn immersive(codec: &str, state: &Value, fields: &Value) -> Value {
  let mut stream = codec_header(codec, state, fields);
  stream["audio"] = json!({"immersive":{"kinds":["objects"]}, "immersive_provenance":"bitstream"});
  stream
}

#[test]
fn a_cut_does_not_hide_the_version_of_a_previous_substream() {
  let first = json!({"sample_rate_code": 0, "bit_stream_identification": 17});
  let cut = json!({"sample_rate_code": 0, "bit_stream_identification": 16, "first_reserved": 0});
  let whole = entry();
  let entries = |list: Value| json!({"data_rate":768,"independent_substreams":1,"substreams":list});
  for list in [
    json!([first]),
    json!([first, cut]),
    json!([with(first.clone(), "first_reserved", json!(0))]),
  ] {
    let details = entries(list);
    round_trip(&immersive("enhanced_ac3", &truncated(), &details));
    assert!(!gives_stream(&immersive("enhanced_ac3", &parsed(), &details)));
    assert!(!reads_stream(&immersive("enhanced_ac3", &malformed(), &details)));
  }
  round_trip(&immersive("enhanced_ac3", &parsed(), &entries(json!([first, whole]))));
  let known = entries(json!([whole, cut]));
  round_trip(&codec_header("enhanced_ac3", &truncated(), &known));
  assert!(!gives_stream(&immersive("enhanced_ac3", &truncated(), &known)));
  let cut_frame = without(without(dependent(0), "dialogue_normalization"), "channel_map");
  let program = json!({"substreams":[{"bit_stream_identification":17}, cut_frame]});
  round_trip(&immersive("enhanced_ac3", &truncated(), &program));
}

fn entry() -> Value {
  json!({
    "sample_rate_code":0, "bit_stream_identification":16, "first_reserved":0, "associated_service":false,
    "bit_stream_mode":0, "audio_coding_mode":7, "low_frequency_effects":true, "second_reserved":0,
    "dependent_substreams":0
  })
}

fn cut_frames() -> [(&'static str, Value); 2] {
  [
    (
      "vp8",
      json!({"frame_type":0, "version":0, "show_frame":true, "first_partition_size":4}),
    ),
    (
      "vp9",
      json!({"profile":0,"show_existing_frame":false,"frame_type":0,"show_frame":true,"error_resilient_mode":false}),
    ),
  ]
}

#[test]
fn a_newer_configuration_still_supplies_fields_when_the_frame_is_cut() {
  for (codec, cut) in cut_frames() {
    let known = with(cut.clone(), "configuration", configuration());
    let later = with(cut, "configuration", json!({"version":2}));
    round_trip(&codec_header(codec, &truncated(), &known));
    assert!(!gives_stream(&immersive(codec, &truncated(), &known)));
    round_trip(&immersive(codec, &truncated(), &later));
    assert!(!gives_stream(&immersive(codec, &parsed(), &later)));
    assert!(!reads_stream(&immersive(codec, &malformed(), &later)));
  }
}

#[test]
fn a_cut_sequence_or_parameter_set_preserves_the_configuration_version() {
  let record = json!({"configuration_version":2});
  let av1 = json!({
    "obu_extension_flag":false,"obu_has_size_field":true,"obu_reserved_bit":false,"obu_size":23,
    "operating_points":[],"configuration":{"marker":true,"version":2}
  });
  let avc = json!({"configuration_record":record, "sequence_parameter_sets":[crate::h264::cut_sample()]});
  let sample = with(crate::h265::sequence(), "origin", json!("sample"));
  let hevc = json!({"configuration_record":record, "sequence_parameter_sets":[sample]});
  for (codec, cut) in [
    ("av1", header("av1", &truncated(), &av1)),
    ("h264", crate::h264::header("h264", &truncated(), &avc)),
    ("h265", crate::h265::header("h265", &truncated(), &hevc)),
  ] {
    round_trip(&cut);
    let details = &cut["codec_details"];
    assert!(!gives_stream(&codec_header(codec, &parsed(), details)));
    round_trip(&immersive(codec, &truncated(), details));
  }
}

#[test]
fn a_later_configuration_can_add_an_alpha_plane_with_the_same_precision_as_the_frame() {
  for (codec, frame, state) in [("vp8", key_frame(), parsed()), ("vp9", vp9_key_frame(), parsed())]
    .into_iter()
    .chain(cut_frames().map(|(codec, frame)| (codec, frame, truncated())))
  {
    let mut stream = header(codec, &state, &frame);
    stream["video"]["bit_depth_provenance"] = json!("bitstream");
    stream["video"]["bit_depth"] = json!({"components":[{"component":"alpha","bits":8}]});
    assert!(!gives_stream(&stream));
    stream["codec_details"]["configuration"] = json!({"version":2});
    round_trip(&stream);
    stream["video"]["embedded_alpha"] = json!(true);
    round_trip(&stream);
    stream["video"]["bit_depth"]["components"][0]["bits"] = json!(12);
    assert!(!gives_stream(&stream));
    stream["video"]["bit_depth"]["components"][0]["bits"] = json!(8);
    stream["video"]["embedded_alpha"] = json!(false);
    assert!(!reads_stream(&stream));
  }
}

fn full_resolution() -> Value {
  let mut record = configuration();
  record["profile"] = json!(1);
  record["bit_depth"] = json!(8);
  record["chroma_subsampling"] = json!(3);
  record["matrix_coefficients"] = json!(0);
  record
}

#[test]
fn a_recognized_identity_matrix_establishes_rgb_until_the_frame_states_its_color_space() {
  let mut record = full_resolution();
  let frame = with(vp9_key_frame(), "configuration", record.clone());
  let [_, (_, before_color)] = cut_frames();
  let cut = with(before_color, "profile", json!(1));
  for (state, fields, rgb) in [
    (parsed(), json!({"configuration":record}), true),
    (truncated(), with(cut, "configuration", record.clone()), true),
    (parsed(), frame, false),
  ] {
    let mut stream = header("vp9", &state, &fields);
    stream["video"]["bit_depth_provenance"] = json!("bitstream");
    for name in ["red", "green", "blue", "luma", "chroma", "future_component"] {
      stream["video"]["bit_depth"] = json!({"components":[{"component":name, "bits":8}]});
      let compatible = name == "future_component" || rgb == matches!(name, "red" | "green" | "blue");
      assert_eq!(gives_stream(&stream), compatible, "{name} {fields}");
    }
  }
  for (matrix, permits_red) in [(1, false), (2, true), (3, true), (9, false), (255, true)] {
    let configured = with(record.clone(), "matrix_coefficients", json!(matrix));
    let mut stream = header("vp9", &parsed(), &json!({"configuration":configured}));
    stream["video"]["bit_depth_provenance"] = json!("bitstream");
    stream["video"]["bit_depth"] = json!({"components":[{"component":"red", "bits":8}]});
    assert_eq!(gives_stream(&stream), permits_red, "{matrix}");
    stream["video"]["bit_depth"]["components"][0]["component"] = json!("luma");
    round_trip(&stream);
  }
  record["version"] = json!(2);
  let mut stream = header("vp9", &parsed(), &json!({"configuration":record}));
  stream["video"]["bit_depth_provenance"] = json!("bitstream");
  stream["video"]["bit_depth"] = json!({"components":[{"component":"luma", "bits":8}]});
  round_trip(&stream);
}

/// Exercise the same evidence alone and nested under a newer minor schema version. Of a record that the reader takes, a
/// flag says whether a probe of this version gives it.
pub(super) fn check(stream: &Value, expected: impl Into<Verdict>) {
  let expected = expected.into();
  let reports = ["ogg", "mp4"].map(|format| with(report_with(format, stream), "schema_version", json!("1.1")));
  assert_eq!(
    (
      verdict::<cc_media_probe::Stream>(stream),
      reports.each_ref().map(verdict::<cc_media_probe::MediaReport>)
    ),
    (expected, [expected; 2]),
    "{stream}"
  );
  if expected == Verdict::Given {
    let read = serde_json::from_value::<cc_media_probe::Stream>(stream.clone()).unwrap();
    let written = serde_json::to_value(read).unwrap();
    assert_eq!(written, *stream);
    assert!(gives_stream(&written));
    for report in reports {
      let nested = serde_json::from_value::<cc_media_probe::MediaReport>(report).unwrap();
      assert!(reads(&serde_json::to_value(nested).unwrap()));
    }
  }
}

#[test]
fn each_independent_substream_has_its_own_layout() {
  let whole = entry();
  let later = json!({"sample_rate_code":0, "bit_stream_identification":17});
  let cut = json!({"sample_rate_code":0, "bit_stream_identification":16, "first_reserved":0});
  let entries = |last: u8, list: Value| json!({"data_rate":768,"independent_substreams":last,"substreams":list});
  for list in [json!([later, whole]), json!([whole, later])] {
    let details = entries(1, list.clone());
    check(&immersive("enhanced_ac3", &parsed(), &details), true);
    let mut longer = list;
    longer.as_array_mut().unwrap().push(cut.clone());
    let details = entries(2, longer);
    check(&immersive("enhanced_ac3", &truncated(), &details), true);
    check(&immersive("enhanced_ac3", &parsed(), &details), Verdict::Later);
  }
  let short = entries(2, json!([whole, later]));
  check(&codec_header("enhanced_ac3", &unsupported(), &short), true);
  check(&immersive("enhanced_ac3", &parsed(), &short), Verdict::Later);
  let broken = entries(1, json!([cut, later]));
  check(&codec_header("enhanced_ac3", &truncated(), &broken), Verdict::Later);
}

#[test]
fn a_newer_syncframe_still_occupies_its_position_in_program_zero() {
  let later = json!({"bit_stream_identification":17});
  for (list, own) in [
    (json!([later, dependent(0)]), Verdict::Given),
    (json!([later, independent()]), Verdict::Later),
    (json!([later, dependent(7)]), Verdict::Later),
    (json!([independent(), later, dependent(1)]), Verdict::Given),
    (json!([independent(), later, dependent(0)]), Verdict::Later),
  ] {
    let fields = json!({"substreams":list});
    check(&immersive("enhanced_ac3", &parsed(), &fields), own);
  }
}

#[test]
fn a_later_core_does_not_finish_a_dts_extension_or_repair_its_size() {
  let later = |fields: Value| with(fields, "encoder_software_revision", json!(8));
  let mut cut = later(crate::dts::core());
  cut["extension_substream_index"] = json!("0");
  cut["long_header_size"] = json!(false);
  let short = with(cut.clone(), "extension_header_size_minus_one", json!(1));
  check(&codec_header("dts", &parsed(), &cut), Verdict::Later);
  check(&codec_header("dts", &parsed(), &short), Verdict::Later);
  check(&codec_header("dts", &truncated(), &short), Verdict::Later);
  for status in crate::header_evidence::with_newer_statuses(malformed()) {
    check(&codec_header("dts", &status, &short), true);
    // Of a state that it knows the reader refuses the value, and of a newer one the check, by the size of the header.
    let is_malformed = status == malformed();
    let refused = if is_malformed {
      Verdict::Malformed
    } else {
      Verdict::Later
    };
    check(&immersive("dts", &status, &short), refused);
    check(&immersive("dts", &status, &cut), Verdict::given_unless(is_malformed));
  }
  check(&immersive("dts", &truncated(), &cut), true);
  check(&immersive("dts", &parsed(), &later(crate::dts::master())), true);
}

#[test]
fn known_ac4_kinds_keep_their_order_even_with_an_unfamiliar_configuration() {
  let fields = json!({"dsi_version":2, "presentations":[], "substream_groups":[], "substreams":[], "targets":[]});
  let mut stream = immersive("ac4", &parsed(), &fields);
  for (kinds, own) in [
    (json!(["objects", "objects"]), Verdict::Malformed),
    (json!(["objects", "height_channels"]), Verdict::Malformed),
    (
      json!([
        "future",
        "height_channels",
        "future",
        "intermediate_spatial_format",
        "objects"
      ]),
      Verdict::Given,
    ),
    (json!([]), Verdict::Given),
  ] {
    stream["audio"]["immersive"]["kinds"] = kinds;
    check(&stream, own);
    let mut renamed = stream.clone();
    renamed["codec"]["codec"] = json!("later_codec");
    check(&renamed, own);
    let mut empty = immersive("truehd", &parsed(), &json!({}));
    empty["audio"] = stream["audio"].clone();
    check(&empty, own);
  }
}

pub(super) fn components(stream: &mut Value, names: &[&str], bits: u8) {
  let depths: Vec<_> = names
    .iter()
    .map(|name| json!({"component": name, "bits":bits}))
    .collect();
  stream["video"]["bit_depth_provenance"] = json!("bitstream");
  stream["video"]["bit_depth"] = json!({"components":depths});
}

#[test]
fn forbidden_rgb_cannot_overrule_the_vp9_configuration() {
  for (profile, depth) in [(0, 8), (2, 10)] {
    let mut frame = without(vp9_key_frame(), "color_range");
    frame["color_space"] = json!(7);
    frame["profile"] = json!(profile);
    if profile == 2 {
      frame["ten_or_twelve_bit"] = json!(false);
    }
    let mut record = configuration();
    record["profile"] = json!(profile);
    record["bit_depth"] = json!(depth);
    frame["configuration"] = record;
    let mut stream = header("vp9", &parsed(), &frame);
    components(&mut stream, &["luma", "chroma"], depth);
    check(&stream, true);
    components(&mut stream, &["red"], depth);
    check(&stream, false);
    stream["codec_details"]["configuration"] = full_resolution();
    check(&stream, true);
  }
}

fn ambiguous_cut() -> Value {
  let fields = json!({
    "profile":0,"show_existing_frame":false,"frame_type":1,"show_frame":false,
    "error_resilient_mode":false,"intra_only":true,"reset_frame_context":0,"configuration":full_resolution()
  });
  header("vp9", &truncated(), &fields)
}

#[test]
fn a_cut_at_the_vp9_synchronization_code_allows_either_consistent_source() {
  let mut stream = ambiguous_cut();
  stream["video"]["chroma_format_provenance"] = json!("bitstream");
  for (sampling, plane, accepted) in [
    ("chroma_444", "red", true),
    ("chroma_420", "luma", true),
    ("chroma_420", "red", false),
    ("chroma_444", "luma", false),
    ("chroma_422", "red", false),
  ] {
    stream["video"]["chroma_format"] = json!({"kind":sampling});
    components(&mut stream, &[plane], 8);
    check(&stream, accepted);
  }
  stream["codec_details"]["refresh_frame_flags"] = json!(1);
  stream["video"]["chroma_format"] = json!({"kind":"chroma_444"});
  check(&stream, false);
  stream["video"]["chroma_format"] = json!({"kind":"chroma_420"});
  components(&mut stream, &["luma"], 8);
  check(&stream, true);
}

#[test]
fn vp9_depths_must_fit_one_color_model_even_without_a_known_matrix() {
  let matrices = [2, 3, 255].map(|matrix| with(full_resolution(), "matrix_coefficients", json!(matrix)));
  for record in matrices.into_iter().chain([json!({"version":2})]) {
    let mut stream = header("vp9", &parsed(), &json!({"configuration":record}));
    for (names, accepted) in [
      (["red", "luma"], false),
      (["chroma", "blue"], false),
      (["red", "green"], true),
      (["luma", "chroma"], true),
      (["future_plane", "red"], true),
    ] {
      components(&mut stream, &names, 8);
      check(&stream, accepted);
    }
    components(&mut stream, &["green", "luma"], 8);
    stream["video"]["bit_depth_provenance"] = json!("declared");
    check(&stream, true);
  }
}

pub(super) fn matrix(stream: &mut Value, code: u8, origin: &str) {
  stream["video"]["color"] = json!({"matrix_coefficients":code,"matrix_coefficients_provenance":origin});
}

#[test]
fn unknown_and_reserved_vp9_spaces_leave_the_model_to_the_configuration() {
  let mut frame = vp9_key_frame();
  frame["profile"] = json!(1);
  frame["subsampling_x"] = json!(false);
  frame["subsampling_y"] = json!(false);
  frame["color_reserved_zero"] = json!(false);
  frame["configuration"] = full_resolution();
  for space in [0, 6] {
    frame["color_space"] = json!(space);
    let mut stream = header("vp9", &parsed(), &frame);
    components(&mut stream, &["red", "blue"], 8);
    check(&stream, true);
    components(&mut stream, &["luma", "chroma"], 8);
    check(&stream, false);
    stream["codec_details"]["configuration"]["matrix_coefficients"] = json!(1);
    check(&stream, true);
    components(&mut stream, &["red"], 8);
    check(&stream, false);
    stream["codec_details"].as_object_mut().unwrap().remove("configuration");
    check(&stream, true);
  }
}

#[test]
fn the_bitstream_matrix_must_fit_the_same_vp9_cut_as_the_sampling_and_depth() {
  for (sampling, plane, expected, other) in [("chroma_420", "luma", 6, 0), ("chroma_444", "red", 0, 6)] {
    let mut stream = ambiguous_cut();
    stream["video"]["chroma_format"] = json!({"kind":sampling});
    stream["video"]["chroma_format_provenance"] = json!("bitstream");
    components(&mut stream, &[plane], 8);
    matrix(&mut stream, expected, "bitstream");
    check(&stream, true);
    matrix(&mut stream, other, "bitstream");
    check(&stream, false);
    for origin in ["declared", "future_origin"] {
      matrix(&mut stream, other, origin);
      check(&stream, true);
    }
  }
  let mut stream = ambiguous_cut();
  matrix(&mut stream, 1, "bitstream");
  check(&stream, false);
  for code in [0, 6] {
    matrix(&mut stream, code, "bitstream");
    check(&stream, true);
  }
  stream["codec_details"]["refresh_frame_flags"] = json!(1);
  check(&stream, true);
  matrix(&mut stream, 0, "bitstream");
  check(&stream, false);
}

#[test]
fn vp9_depths_still_fit_one_model_when_no_header_member_is_recognized() {
  let mut stream = header("vp9", &parsed(), &json!({"later_layout":true}));
  components(&mut stream, &["red", "luma"], 8);
  check(&stream, false);
  stream["codec_details"].as_object_mut().unwrap().remove("later_layout");
  check(&stream, false);
  stream["header_status"] = json!({"state":"future_state"});
  check(&stream, false);
  stream["header_status"] = parsed();
  for names in [["red", "green"], ["luma", "chroma"], ["alpha", "later_plane"]] {
    components(&mut stream, &names, 8);
    check(&stream, true);
  }
  components(&mut stream, &["red"], 8);
  matrix(&mut stream, 1, "bitstream");
  check(&stream, false);
  matrix(&mut stream, 0, "bitstream");
  check(&stream, true);
  stream["video"].as_object_mut().unwrap().remove("color");
  stream["video"]["chroma_format"] = json!({"kind":"chroma_420"});
  stream["video"]["chroma_format_provenance"] = json!("bitstream");
  check(&stream, false);
  stream["video"]["chroma_format_provenance"] = json!("declared");
  check(&stream, true);
}

#[test]
fn vp9_identity_requires_full_sampling_even_when_the_configuration_is_newer() {
  for status in crate::header_evidence::with_newer_statuses(parsed()) {
    for fields in [json!({"configuration":{"version":2}}), json!({})] {
      let mut stream = header("vp9", &status, &fields);
      matrix(&mut stream, 0, "bitstream");
      stream["video"]["chroma_format_provenance"] = json!("bitstream");
      for (sampling, possible) in [
        ("chroma_420", false),
        ("chroma_422", false),
        ("chroma_444", true),
        ("future", true),
      ] {
        stream["video"]["chroma_format"] = json!({"kind":sampling});
        check(&stream, possible);
        let mut depth = stream.clone();
        components(&mut depth, &["luma"], 8);
        check(&depth, false);
        components(&mut depth, &["red"], 8);
        check(&depth, possible);
        depth["video"]["chroma_format_provenance"] = json!("declared");
        check(&depth, true);
        components(&mut depth, &["luma"], 8);
        check(&depth, false);
        matrix(&mut depth, 0, "declared");
        depth["video"]["chroma_format_provenance"] = json!("bitstream");
        check(&depth, true);
      }
    }
  }
}
