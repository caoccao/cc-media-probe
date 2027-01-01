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

//! VP codec configuration fields that can supply normalized values beside a frame (`consistency-check.md`
//! section 4).

use serde_json::{Value, json};

use crate::ac3::{parsed, truncated};
use crate::header_evidence::{check_range, with_newer_statuses};
use crate::mixed_headers::{check, matrix};
use crate::vp::{configuration, header, key_frame, vp9_key_frame, without};

fn record(profile: u8, chroma: u8) -> Value {
  let mut record = configuration();
  record["profile"] = json!(profile);
  record["bit_depth"] = json!(if profile < 2 { 8 } else { 10 });
  record["chroma_subsampling"] = json!(chroma);
  record
}

fn sampling(stream: &mut Value, claim: Value, possible: bool) {
  stream["video"]["chroma_format"] = claim;
  stream["video"]["chroma_format_provenance"] = json!("bitstream");
  check(stream, possible);
  stream["video"]["chroma_format_provenance"] = json!("declared");
  check(stream, true);
}

#[test]
fn vp8_cannot_use_identity_as_its_bitstream_matrix() {
  let mut configuration = record(0, 1);
  configuration["matrix_coefficients"] = json!(0);
  for status in with_newer_statuses(parsed()) {
    for (frame, record) in [
      (key_frame(), configuration.clone()),
      (json!({}), configuration.clone()),
      (key_frame(), json!({"version":2})),
    ] {
      let mut stream = header("vp8", &status, &frame);
      stream["codec_details"]["configuration"] = record;
      check(&stream, true);
      matrix(&mut stream, 0, "bitstream");
      check(&stream, false);
      stream["video"]["chroma_format"] = json!({"kind":"chroma_420"});
      stream["video"]["chroma_format_provenance"] = json!("bitstream");
      check(&stream, false);
      matrix(&mut stream, 0, "declared");
      check(&stream, true);
    }
    let mut stream = header("vp8", &status, &json!({"configuration":{"version":2}}));
    matrix(&mut stream, 0, "bitstream");
    stream["video"]["chroma_format"] = json!({"kind":"chroma_420"});
    stream["video"]["chroma_format_provenance"] = json!("bitstream");
    check(&stream, false);
  }
}

#[test]
fn vp9_bt_2020_keeps_both_luminance_modes_but_excludes_unrelated_matrices() {
  let mut frame = vp9_key_frame();
  frame["color_space"] = json!(5);
  for status in with_newer_statuses(parsed()) {
    for code in [0, 1, 3, 6, 8, 9, 10, 11, 17, 255] {
      let mut stream = header("vp9", &status, &frame);
      matrix(&mut stream, code, "bitstream");
      check(&stream, false);
      let mut known = record(0, 1);
      known["matrix_coefficients"] = json!(code);
      for configuration in [known, json!({"version":2})] {
        stream["codec_details"]["configuration"] = configuration;
        matrix(&mut stream, code, "bitstream");
        check(&stream, matches!(code, 9 | 10 | 3 | 255));
        matrix(&mut stream, code, "declared");
        check(&stream, true);
      }
    }
    let mut stream = header("vp9", &status, &frame);
    stream["codec_details"]["configuration"] = record(0, 1);
    matrix(&mut stream, 10, "bitstream");
    check(&stream, false);
  }
}

#[test]
fn forbidden_vp9_bits_leave_the_profile_in_force() {
  for profile in [1, 3] {
    let mut frame = vp9_key_frame();
    frame["profile"] = json!(profile);
    if profile == 3 {
      frame["reserved_zero"] = json!(false);
      frame["ten_or_twelve_bit"] = json!(false);
    }
    frame["subsampling_x"] = json!(true);
    frame["subsampling_y"] = json!(true);
    frame["color_reserved_zero"] = json!(false);
    for status in with_newer_statuses(parsed()) {
      let mut stream = header("vp9", &status, &frame);
      check(&stream, true);
      sampling(&mut stream, json!({"kind":"future_format"}), false);
      stream["codec_details"]["configuration"] = record(profile - 1, 1);
      sampling(&mut stream, json!({"kind":"chroma_420"}), false);
      sampling(&mut stream, json!({"kind":"future_format"}), false);
      for (code, kind) in [(2, "chroma_422"), (3, "chroma_444")] {
        stream["codec_details"]["configuration"] = record(profile, code);
        sampling(&mut stream, json!({"kind":kind}), true);
        sampling(&mut stream, json!({"kind":"future_format"}), true);
      }
      stream["codec_details"]["configuration"] = json!({"version":2});
      for kind in ["chroma_420", "chroma_411", "monochrome"] {
        sampling(&mut stream, json!({"kind":kind}), false);
      }
      for kind in ["chroma_422", "chroma_444", "future_format"] {
        sampling(&mut stream, json!({"kind":kind}), true);
      }
      sampling(
        &mut stream,
        json!({"kind":"other","other":{"horizontal":1,"vertical":2}}),
        true,
      );
    }
  }
}

