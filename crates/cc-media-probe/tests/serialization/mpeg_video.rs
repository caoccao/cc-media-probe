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

//! MPEG-1 and MPEG-2 video details, JSON guide and `consistency-check.md` section 8.10.

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::fixtures::{stream, with};
use crate::given::gives_stream;
use crate::stream_records::reads_stream;
use crate::vp::{malformed, without};

/// A video stream of `codec` whose header has `status` and whose MPEG video details have `members`.
fn header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": "mpeg_video", "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "video"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", details)
}

fn sequence_header() -> Value {
  json!({
    "horizontal_size_value": 720, "vertical_size_value": 576, "aspect_ratio_information": 3, "frame_rate_code": 3,
    "bit_rate_value": 15000, "video_buffering_verifier_buffer_size_value": 112, "constrained_parameters_flag": false,
    "load_intra_quantizer_matrix": false, "load_non_intra_quantizer_matrix": false
  })
}

fn mpeg2() -> Value {
  let mut members = sequence_header();
  for (name, value) in [
    ("profile_and_level_indication", json!(72)),
    ("progressive_sequence", json!(false)),
    ("chroma_format", json!(1)),
    ("horizontal_size_extension", json!(0)),
    ("vertical_size_extension", json!(0)),
    ("bit_rate_extension", json!(0)),
    ("video_buffering_verifier_buffer_size_extension", json!(0)),
    ("low_delay", json!(false)),
    ("frame_rate_extension_numerator", json!(0)),
    ("frame_rate_extension_denominator", json!(0)),
    ("video_format", json!(1)),
    ("color_description", json!(true)),
    ("color_primaries", json!(5)),
    ("transfer_characteristics", json!(5)),
    ("matrix_coefficients", json!(5)),
    ("display_horizontal_size", json!(704)),
    ("display_vertical_size", json!(576)),
    ("scalable_mode", json!(0)),
    ("layer_identifier", json!("8")),
  ] {
    members[name] = value;
  }
  members
}

#[test]
fn the_sequence_header_stands_beside_either_codec_and_its_extension_beside_mpeg2() {
  round_trip(&header("mpeg2_video", &parsed(), &mpeg2()));
  round_trip(&header("mpeg1_video", &parsed(), &sequence_header()));
  round_trip(&header("mpeg2_video", &parsed(), &sequence_header()));
  assert!(!gives_stream(&header("mpeg1_video", &parsed(), &mpeg2())));
  assert!(!reads_stream(&header("vp8", &parsed(), &sequence_header())));
  for (field, wrong) in [
    ("horizontal_size_value", json!(4096)),
    ("frame_rate_code", json!(16)),
    ("chroma_format", json!(4)),
    ("display_vertical_size", json!(16_384)),
    ("layer_identifier", json!("16")),
    ("layer_identifier", json!(8)),
  ] {
    assert!(
      !reads_stream(&header("mpeg2_video", &parsed(), &with(mpeg2(), field, wrong))),
      "{field}"
    );
  }
}

#[test]
fn a_cut_leaves_a_prefix_of_one_structure() {
  // The buffer size and the three flags all end in the header's eighth byte.
  let mut cut = sequence_header();
  for field in [
    "video_buffering_verifier_buffer_size_value",
    "constrained_parameters_flag",
    "load_intra_quantizer_matrix",
    "load_non_intra_quantizer_matrix",
  ] {
    cut = without(cut, field);
  }
  assert!(!gives_stream(&header(
    "mpeg2_video",
    &truncated(),
    &without(sequence_header(), "load_non_intra_quantizer_matrix")
  )));
  round_trip(&header("mpeg2_video", &truncated(), &cut));
  round_trip(&header("mpeg2_video", &malformed(), &cut));
  assert!(!gives_stream(&header("mpeg2_video", &parsed(), &cut)));
  // The fields of one byte come together, and a structure follows a whole one.
  assert!(!gives_stream(&header(
    "mpeg2_video",
    &truncated(),
    &without(sequence_header(), "frame_rate_code")
  )));
  let early = with(cut, "profile_and_level_indication", json!(72));
  assert!(!gives_stream(&header("mpeg2_video", &truncated(), &early)));
  let both = without(without(mpeg2(), "display_vertical_size"), "layer_identifier");
  assert!(!gives_stream(&header("mpeg2_video", &truncated(), &both)));
  round_trip(&header(
    "mpeg2_video",
    &truncated(),
    &without(mpeg2(), "layer_identifier"),
  ));
  // The code points stand where `colour_description` says they do.
  let undescribed = with(mpeg2(), "color_description", json!(false));
  assert!(!gives_stream(&header("mpeg2_video", &parsed(), &undescribed)));
  let plain = without(
    without(without(undescribed, "color_primaries"), "transfer_characteristics"),
    "matrix_coefficients",
  );
  round_trip(&header("mpeg2_video", &parsed(), &plain));
}
