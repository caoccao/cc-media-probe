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

//! ProRes details, JSON guide and `consistency-check.md` section 8.10.

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
use crate::given::gives_stream;
use crate::stream_records::reads_stream;
use crate::vp::{header, malformed, without};

fn frame() -> Value {
  json!({
    "frame_size": 36, "frame_header_size": 20, "bitstream_version": 0, "encoder_identifier": "61706c30",
    "horizontal_size": 1920, "vertical_size": 1080, "chroma_format": 2, "interlace_mode": 0,
    "aspect_ratio_information": 3, "frame_rate_code": 4, "color_primaries": 1, "transfer_characteristic": 1,
    "matrix_coefficients": 1, "alpha_channel_type": 0, "load_luma_quantization_matrix": false,
    "load_chroma_quantization_matrix": false
  })
}

/// Whether the reader takes these details beside that header state.
fn reads(status: &Value, members: &Value) -> bool {
  reads_stream(&header("prores", status, members))
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(status: &Value, members: &Value) -> bool {
  gives_stream(&header("prores", status, members))
}

/// The fields of `frame()` in the order of the reader, each byte's together.
const ORDER: [&[&str]; 13] = [
  &["frame_size"],
  &["frame_header_size"],
  &["bitstream_version"],
  &["encoder_identifier"],
  &["horizontal_size"],
  &["vertical_size"],
  &["chroma_format", "interlace_mode"],
  &["aspect_ratio_information", "frame_rate_code"],
  &["color_primaries"],
  &["transfer_characteristic"],
  &["matrix_coefficients"],
  &["alpha_channel_type"],
  &["load_luma_quantization_matrix", "load_chroma_quantization_matrix"],
];

/// `frame()` through its first `count` reads.
fn through(count: usize) -> Value {
  let whole = frame();
  let mut prefix = json!({});
  for name in ORDER.iter().take(count).flat_map(|names| names.iter()) {
    prefix[*name] = whole[*name].clone();
  }
  prefix
}

#[test]
fn a_frame_and_a_block_read_whole() {
  round_trip(&header("prores", &parsed(), &frame()));
  round_trip(&header("prores", &parsed(), &without(frame(), "frame_size")));
  for (field, wrong) in [
    ("chroma_format", json!(4)),
    ("interlace_mode", json!(4)),
    ("aspect_ratio_information", json!(16)),
    ("frame_rate_code", json!(16)),
    ("alpha_channel_type", json!(16)),
  ] {
    assert!(!reads(&parsed(), &with(frame(), field, wrong)), "{field}");
  }
  // The fields of one byte come together.
  for field in ["interlace_mode", "frame_rate_code", "load_chroma_quantization_matrix"] {
    assert!(!gives(&truncated(), &without(frame(), field)), "{field}");
  }
}

#[test]
fn a_cut_keeps_a_prefix_and_parsed_needs_every_field() {
  for count in [1, 2, 3, 6, 11] {
    let prefix = through(count);
    round_trip(&header("prores", &truncated(), &prefix));
    assert!(!gives(&parsed(), &prefix), "{count}");
  }
  assert!(!gives(&truncated(), &without(frame(), "horizontal_size")));
}

#[test]
fn malformed_sizes_end_the_fields_where_they_show() {
  let short = json!({ "frame_size": 11 });
  round_trip(&header("prores", &malformed(), &short));
  assert!(!gives(&malformed(), &with(through(2), "frame_size", json!(11))));
  for size in [3, 29] {
    let stopped = with(through(2), "frame_header_size", json!(size));
    round_trip(&header("prores", &malformed(), &stopped));
    assert!(
      !gives(&malformed(), &with(through(3), "frame_header_size", json!(size))),
      "{size}"
    );
  }
  let stopped = with(through(3), "frame_header_size", json!(19));
  round_trip(&header("prores", &malformed(), &stopped));
  assert!(!gives(&malformed(), &with(through(4), "frame_header_size", json!(19))));
  // A header too short for the matrices that its flags load.
  let loaded = with(frame(), "load_luma_quantization_matrix", json!(true));
  round_trip(&header("prores", &malformed(), &loaded));
  assert!(!gives(&parsed(), &loaded));
  let room = with(with(loaded, "frame_header_size", json!(84)), "frame_size", json!(100));
  round_trip(&header("prores", &parsed(), &room));
}

#[test]
fn a_later_version_keeps_the_fields_through_it() {
  let later = with(through(3), "bitstream_version", json!(2));
  round_trip(&header("prores", &unsupported(), &later));
  round_trip(&header(
    "prores",
    &unsupported(),
    &with(later.clone(), "frame_header_size", json!(4)),
  ));
  assert!(!gives(&unsupported(), &with(frame(), "bitstream_version", json!(2))));
  assert!(!gives(&unsupported(), &frame()));
}

#[test]
fn unfamiliar_scan_and_order_each_need_a_source() {
  for (fields, scan, order) in [
    (through(6), false, false),
    (through(7), true, false),
    (with(through(7), "interlace_mode", json!(1)), true, true),
  ] {
    for state in crate::header_evidence::with_newer_statuses(truncated()) {
      for (field, supplied) in [("scan_type", scan), ("field_order", order)] {
        let mut stream = header("prores", &state, &fields);
        let origin = format!("{field}_provenance");
        stream["video"][field] = json!("future_value");
        stream["video"][&origin] = json!("bitstream");
        crate::mixed_headers::check(&stream, supplied);
        stream["video"][&origin] = json!("declared");
        crate::mixed_headers::check(&stream, true);
      }
    }
  }
}

#[test]
fn the_frame_supports_a_field_order_independently_of_the_declared_scan() {
  let mut video = header("prores", &parsed(), &with(frame(), "interlace_mode", json!(1)));
  video["video"]["scan_type"] = json!("interlaced");
  video["video"]["scan_type_provenance"] = json!("declared");
  video["video"]["field_order"] = json!("top_field_first");
  video["video"]["field_order_provenance"] = json!("bitstream");
  video["video"]["embedded_alpha"] = json!(false);
  round_trip(&video);
  let mut other = video.clone();
  other["video"]["embedded_alpha"] = json!(true);
  assert!(!gives_stream(&other));
  video["video"]["field_order"] = json!("bottom_field_first");
  assert!(!gives_stream(&video));
  video["video"]["field_order_provenance"] = json!("declared");
  round_trip(&video);
}
