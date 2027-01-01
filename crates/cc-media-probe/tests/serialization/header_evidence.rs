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

//! A new header state alone leaves eligibility open. The recognized layout still determines which
//! bitstream fields the header can supply (JSON guide section 9; `consistency-check.md` sections 4 and 5).

use serde_json::{Value, json};

use crate::ac3::{parsed, truncated};
use crate::given::{Verdict, gives_a};
use crate::mixed_headers::{check, components};
use crate::stream_records::codec_header;
use crate::vp::{configuration, header, key_frame, vp9_key_frame, without};

pub(super) fn with_newer_statuses(known: Value) -> [Value; 3] {
  [
    known,
    json!({"state":"future_state"}),
    json!({"state":"identified", "identification":"future_identification"}),
  ]
}

fn check_odd_profile(frame: &Value) {
  for status in with_newer_statuses(truncated()) {
    let mut stream = header("vp9", &status, frame);
    for (claim, possible) in [
      (json!({"kind":"chroma_422"}), true),
      (json!({"kind":"chroma_444"}), true),
      (json!({"kind":"other","other":{"horizontal":1,"vertical":2}}), true),
      (json!({"kind":"future_format"}), true),
      (json!({"kind":"monochrome"}), false),
      (json!({"kind":"chroma_411"}), false),
      (json!({"kind":"chroma_420"}), false),
    ] {
      stream["video"]["chroma_format"] = claim;
      stream["video"]["chroma_format_provenance"] = json!("bitstream");
      check(&stream, possible);
      stream["video"]["chroma_format_provenance"] = json!("declared");
      check(&stream, true);
    }
    stream["video"]["chroma_format_provenance"] = json!("bitstream");
    stream["codec_details"]["configuration"] = configuration();
    check(&stream, false);
    stream["codec_details"] = without(stream["codec_details"].take(), "configuration");
    stream["video"]["chroma_format"] = json!({"kind":"chroma_444"});
    check(&stream, false);
  }
}

#[test]
fn vp9_color_space_constrains_sampling_before_either_bit() {
  // The reset field puts the end of color_space at bit 40, before color_range.
  check_odd_profile(&json!({
    "profile":3,"reserved_zero":false,"show_existing_frame":false,"frame_type":1,"show_frame":false,
    "error_resilient_mode":false,"intra_only":true,"reset_frame_context":0,"ten_or_twelve_bit":false,
    "color_space":0, "configuration":{"version":2}
  }));
}

#[test]
fn an_odd_vp9_profile_constrains_sampling_before_color_space() {
  // The first byte ends after error_resilient_mode in profile 1 and show_frame in profile 3.
  for (profile, last) in [(1, "error_resilient_mode"), (3, "reserved_zero")] {
    check_odd_profile(&json!({
      "profile":profile,last:false,"show_existing_frame":false,"frame_type":0,"show_frame":true,
      "configuration":{"version":2}
    }));
  }
}

#[test]
fn a_high_vp9_profile_needs_one_precision_before_the_depth_bit() {
  for profile in [2, 3] {
    let mut frame = json!({
      "profile":profile, "show_existing_frame":false, "frame_type":0, "show_frame":true,
      "configuration":{"version":2}
    });
    let last = if profile == 3 {
      "reserved_zero"
    } else {
      "error_resilient_mode"
    };
    frame[last] = json!(false);
    for status in with_newer_statuses(truncated()) {
      let mut stream = header("vp9", &status, &frame);
      for depth in [10, 12] {
        components(&mut stream, &["luma", "chroma"], depth);
        check(&stream, true);
      }
      stream["video"]["bit_depth"]["components"][0]["bits"] = json!(10);
      check(&stream, false);
      stream["video"]["bit_depth_provenance"] = json!("declared");
      check(&stream, true);
      components(&mut stream, &["luma"], 8);
      check(&stream, false);
      stream["video"]["bit_depth"] = json!({"common":11,"components":[]});
      check(&stream, false);
      stream["video"]["bit_depth"]["common"] = json!(10);
      check(&stream, true);
      stream["codec_details"] = without(stream["codec_details"].take(), "configuration");
      check(&stream, false);
      stream["codec_details"]["configuration"] = configuration();
      check(&stream, true);
      stream["codec_details"]["configuration"]["profile"] = json!(0);
      stream["codec_details"]["configuration"]["bit_depth"] = json!(8);
      stream["video"]["bit_depth"]["common"] = json!(8);
      check(&stream, false);
    }
  }
}