#[test]
fn unfamiliar_sampling_needs_a_configuration_compatible_with_the_vp9_prefix() {
  for (profile, last) in [(1, "error_resilient_mode"), (3, "reserved_zero")] {
    let frame = json!({"profile":profile, last:false, "show_existing_frame":false, "frame_type":0, "show_frame":true});
    for status in with_newer_statuses(truncated()) {
      let mut stream = header("vp9", &status, &frame);
      for code in 0..=3 {
        let configured = if code < 2 { profile - 1 } else { profile };
        stream["codec_details"]["configuration"] = record(configured, code);
        sampling(&mut stream, json!({"kind":"future_format"}), code >= 2);
      }
    }
  }
  let partial = json!({
    "profile":1,"show_existing_frame":false,"frame_type":1,"show_frame":false,
    "error_resilient_mode":false,"intra_only":true,"reset_frame_context":0,
    "color_space":0,"color_range":false,"subsampling_x":true
  });
  let mut stream = header("vp9", &truncated(), &partial);
  for horizontal in [false, true] {
    stream["codec_details"]["subsampling_x"] = json!(horizontal);
    for code in [2, 3] {
      stream["codec_details"]["configuration"] = record(1, code);
      sampling(&mut stream, json!({"kind":"future_format"}), horizontal == (code == 2));
    }
  }
}

#[test]
fn vp8_matrix_and_range_require_their_own_configuration_fields() {
  for status in with_newer_statuses(parsed()) {
    let mut stream = header("vp8", &status, &key_frame());
    for (field, claim) in [
      ("matrix_coefficients", json!(1)),
      ("range", json!("limited")),
      ("range", json!("future_range")),
    ] {
      let origin = format!("{field}_provenance");
      stream["video"]["color"] = json!({field:claim, (&origin):"bitstream"});
      check(&stream, false);
      stream["video"]["color"][&origin] = json!("declared");
      check(&stream, true);
      stream["video"]["color"][&origin] = json!("bitstream");
      stream["codec_details"]["configuration"] = json!({"version":2});
      check(&stream, true);
      stream["codec_details"] = without(stream["codec_details"].take(), "configuration");
    }
    for frame in [key_frame(), json!({})] {
      let mut stream = header("vp8", &status, &frame);
      stream["codec_details"]["configuration"] = record(0, 1);
      for full in [false, true] {
        stream["codec_details"]["configuration"]["video_full_range_flag"] = json!(full);
        check_range(&mut stream, full);
      }
      stream["video"]["color"] = json!({"matrix_coefficients":9, "matrix_coefficients_provenance":"bitstream"});
      for matrix in [9, 1, 2] {
        stream["codec_details"]["configuration"]["matrix_coefficients"] = json!(matrix);
        check(&stream, matrix == 9);
      }
    }
  }
}

#[test]
fn a_cut_vp8_record_can_supply_range_before_the_matrix() {
  let prefix = without(without(record(0, 1), "initialization_data_size"), "matrix_coefficients");
  let mut stream = header("vp8", &truncated(), &json!({"configuration":prefix}));
  check_range(&mut stream, true);
  stream["video"]["color"] = json!({
    "range":"full","range_provenance":"bitstream", "matrix_coefficients":9,"matrix_coefficients_provenance":"bitstream"
  });
  check(&stream, false);
  stream["video"]["color"]["matrix_coefficients_provenance"] = json!("declared");
  check(&stream, true);
}
