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

//! The component limits of ITU-T T.81 Table B.2 and T.871 sections 6.1, 6.2 and 10.1 for the
//! depths of a bitstream (`consistency-check.md` section 4).

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::given::gives_stream;
use crate::header_evidence::with_newer_statuses;
use crate::mixed_headers::{check, components};
use crate::motion_jpeg::image;
use crate::vp::{header, without};

#[test]
fn jfif_requires_eight_bits_even_if_the_coding_process_allows_more() {
  for marker in [193, 194, 195, 202, 247] {
    for status in with_newer_statuses(truncated()) {
      let mut stream = header(
        "motion_jpeg",
        &status,
        &json!({
          "interchange_format_version":258, "frame_marker":marker,"components":[]
        }),
      );
      for precision in [None, Some(8), Some(12)] {
        if let Some(bits) = precision {
          stream["codec_details"]["sample_precision"] = json!(bits);
        }
        for claim in [8, 12] {
          let valid = claim == 8 && (precision == Some(8) || (precision.is_none() && marker == 247));
          components(&mut stream, &["luma"], claim);
          check(&stream, valid);
          stream["video"]["bit_depth"] = json!({"common":claim,"components":[]});
          check(&stream, valid);
          stream["video"]["bit_depth_provenance"] = json!("declared");
          check(&stream, true);
        }
      }
      stream["codec_details"] = without(stream["codec_details"].take(), "interchange_format_version");
      stream["codec_details"]["field_polarity"] = json!(0);
      stream["video"]["bit_depth_provenance"] = json!("bitstream");
      check(&stream, true);
    }
  }
}

#[test]
fn jfif_limits_depths_before_the_frame_count_and_across_later_markers() {
  for marker in [192, 194, 202, 247] {
    let mut fields =
      json!({"interchange_format_version":258,"frame_marker":marker,"sample_precision":8,"components":[]});
    check_depth_count(&fields, &[1, 2, 3, 4, 255], 3);
    fields["number_of_lines"] = json!(480);
    fields["samples_per_line"] = json!(640);
    fields["component_count"] = json!(1);
    check_depth_count(&fields, &[1, 2], 1);
    for invalid in [2, 4] {
      fields["component_count"] = json!(invalid);
      check_depth_count(&fields, &[1, 2, 3, 4], 0);
    }
  }
}

#[test]
fn each_depth_must_fit_a_different_jfif_plane() {
  let mut frame = without(image(), "field_polarity");
  frame["interchange_format_version"] = json!(258);
  for marker in [192, 247] {
    frame["frame_marker"] = json!(marker);
    let prefix = without(
      without(without(frame.clone(), "component_count"), "samples_per_line"),
      "number_of_lines",
    );
    let mut cut = header("motion_jpeg", &truncated(), &prefix);
    cut["codec_details"]["components"] = json!([]);
    for mut stream in [header("motion_jpeg", &parsed(), &frame), cut] {
      for (names, valid) in [
        (["luma", "chroma", "chroma"], true),
        (["chroma", "future_component", "luma"], true),
        (["luma", "luma", "luma"], false),
        (["luma", "chroma", "luma"], false),
        (["chroma", "chroma", "chroma"], false),
      ] {
        components(&mut stream, &names, 8);
        check(&stream, valid);
        stream["video"]["bit_depth_provenance"] = json!("declared");
        check(&stream, true);
      }
    }
  }
}

fn check_depth_count(fields: &Value, counts: &[usize], limit: usize) {
  for state in with_newer_statuses(truncated()) {
    let mut stream = header("motion_jpeg", &state, fields);
    for &count in counts {
      let depths: Vec<_> = (0..count)
        .map(|index| json!({"component":format!("plane_{index}"),"bits":8}))
        .collect();
      stream["video"]["bit_depth"] = json!({"components":depths});
      stream["video"]["bit_depth_provenance"] = json!("declared");
      check(&stream, true);
      stream["video"]["bit_depth_provenance"] = json!("bitstream");
      check(&stream, count <= limit);
    }
  }
}

#[test]
fn a_missing_jpeg_count_still_has_to_fit_one_byte() {
  for marker in [192, 247] {
    let fields = json!({"frame_marker":marker,"sample_precision":8,"components":[]});
    check_depth_count(&fields, &[255, 256], 255);
  }
}

#[test]
fn progressive_dct_limits_component_depths_even_before_the_count() {
  for marker in [0xc2, 0xca] {
    let mut fields = json!({"frame_marker":marker,"sample_precision":8,"components":[]});
    check_depth_count(&fields, &[4, 5, 255], 4);
    fields["number_of_lines"] = json!(480);
    fields["samples_per_line"] = json!(640);
    fields["component_count"] = json!(5);
    check_depth_count(&fields, &[4, 5], 4);
    fields["component_count"] = json!(3);
    check_depth_count(&fields, &[3, 4], 3);
  }
}

#[test]
fn the_frame_limits_component_depths_even_without_a_color_model() {
  let mut fields = without(image(), "field_polarity");
  let mut stream = header("motion_jpeg", &parsed(), &fields);
  stream["video"]["bit_depth_provenance"] = json!("bitstream");
  let depths = json!([
    {"component":"red","bits":8}, {"component":"green","bits":8}, {"component":"blue","bits":8}
  ]);
  stream["video"]["bit_depth"] = json!({"components":depths});
  round_trip(&stream);
  for count in [2, 1] {
    fields["component_count"] = json!(count);
    fields["components"].as_array_mut().unwrap().truncate(count);
    stream["codec_details"] = header("motion_jpeg", &parsed(), &fields)["codec_details"].take();
    stream["video"]["bit_depth"]["components"] = depths.clone();
    assert!(!gives_stream(&stream));
    stream["video"]["bit_depth"]["components"]
      .as_array_mut()
      .unwrap()
      .truncate(count);
    round_trip(&stream);
  }
  stream["video"]["bit_depth"]["components"][0]["component"] = json!("future_component");
  round_trip(&stream);
  stream["video"]["bit_depth_provenance"] = json!("declared");
  stream["video"]["bit_depth"]["components"] = depths;
  round_trip(&stream);
}