pub(super) fn check_range(stream: &mut Value, full: bool) {
  for (range, agrees) in [("full", full), ("limited", !full), ("future_range", true)] {
    stream["video"]["color"] = json!({"range":range,"range_provenance":"bitstream"});
    check(stream, agrees);
    stream["video"]["color"]["range_provenance"] = json!("declared");
    check(stream, true);
  }
}

#[test]
fn a_vp9_range_comes_from_the_frame_before_the_configuration() {
  let mut rgb = without(vp9_key_frame(), "color_range");
  rgb["profile"] = json!(1);
  rgb["color_space"] = json!(7);
  rgb["color_reserved_zero"] = json!(false);
  let mut partial = json!({
    "profile":1,"show_existing_frame":false,"frame_type":1,"show_frame":false,
    "error_resilient_mode":false,"intra_only":true,"reset_frame_context":0,
    "color_space":0,"color_range":false,"subsampling_x":true
  });
  for status in with_newer_statuses(parsed()) {
    let mut stream = header("vp9", &status, &rgb);
    check_range(&mut stream, true);
    stream["codec_details"]["configuration"] = configuration();
    stream["codec_details"]["configuration"]["video_full_range_flag"] = json!(false);
    check_range(&mut stream, true);
    // In profile 0 sRGB is forbidden. Only the configuration supplies the range.
    stream["codec_details"] = without(stream["codec_details"].take(), "color_reserved_zero");
    stream["codec_details"]["profile"] = json!(0);
    check_range(&mut stream, false);
  }
  for status in with_newer_statuses(truncated()) {
    for full in [false, true] {
      partial["color_range"] = json!(full);
      let mut stream = header("vp9", &status, &partial);
      check_range(&mut stream, full);
      stream["codec_details"]["configuration"] = json!({"version":2});
      check_range(&mut stream, full);
    }
  }
}

#[test]
fn a_vp9_range_needs_a_source_when_the_frame_supplies_none() {
  let mut stream = header(
    "vp9",
    &truncated(),
    &json!({
      "profile":0,"show_existing_frame":false,"frame_type":0,"show_frame":true,"error_resilient_mode":false
    }),
  );
  stream["video"]["color"] = json!({"range":"limited","range_provenance":"bitstream"});
  check(&stream, false);
  stream["video"]["color"]["range"] = json!("future_range");
  check(&stream, false);
  stream["codec_details"]["configuration"] = json!({"version":2});
  for range in ["limited", "full", "future_range"] {
    stream["video"]["color"]["range"] = json!(range);
    check(&stream, true);
  }
  stream["codec_details"]["configuration"] = configuration();
  check_range(&mut stream, true);
}

#[test]
fn unspecified_color_codes_are_only_raw_evidence() {
  use cc_media_probe::model::ColorDescription;
  for field in ["matrix_coefficients", "primaries", "transfer_characteristics"] {
    let mut stream = header("vp9", &parsed(), &json!({"configuration":{"version":2}}));
    for provenance in ["bitstream", "declared", "future_origin"] {
      for (code, own) in [(1, Verdict::Given), (255, Verdict::Given), (2, Verdict::Malformed)] {
        let color = json!({field:code, (format!("{field}_provenance")):provenance});
        stream["video"]["color"] = color.clone();
        check(&stream, own);
        let is_read = serde_json::from_value::<ColorDescription>(color).is_ok();
        assert_eq!(is_read, own == Verdict::Given);
      }
    }
    stream["video"] = without(stream["video"].take(), "color");
    stream["codec_details"]["configuration"] = configuration();
    let raw = if field == "primaries" { "color_primaries" } else { field };
    stream["codec_details"]["configuration"][raw] = json!(2);
    check(&stream, true);
  }
}

