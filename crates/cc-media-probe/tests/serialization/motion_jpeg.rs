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

//! Motion JPEG details, JSON guide and `consistency-check.md` section 8.10.

use cc_media_probe::details::MotionJpegComponent;
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
use crate::given::Verdict::{Later, Malformed};
use crate::given::{gives_stream, verdict_of};
use crate::header_evidence::with_newer_statuses;
use crate::mixed_headers::{check, components};
use crate::vp::{header, malformed, without};

fn component(identifier: &str, horizontal: u8, vertical: u8, selector: u8) -> Value {
  json!({
    "identifier": identifier, "horizontal_sampling_factor": horizontal, "vertical_sampling_factor": vertical,
    "quantization_table_selector": selector
  })
}

pub(super) fn image() -> Value {
  json!({
    "field_polarity": 0, "frame_marker": 192, "sample_precision": 8, "number_of_lines": 480, "samples_per_line": 640,
    "component_count": 3,
    "components": [component("1", 2, 1, 0), component("2", 1, 1, 1), component("3", 1, 1, 1)]
  })
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(status: &Value, members: &Value) -> bool {
  gives_stream(&header("motion_jpeg", status, members))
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
  assert!(!gives(
    &parsed(),
    &with(image(), "interchange_format_version", json!(258))
  ));
  let read: MotionJpegComponent = serde_json::from_value(component("7", 4, 4, 3)).unwrap();
  assert_eq!((read.identifier(), read.vertical_sampling_factor()), (Some(7), Some(4)));
  // A component is read whole, each sampling factor within its 4 bits, which alone is the reader's rule.
  let numbered = json!({
    "identifier": 1, "horizontal_sampling_factor": 1, "vertical_sampling_factor": 1, "quantization_table_selector": 0
  });
  for (wrong, refused) in [
    (without(component("1", 2, 1, 0), "quantization_table_selector"), Later),
    (component("1", 16, 1, 0), Malformed),
    (numbered, Malformed),
  ] {
    let read = serde_json::from_value::<MotionJpegComponent>(wrong.clone());
    assert_eq!(read.is_ok(), refused == Later, "{wrong}");
    let mut members = image();
    members["components"][0] = wrong;
    let stream = header("motion_jpeg", &parsed(), &members);
    assert_eq!(verdict_of(&stream), refused, "{stream}");
  }
  for marker in [0xc5, 0xd8, 0] {
    assert!(
      !gives(&parsed(), &with(image(), "frame_marker", json!(marker))),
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
  assert!(!gives(&parsed(), &fewer));
  assert!(!gives(&parsed(), &with(image(), "component_count", json!(2))));
  assert!(!gives(&truncated(), &without(image(), "component_count")));
  // The frame's fields come in order; the segments before it may stand alone.
  assert!(!gives(&truncated(), &without(image(), "sample_precision")));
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
  assert!(!gives(&unsupported(), &with(image(), "frame_marker", json!(247))));
  assert!(!gives(&unsupported(), &image()));
}

#[test]
fn a_jpeg_application_marker_identifies_the_model_before_the_count() {
  let prefix = json!({"frame_marker":192,"sample_precision":8,"components":[]});
  let mut unknown = header("motion_jpeg", &truncated(), &prefix);
  components(&mut unknown, &["red"], 8);
  check(&unknown, true);
  for (marker, value) in [("field_polarity", 0), ("interchange_format_version", 258)] {
    let mut stream = unknown.clone();
    stream["codec_details"][marker] = json!(value);
    check(&stream, false);
    components(&mut stream, &["luma", "chroma"], 8);
    check(&stream, true);
    stream["codec_details"]["number_of_lines"] = json!(480);
    stream["codec_details"]["samples_per_line"] = json!(640);
    stream["codec_details"]["component_count"] = json!(1);
    components(&mut stream, &["chroma"], 8);
    check(&stream, false);
    components(&mut stream, &["luma"], 8);
    check(&stream, true);
  }
}

#[test]
fn a_newer_frame_keeps_the_color_model_from_the_application_marker() {
  for status in with_newer_statuses(parsed()) {
    let fields = json!({"frame_marker":247,"sample_precision":8,"components":[]});
    let mut stream = header("motion_jpeg", &status, &fields);
    components(&mut stream, &["red"], 8);
    check(&stream, true);
    for (marker, value) in [("field_polarity", 0), ("interchange_format_version", 258)] {
      let mut marked = stream.clone();
      marked["codec_details"][marker] = json!(value);
      check(&marked, false);
      let mut earlier = marked.clone();
      earlier["codec_details"] = without(earlier["codec_details"].take(), "sample_precision");
      check(&earlier, false);
      components(&mut earlier, &["luma"], 12);
      check(&earlier, marker == "field_polarity");
      marked["video"]["bit_depth_provenance"] = json!("declared");
      check(&marked, true);
      components(&mut marked, &["luma"], 12);
      check(&marked, false);
      for name in ["luma", "chroma", "future_component"] {
        components(&mut marked, &[name], 8);
        check(&marked, true);
      }
      marked["codec_details"]["number_of_lines"] = json!(480);
      marked["codec_details"]["samples_per_line"] = json!(640);
      marked["codec_details"]["component_count"] = json!(1);
      components(&mut marked, &["chroma"], 8);
      check(&marked, false);
      components(&mut marked, &["luma"], 8);
      check(&marked, true);
    }
  }
}

#[test]
fn a_newer_frame_cannot_have_two_initial_application_markers() {
  let fields = with(image(), "frame_marker", json!(247));
  for status in with_newer_statuses(parsed()) {
    check(&header("motion_jpeg", &status, &fields), true);
    let both = with(fields.clone(), "interchange_format_version", json!(258));
    check(&header("motion_jpeg", &status, &both), Later);
  }
}

#[test]
fn a_newer_frame_keeps_the_component_count_before_any_factors_arrive() {
  for status in with_newer_statuses(parsed()) {
    let mut fields = with(without(image(), "field_polarity"), "frame_marker", json!(247));
    fields["components"] = json!([]);
    for (marker, value) in [("interchange_format_version", 258), ("field_polarity", 0)] {
      for count in [1, 3] {
        let mut stream = header("motion_jpeg", &status, &fields);
        stream["codec_details"][marker] = json!(value);
        stream["codec_details"]["component_count"] = json!(count);
        for kind in ["chroma_420", "monochrome", "future_sampling"] {
          stream["video"]["chroma_format"] = json!({"kind":kind});
          stream["video"]["chroma_format_provenance"] = json!("bitstream");
          check(
            &stream,
            kind == "future_sampling" || (kind == "monochrome") == (count == 1),
          );
          stream["video"]["chroma_format_provenance"] = json!("declared");
          check(&stream, true);
        }
      }
    }
  }
}

fn asymmetric(blue: (u8, u8), red: (u8, u8)) -> Value {
  json!({"kind":"asymmetric", "asymmetric":{
    "blue_difference":{"horizontal":blue.0,"vertical":blue.1},
    "red_difference":{"horizontal":red.0,"vertical":red.1}
  }})
}

#[test]
fn an_unread_luma_grid_must_fit_both_chroma_planes() {
  let mut fields = with(without(image(), "field_polarity"), "frame_marker", json!(247));
  fields["components"] = json!([]);
  for status in with_newer_statuses(truncated()) {
    for (marker, value) in [("interchange_format_version", 258), ("field_polarity", 0)] {
      let mut stream = header("motion_jpeg", &status, &fields);
      stream["codec_details"][marker] = json!(value);
      for (claim, fits) in [
        (json!({"kind":"other","other":{"horizontal":5,"vertical":1}}), false),
        (json!({"kind":"other","other":{"horizontal":3,"vertical":4}}), true),
        (asymmetric((2, 1), (3, 1)), false),
        (asymmetric((1, 3), (1, 2)), false),
        (asymmetric((4, 1), (2, 3)), true),
        (asymmetric((1, 3), (2, 1)), true),
      ] {
        stream["video"]["chroma_format"] = claim;
        stream["video"]["chroma_format_provenance"] = json!("bitstream");
        check(&stream, fits);
        let mut earlier = stream.clone();
        earlier["codec_details"] = without(earlier["codec_details"].take(), "component_count");
        check(&earlier, fits);
        stream["video"]["chroma_format_provenance"] = json!("declared");
        check(&stream, true);
      }
    }
  }
}

#[test]
fn known_color_components_leave_no_plane_for_embedded_alpha() {
  for (marker, value) in [("interchange_format_version", 258), ("field_polarity", 0)] {
    for (count, kind) in [(1, "monochrome"), (3, "chroma_422")] {
      let mut fields = with(without(image(), "field_polarity"), "frame_marker", json!(247));
      fields[marker] = json!(value);
      fields["component_count"] = json!(count);
      for kept in [count, 0] {
        fields["components"].as_array_mut().unwrap().truncate(kept);
        for status in with_newer_statuses(if kept == count { parsed() } else { truncated() }) {
          let mut stream = header("motion_jpeg", &status, &fields);
          stream["video"]["chroma_format"] = json!({"kind":kind});
          stream["video"]["chroma_format_provenance"] = json!("bitstream");
          stream["video"]["supplemental_alpha"] = json!(true);
          check(&stream, true);
          let mut depth = stream.clone();
          components(&mut depth, &["alpha"], 8);
          check(&depth, false);
          depth["video"]["bit_depth_provenance"] = json!("declared");
          check(&depth, true);
          stream["video"]["embedded_alpha"] = json!(true);
          check(&stream, false);
          stream["video"]["embedded_alpha"] = json!(false);
          check(&stream, true);
        }
      }
    }
  }
}

#[test]
fn bitstream_sampling_accounts_for_the_planes_before_the_count_arrives() {
  for (marker, value) in [("interchange_format_version", 258), ("field_polarity", 0)] {
    for status in with_newer_statuses(truncated()) {
      for kind in ["monochrome", "chroma_422"] {
        let fields = json!({marker:value, "frame_marker":247,"sample_precision":8,"components":[]});
        let mut stream = header("motion_jpeg", &status, &fields);
        stream["video"]["chroma_format"] = json!({"kind":kind});
        stream["video"]["chroma_format_provenance"] = json!("bitstream");
        stream["video"]["supplemental_alpha"] = json!(true);
        check(&stream, true);
        let mut signaled = stream.clone();
        signaled["video"]["embedded_alpha"] = json!(true);
        check(&signaled, false);
        signaled["video"]["chroma_format_provenance"] = json!("declared");
        // JFIF alone already assigns every possible plane, even with no bitstream sampling.
        check(&signaled, marker == "field_polarity");
        components(&mut stream, &["alpha"], 8);
        check(&stream, false);
        stream["video"]["chroma_format"] = json!({"kind":"future_sampling"});
        check(&stream, marker == "field_polarity");
      }
    }
  }
}

#[test]
fn a_jpeg_frame_has_one_precision_even_before_the_precision_byte() {
  for (marker, value) in [("interchange_format_version", 258), ("field_polarity", 0)] {
    let fields = json!({marker:value,"frame_marker":247,"components":[]});
    for status in with_newer_statuses(truncated()) {
      let mut stream = header("motion_jpeg", &status, &fields);
      stream["video"]["chroma_format"] = json!({"kind":"chroma_422"});
      stream["video"]["chroma_format_provenance"] = json!("bitstream");
      for depth in [8, 12] {
        components(&mut stream, &["luma", "chroma"], depth);
        check(&stream, marker == "field_polarity" || depth == 8);
      }
      stream["video"]["bit_depth"]["components"][0]["bits"] = json!(8);
      check(&stream, false);
      stream["video"]["bit_depth_provenance"] = json!("declared");
      check(&stream, true);
      stream["video"]["bit_depth_provenance"] = json!("bitstream");
      stream["video"]["bit_depth"] = json!({"common":256,"components":[]});
      check(&stream, false);
    }
  }
}

#[test]
fn implied_motion_jpeg_counts_limit_depths_even_before_precision() {
  for precision in [false, true] {
    let mut fields = json!({"interchange_format_version":258,"frame_marker":247,"components":[]});
    if precision {
      fields["sample_precision"] = json!(8);
    }
    let mut stream = header("motion_jpeg", &truncated(), &fields);
    stream["video"]["chroma_format_provenance"] = json!("bitstream");
    stream["video"]["chroma_format"] = json!({"kind":"monochrome"});
    components(&mut stream, &["luma"], 8);
    check(&stream, true);
    components(&mut stream, &["luma", "future_component"], 8);
    check(&stream, false);
    stream["video"]["chroma_format"] = json!({"kind":"chroma_422"});
    check(&stream, true);
    components(
      &mut stream,
      &["luma", "chroma", "future_component", "another_component"],
      8,
    );
    check(&stream, false);
    stream["video"]["bit_depth_provenance"] = json!("declared");
    check(&stream, true);
  }
}

#[test]
fn each_retained_jpeg_component_constrains_the_bitstream_sampling() {
  let mut fields = with(without(image(), "field_polarity"), "frame_marker", json!(247));
  fields["interchange_format_version"] = json!(258);
  for kept in [2, 1, 3] {
    for status in with_newer_statuses(if kept == 3 { parsed() } else { truncated() }) {
      let mut stream = header("motion_jpeg", &status, &fields);
      stream["codec_details"]["components"]
        .as_array_mut()
        .unwrap()
        .truncate(kept);
      for (format, allowed) in [
        (json!({"kind":"chroma_444"}), kept == 1),
        (json!({"kind":"chroma_422"}), true),
        (json!({"kind":"chroma_420"}), false),
        (json!({"kind":"chroma_411"}), false),
        (asymmetric((2, 1), (1, 1)), kept < 3),
        (asymmetric((1, 1), (2, 1)), kept == 1),
        (asymmetric((2, 1), (4, 1)), false),
      ] {
        stream["video"]["chroma_format"] = format;
        stream["video"]["chroma_format_provenance"] = json!("bitstream");
        check(&stream, allowed);
      }
      stream["codec_details"]["frame_marker"] = json!(192);
      stream["video"]["chroma_format"] = json!({"kind":"chroma_422"});
      check(&stream, kept == 3);
    }
  }
}

#[test]
fn a_newer_frame_must_admit_the_claimed_vertical_ratios() {
  let mut fields = with(image(), "frame_marker", json!(247));
  fields["components"] = json!([component("1", 1, 2, 0), component("2", 1, 1, 1)]);
  let mut stream = header("motion_jpeg", &parsed(), &fields);
  stream["video"]["chroma_format_provenance"] = json!("bitstream");
  stream["video"]["chroma_format"] = json!({"kind":"other","other":{"horizontal":1,"vertical":2}});
  check(&stream, true);
  for (name, value) in [
    ("identifier", json!("1")),
    ("vertical_sampling_factor", json!(0)),
    ("vertical_sampling_factor", json!(2)),
    ("vertical_sampling_factor", json!(3)),
  ] {
    let mut wrong = stream.clone();
    wrong["codec_details"]["components"][1][name] = value;
    check(&wrong, false);
  }
  stream["codec_details"]["components"][0]["vertical_sampling_factor"] = json!(0);
  check(&stream, false);
  stream["codec_details"]["components"]
    .as_array_mut()
    .unwrap()
    .push(component("3", 1, 1, 1));
  check(&stream, false);
}

#[test]
fn the_two_planes_must_match_their_own_retained_components() {
  let mut fields = image();
  fields["components"][0]["horizontal_sampling_factor"] = json!(4);
  fields["components"][2]["horizontal_sampling_factor"] = json!(2);
  let mut video = header("motion_jpeg", &parsed(), &fields);
  video["video"]["chroma_format"] = asymmetric((4, 1), (2, 1));
  video["video"]["chroma_format_provenance"] = json!("bitstream");
  video["video"]["bit_depth"] = json!({"common":8,"components":[]});
  video["video"]["bit_depth_provenance"] = json!("bitstream");
  round_trip(&video);
  let mut changed = video.clone();
  changed["video"]["bit_depth"]["common"] = json!(12);
  assert!(!gives_stream(&changed));
  video["codec_details"]["components"].as_array_mut().unwrap().swap(1, 2);
  assert!(!gives_stream(&video));
}
