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

//! Motion JPEG details, JSON guide section 8.10.

use cc_media_probe::details::MotionJpegComponent;
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
use crate::stream_records::reads_stream;
use crate::vp::{header, malformed, without};

fn component(identifier: &str, horizontal: u8, vertical: u8, selector: u8) -> Value {
  json!({
    "identifier": identifier, "horizontal_sampling_factor": horizontal, "vertical_sampling_factor": vertical,
    "quantization_table_selector": selector
  })
}

fn image() -> Value {
  json!({
    "field_polarity": 0, "frame_marker": 192, "sample_precision": 8, "number_of_lines": 480, "samples_per_line": 640,
    "component_count": 3,
    "components": [component("1", 2, 1, 0), component("2", 1, 1, 1), component("3", 1, 1, 1)]
  })
}

fn reads(status: &Value, members: &Value) -> bool {
  reads_stream(&header("motion_jpeg", status, members))
}

#[test]
fn an_image_reads_whole_with_its_components() {
  round_trip(&header("motion_jpeg", &parsed(), &image()));
  round_trip(&header(
    "motion_jpeg",
    &parsed(),
    &with(
      without(image(), "field_polarity"),
      "interchange_format_version",
      json!(258),
    ),
  ));
  // JFIF's version and OpenDML's polarity each come from the segment that follows SOI at once, so never both (the
  // review of revision 209).
  assert!(!reads(
    &parsed(),
    &with(image(), "interchange_format_version", json!(258))
  ));
  let read: MotionJpegComponent = serde_json::from_value(component("7", 4, 4, 3)).unwrap();
  assert_eq!((read.identifier(), read.vertical_sampling_factor()), (Some(7), Some(4)));
  // A component is read whole, each sampling factor within its 4 bits.
  for wrong in [
    without(component("1", 2, 1, 0), "quantization_table_selector"),
    component("1", 16, 1, 0),
    json!({"identifier": 1, "horizontal_sampling_factor": 1, "vertical_sampling_factor": 1, "quantization_table_selector": 0}),
  ] {
    assert!(
      serde_json::from_value::<MotionJpegComponent>(wrong.clone()).is_err(),
      "{wrong}"
    );
    let mut members = image();
    members["components"][0] = wrong;
    assert!(!reads(&parsed(), &members));
  }
  for marker in [0xc5, 0xd8, 0] {
    assert!(
      !reads(&parsed(), &with(image(), "frame_marker", json!(marker))),
      "{marker}"
    );
  }
}

#[test]
fn the_components_follow_their_count() {
  let mut fewer = image();
  fewer["components"].as_array_mut().unwrap().pop();
  round_trip(&header("motion_jpeg", &truncated(), &fewer));
  round_trip(&header("motion_jpeg", &malformed(), &fewer));
  assert!(!reads(&parsed(), &fewer));
  assert!(!reads(&parsed(), &with(image(), "component_count", json!(2))));
  assert!(!reads(&truncated(), &without(image(), "component_count")));
  // The frame's fields come in order; the segments before it may stand alone.
  assert!(!reads(&truncated(), &without(image(), "sample_precision")));
  round_trip(&header(
    "motion_jpeg",
    &truncated(),
    &json!({"field_polarity": 1, "components": []}),
  ));
  round_trip(&header(
    "motion_jpeg",
    &truncated(),
    &json!({"frame_marker": 194, "components": []}),
  ));
}

#[test]
fn a_marker_reserved_for_extensions_keeps_the_fields_before_it() {
  let later = json!({"field_polarity": 0, "frame_marker": 247, "components": []});
  round_trip(&header("motion_jpeg", &unsupported(), &later));
  assert!(!reads(&unsupported(), &with(image(), "frame_marker", json!(247))));
  assert!(!reads(&unsupported(), &image()));
}

#[test]
fn the_two_planes_must_match_their_own_retained_components() {
  let mut fields = image();
  fields["components"][0]["horizontal_sampling_factor"] = json!(4);
  fields["components"][2]["horizontal_sampling_factor"] = json!(2);
  let mut video = header("motion_jpeg", &parsed(), &fields);
  video["video"]["chroma_format"] = json!({"kind":"asymmetric", "asymmetric":{
    "blue_difference":{"horizontal":4,"vertical":1},"red_difference":{"horizontal":2,"vertical":1}
  }});
  video["video"]["chroma_format_provenance"] = json!("bitstream");
  video["video"]["bit_depth"] = json!({"common":8,"components":[]});
  video["video"]["bit_depth_provenance"] = json!("bitstream");
  round_trip(&video);
  let mut changed = video.clone();
  changed["video"]["bit_depth"]["common"] = json!(12);
  assert!(!reads_stream(&changed));
  video["codec_details"]["components"].as_array_mut().unwrap().swap(1, 2);
  assert!(!reads_stream(&video));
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
    assert!(!reads_stream(&stream));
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