fn opus() -> Value {
  json!({
    "version":1, "output_channel_count":2, "pre_skip":312, "input_sample_rate":48000,
    "output_gain":0, "channel_mapping_family":0
  })
}

fn reject_exact(mut stream: Value, field: &str, rational: bool) {
  check(&stream, true);
  stream["codec_details"]["exact_values"] = json!([{
    "field":field, "owner":{"kind":"stream", "index":0, "chapter_path":[]}, "stream":0,
    "numerator":"9007199254740992", "inputs":[]
  }]);
  if rational {
    stream["codec_details"]["exact_values"][0]["denominator"] = json!("1");
  }
  assert!(
    serde_json::from_value::<cc_media_probe::details::ExactValue>(stream["codec_details"]["exact_values"][0].clone())
      .is_ok()
  );
  check(&stream, false);
  assert!(!gives_a::<cc_media_probe::details::CodecDetails>(
    &stream["codec_details"]
  ));
  stream["codec_details"]["exact_values"][0]["field"] = json!("future_quantity");
  check(&stream, true);
}

#[test]
fn ordinary_depths_do_not_have_an_exact_codec_entry() {
  for status in with_newer_statuses(parsed()) {
    let mut video = header("vp9", &status, &vp9_key_frame());
    video["video"]["bit_depth_provenance"] = json!("bitstream");
    video["video"]["bit_depth"] = json!({"common":8, "components":[]});
    reject_exact(video.clone(), "bit_depth.common", false);
    for component in ["luma", "chroma", "red", "green", "blue", "alpha"] {
      reject_exact(video.clone(), &format!("bit_depth.components.{component}.bits"), false);
    }
    let mut audio = codec_header("pcm", &status, &crate::pcm_headers::wave_integer());
    audio["audio"] = json!({"bit_depth":16, "bit_depth_provenance":"bitstream"});
    reject_exact(audio, "bit_depth", false);
  }
}

#[test]
fn known_exact_paths_require_a_source_even_without_a_normalized_value() {
  let stream = codec_header("opus", &parsed(), &opus());
  for field in [
    "bit_depth",
    "channel_count",
    "coded_size.width",
    "channel_layout.channels.3.ambisonic_component",
  ] {
    reject_exact(stream.clone(), field, false);
  }
  for field in ["duration", "output_sample_rate", "channel_layout.channels.0.elevation"] {
    reject_exact(stream.clone(), field, true);
  }
}

#[test]
fn exact_sample_rates_need_the_quicktime_double() {
  let old = json!({
    "data_format":"74776f73","sound_version":0,"revision_level":0,"vendor":0,"number_of_channels":2,
    "sample_size":16,"compression_identifier":0,"packet_size":0,"sample_rate":3_145_728_000_u32
  });
  let iso = json!({"data_format":"6970636d","configuration_version":0,"configuration_flags":0,
    "format_flags":0,"pcm_sample_size":16});
  for status in with_newer_statuses(parsed()) {
    for fields in [crate::pcm_headers::wave_integer(), old.clone(), iso.clone()] {
      reject_exact(codec_header("pcm", &status, &fields), "sample_rate", true);
    }
  }
}

#[test]
fn a_codec_cannot_borrow_another_codecs_exact_rate() {
  for status in with_newer_statuses(parsed()) {
    for field in ["sample_rate", "frame_rate"] {
      reject_exact(header("vp9", &status, &vp9_key_frame()), field, true);
      reject_exact(codec_header("opus", &status, &opus()), field, true);
    }
    reject_exact(
      codec_header("pcm", &status, &crate::pcm_headers::wave_integer()),
      "frame_rate",
      true,
    );
  }
}

#[test]
fn the_first_sampling_bit_constrains_vp9_before_the_vertical_bit() {
  // Both intra-only headers end at bit 40, just after subsampling_x (VP9 section 6.2.2).
  for (profile, depth) in [(1, 8), (3, 10)] {
    let mut frame = json!({
      "profile":profile, "show_existing_frame":false, "frame_type":1, "show_frame":false,
      "error_resilient_mode":profile == 3, "intra_only":true, "color_space":0,
      "color_range":false, "subsampling_x":true
    });
    if profile == 1 {
      frame["reset_frame_context"] = json!(0);
    } else {
      frame["reserved_zero"] = json!(false);
      frame["ten_or_twelve_bit"] = json!(false);
    }
    for status in with_newer_statuses(truncated()) {
      let mut stream = header("vp9", &status, &frame);
      components(&mut stream, &["luma", "chroma"], depth);
      check(&stream, true);
      let mut configured = stream.clone();
      let mut record = configuration();
      record["profile"] = json!(profile);
      record["bit_depth"] = json!(depth);
      record["chroma_subsampling"] = json!(2);
      configured["codec_details"]["configuration"] = record;
      configured["video"]["chroma_format_provenance"] = json!("bitstream");
      configured["video"]["chroma_format"] = json!({"kind":"chroma_422"});
      check(&configured, true);
      configured["codec_details"]["subsampling_x"] = json!(false);
      check(&configured, false);
      components(&mut stream, &["red"], depth);
      check(&stream, false);
      stream["codec_details"]["subsampling_x"] = json!(false);
      check(&stream, true);
      stream["codec_details"]["configuration"] = json!({"version":2});
      stream["video"]["color"] = json!({"matrix_coefficients":0, "matrix_coefficients_provenance":"bitstream"});
      check(&stream, true);
      stream["codec_details"]["subsampling_x"] = json!(true);
      let mut matrix_only = header("vp9", &status, &frame);
      matrix_only["codec_details"]["configuration"] = json!({"version":2});
      matrix_only["video"]["color"] = stream["video"]["color"].clone();
      check(&matrix_only, false);
      components(&mut stream, &["luma"], depth);
      check(&stream, false);
      stream["video"]["color"]["matrix_coefficients_provenance"] = json!("declared");
      check(&stream, true);
      stream["video"]["chroma_format_provenance"] = json!("bitstream");
      for (claim, horizontal) in [
        (json!({"kind":"chroma_422"}), true),
        (json!({"kind":"chroma_444"}), false),
        (json!({"kind":"other","other":{"horizontal":1,"vertical":2}}), false),
      ] {
        stream["video"]["chroma_format"] = claim;
        for bit in [true, false] {
          stream["codec_details"]["subsampling_x"] = json!(bit);
          check(&stream, bit == horizontal);
        }
      }
    }
  }
}

#[test]
fn the_known_frame_still_sets_precision_under_a_newer_status() {
  for (codec, frame) in [("vp8", key_frame()), ("vp9", vp9_key_frame())] {
    for status in with_newer_statuses(parsed()) {
      let mut stream = header(codec, &status, &frame);
      stream["video"]["bit_depth_provenance"] = json!("bitstream");
      stream["video"]["bit_depth"] = json!({"common":8, "components":[]});
      check(&stream, true);
      stream["video"]["bit_depth"]["common"] = json!(12);
      check(&stream, false);
      stream["video"]["bit_depth_provenance"] = json!("declared");
      check(&stream, true);
      stream["video"]["bit_depth_provenance"] = json!("bitstream");
      stream["codec_details"]["configuration"] = json!({"version":2});
      check(&stream, false);
    }
  }
}

#[test]
fn a_newer_status_keeps_known_audio_constraints_and_allows_later_layouts() {
  for status in with_newer_statuses(parsed()) {
    for (fields, recognized) in [(opus(), true), (json!({"version":16}), false), (json!({}), false)] {
      let mut stream = codec_header("opus", &status, &fields);
      stream["audio"] = json!({"sample_format":{"encoding":"integer"}, "sample_format_provenance":"declared"});
      check(&stream, true);
      stream["audio"]["sample_format_provenance"] = json!("bitstream");
      check(&stream, !recognized);
    }
  }
}

#[test]
fn a_newer_status_can_still_describe_a_complete_presentation() {
  let mut stream = crate::ac4::two_presentations();
  for status in with_newer_statuses(parsed()) {
    stream["header_status"] = status;
    stream["audio"] = json!({"immersive":{"kinds":[]}, "immersive_provenance":"bitstream"});
    check(&stream, true);
    stream["audio"]["immersive"]["kinds"] = json!(["objects"]);
    check(&stream, false);
  }
  stream["header_status"] = truncated();
  stream["audio"]["immersive"]["kinds"] = json!([]);
  check(&stream, false);
}

#[test]
fn recognized_audio_and_subtitle_headers_cannot_supply_video_fields() {
  let text = json!({"signature_text":"sample", "style_blocks":[], "regions":[]});
  for (codec, fields) in [("opus", opus()), ("webvtt", text)] {
    for status in with_newer_statuses(parsed()) {
      let mut stream = header(codec, &status, &fields);
      stream["video"]["supplemental_alpha"] = json!(true);
      check(&stream, true);
      for (field, value) in [
        ("bit_depth", json!({"common":12,"components":[]})),
        ("chroma_format", json!({"kind":"chroma_444"})),
        ("scan_type", json!("progressive")),
        ("field_order", json!("top_field_first")),
        ("coded_size", json!({"width":320,"height":240})),
      ] {
        let origin = format!("{field}_provenance");
        let mut claimed = stream.clone();
        claimed["video"][field] = value;
        for provenance in ["declared", "future_origin", "bitstream"] {
          claimed["video"][&origin] = json!(provenance);
          check(&claimed, provenance != "bitstream");
        }
      }
      for present in [true, false] {
        let mut claim = stream.clone();
        claim["video"]["embedded_alpha"] = json!(present);
        check(&claim, false);
        claim["codec"]["codec"] = json!("future_codec");
        check(&claim, false);
      }
      stream["video"]["color"] = json!({"matrix_coefficients":1, "matrix_coefficients_provenance":"bitstream"});
      check(&stream, false);
      stream["video"]["color"]["matrix_coefficients_provenance"] = json!("declared");
      check(&stream, true);
    }
  }
}

#[test]
fn only_a_recognized_layout_can_rule_out_another_kind_of_field() {
  for (codec, fields, known) in [
    ("opus", json!({"version":1}), true),
    ("opus", json!({"version":16}), false),
    ("flac", json!({"minimum_block_size":4096}), true),
    ("flac", json!({"configuration_version":1}), false),
    ("webvtt", json!({"style_blocks":[], "regions":[]}), false),
  ] {
    let mut stream = header(codec, &json!({"state":"future_state"}), &fields);
    check(&stream, true);
    stream["video"]["embedded_alpha"] = json!(false);
    check(&stream, !known);
  }
  let mut stream = codec_header("vp8", &parsed(), &key_frame());
  stream["audio"] = json!({"channel_count":2, "channel_count_provenance":"declared"});
  check(&stream, true);
  stream["audio"]["channel_count_provenance"] = json!("bitstream");
  check(&stream, false);
}

#[test]
fn the_codec_can_keep_its_level_even_when_the_stream_kind_disagrees() {
  for (codec, fields) in [("vp9", json!({"configuration":configuration()})), ("opus", opus())] {
    let source = header(codec, &parsed(), &fields);
    let mut stream = crate::fixtures::stream(0, "subtitle");
    stream["codec"] = source["codec"].clone();
    stream["codec_details"] = source["codec_details"].clone();
    if codec == "vp9" {
      stream["codec"]["level"] = json!({"code":"10","name":"1"});
      stream["codec"]["level_provenance"] = json!("bitstream");
    }
    stream["subtitle"]["canvas_size"] = json!({"width":320,"height":240});
    stream["subtitle"]["canvas_size_provenance"] = json!("declared");
    check(&stream, true);
    stream["subtitle"]["canvas_size_provenance"] = json!("bitstream");
    check(&stream, false);
  }
}
