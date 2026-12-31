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

//! FFV1 details, JSON guide section 8.10.

use cc_media_probe::MediaReport;
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::{report, with};
use crate::stream_records::reads_stream;
use crate::vp::{header, malformed, without};

fn record() -> Value {
  json!({
    "version": 3, "micro_version": 4, "coder_type": 1, "colorspace_type": 0, "bits_per_raw_sample": 8,
    "chroma_planes": true, "log2_horizontal_chroma_subsample": 1, "log2_vertical_chroma_subsample": 1,
    "extra_plane": false, "horizontal_slices_minus_one": 1, "vertical_slices_minus_one": 1,
    "quantization_table_set_count": 1, "error_correction": 1, "intra": 0, "crc_parity": 1234
  })
}

fn frame() -> Value {
  json!({
    "keyframe": true, "version": 1, "coder_type": 1, "colorspace_type": 0, "bits_per_raw_sample": 10,
    "chroma_planes": true, "log2_horizontal_chroma_subsample": 1, "log2_vertical_chroma_subsample": 0,
    "extra_plane": true
  })
}

fn reads(status: &Value, members: &Value) -> bool {
  reads_stream(&header("ffv1", status, members))
}

#[test]
fn a_record_and_a_frame_read_whole() {
  round_trip(&header("ffv1", &parsed(), &record()));
  round_trip(&header("ffv1", &parsed(), &frame()));
  round_trip(&header(
    "ffv1",
    &parsed(),
    &without(with(frame(), "version", json!(0)), "bits_per_raw_sample"),
  ));
  // A record's parity follows its whole parameters, and a frame holds none.
  assert!(!reads(&parsed(), &without(record(), "crc_parity")));
  assert!(!reads(&truncated(), &without(record(), "error_correction")));
  assert!(!reads(&parsed(), &with(frame(), "crc_parity", json!(1))));
  assert!(!reads(&parsed(), &with(frame(), "keyframe", json!(false))));
  // Fields of another version or representation are refused.
  assert!(!reads(&parsed(), &with(frame(), "micro_version", json!(4))));
  assert!(!reads(&parsed(), &with(record(), "keyframe", json!(true))));
  assert!(!reads(
    &parsed(),
    &with(with(frame(), "version", json!(0)), "bits_per_raw_sample", json!(8))
  ));
}

#[test]
fn a_cut_keeps_a_prefix() {
  round_trip(&header(
    "ffv1",
    &truncated(),
    &json!({"version": 3, "micro_version": 4, "coder_type": 2}),
  ));
  round_trip(&header("ffv1", &truncated(), &json!({"keyframe": true})));
  assert!(!reads(&truncated(), &without(frame(), "coder_type")));
  round_trip(&header("ffv1", &malformed(), &without(record(), "crc_parity")));
}

#[test]
fn versions_that_a_representation_cannot_carry_or_this_version_does_not_read() {
  round_trip(&header("ffv1", &malformed(), &json!({"version": 1})));
  round_trip(&header("ffv1", &malformed(), &json!({"keyframe": true, "version": 3})));
  assert!(!reads(&truncated(), &json!({"version": 1})));
  assert!(!reads(&malformed(), &json!({"version": 1, "coder_type": 1})));
  for later in [
    json!({"version": 2}),
    json!({"keyframe": true, "version": 4}),
    json!({"version": 3, "micro_version": 3}),
  ] {
    round_trip(&header("ffv1", &unsupported(), &later));
  }
  assert!(!reads(
    &unsupported(),
    &json!({"version": 3, "micro_version": 3, "coder_type": 1})
  ));
  assert!(!reads(&unsupported(), &record()));
}

#[test]
fn a_later_version_s_fields_and_a_set_count_that_stops_the_reader() {
  // The review of revision 206: a newer reader may give the fields of a version that this version does not read, though
  // a parser that stopped at the version holds none of them (`json-output.md` section 9).
  for later in [
    with(frame(), "version", json!(4)),
    with(record(), "version", json!(4)),
    with(record(), "micro_version", json!(3)),
  ] {
    round_trip(&header("ffv1", &parsed(), &later));
    assert!(!reads(&unsupported(), &later));
  }
  // A record's set count of 0 or past 8 ends it malformed at the count, as the reader stops there.
  for count in [0, 9] {
    let counted = with(record(), "quantization_table_set_count", json!(count));
    let stopped = without(
      without(without(counted.clone(), "error_correction"), "intra"),
      "crc_parity",
    );
    round_trip(&header("ffv1", &malformed(), &stopped));
    assert!(!reads(&parsed(), &counted), "{count}");
    assert!(!reads(&malformed(), &counted), "{count}");
    assert!(!reads(&truncated(), &stopped), "{count}");
  }
}

#[test]
fn a_subsampling_factor_beyond_the_exact_range_is_kept_exactly() {
  // The maintainer's choice at the review of revision 209: 2^53, beyond 2^53 - 1, stands in the details as an exact
  // value of the field `chroma_format.vertical`, whose input is its log2 field (R24).
  let beyond = with(record(), "log2_vertical_chroma_subsample", json!(53));
  let exact = json!([{
    "field": "chroma_format.vertical", "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0,
    "numerator": "9007199254740992", "inputs": [{"name": "log2_vertical_chroma_subsample", "value": "53"}]
  }]);
  let mut kept = header("ffv1", &parsed(), &beyond);
  kept["codec_details"]["exact_values"] = exact.clone();
  round_trip(&kept);
  // Without it, with another value, or beside a factor within the range, the details break their rule.
  assert!(!reads_stream(&header("ffv1", &parsed(), &beyond)));
  let mut wrong = kept.clone();
  wrong["codec_details"]["exact_values"][0]["numerator"] = json!("9007199254740994");
  assert!(!reads_stream(&wrong));
  let mut separate = kept.clone();
  let mut component = exact[0].clone();
  component["field"] = json!("chroma_format.red_difference.vertical");
  separate["codec_details"]["exact_values"] = json!([exact[0], component]);
  assert!(!reads_stream(&separate));
  let mut within = header("ffv1", &parsed(), &record());
  within["codec_details"]["exact_values"] = exact;
  assert!(!reads_stream(&within));
}

#[test]
fn a_subsampling_factor_beyond_the_exact_range_belongs_to_its_stream() {
  // The review of revision 210: each factor's exact value belongs to the stream, whose normalized chroma format it
  // leaves absent.
  let with_chroma = |mut stream: Value| {
    stream["video"]["chroma_format"] = json!({ "kind": "chroma_420" });
    stream["video"]["chroma_format_provenance"] = json!("bitstream");
    stream
  };
  assert!(reads_stream(&with_chroma(header("ffv1", &parsed(), &record()))));
  for (field, input) in [
    ("chroma_format.horizontal", "log2_horizontal_chroma_subsample"),
    ("chroma_format.vertical", "log2_vertical_chroma_subsample"),
  ] {
    let mut kept = header("ffv1", &parsed(), &with(record(), input, json!(53)));
    kept["codec_details"]["exact_values"] = json!([{
      "field": field, "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0,
      "numerator": "9007199254740992", "inputs": [{"name": input, "value": "53"}]
    }]);
    assert!(reads_stream(&kept), "{field}");
    assert!(!reads_stream(&with_chroma(kept.clone())), "{field}");
    let mut elsewhere = kept;
    elsewhere["codec_details"]["exact_values"][0]["stream"] = json!(1);
    elsewhere["codec_details"]["exact_values"][0]["owner"]["index"] = json!(1);
    assert!(!reads_stream(&elsewhere), "{field}");
  }
}

#[test]
fn two_quantities_of_one_stream_have_a_name_each() {
  // The review of plan revision 322: the red and the green coordinate of one stream, 0.64 and 0.3 in double precision,
  // both had the field `x_coordinate` and so one identity.
  let owner = json!({"kind": "stream", "index": 0, "chapter_path": []});
  let coordinate = |field: &str, numerator: &str, denominator: &str| {
    json!({
      "field": field, "owner": owner, "stream": 0, "numerator": numerator, "denominator": denominator, "inputs": []
    })
  };
  let reads = |second: &str| {
    let mut stream = header("ffv1", &parsed(), &record());
    stream["codec_details"]["exact_values"] = json!([
      coordinate(
        "mastering_display.red.x_coordinate",
        "5764607523034235",
        "9007199254740992"
      ),
      coordinate(second, "5404319552844595", "18014398509481984"),
    ]);
    serde_json::from_value::<MediaReport>(with(report("1.0"), "streams", json!([stream])))
  };
  let kept = reads("mastering_display.green.x_coordinate").unwrap();
  assert_eq!(kept.streams()[0].codec_details().unwrap().exact_values().len(), 2);
  assert!(reads("mastering_display.red.x_coordinate").is_err());
}

#[test]
fn a_factor_past_ten_thousand_digits_withholds_the_chroma_format_too() {
  // The review of revision 211: a factor of more than 10,000 digits keeps its exponent alone, and still leaves the
  // stream's chroma format absent.
  for input in ["log2_horizontal_chroma_subsample", "log2_vertical_chroma_subsample"] {
    for exponent in [33_220_u32, u32::MAX] {
      let stored = header("ffv1", &parsed(), &with(record(), input, json!(exponent)));
      round_trip(&stored);
      let mut beside = stored;
      beside["video"]["chroma_format"] = json!({ "kind": "chroma_420" });
      beside["video"]["chroma_format_provenance"] = json!("bitstream");
      assert!(!reads_stream(&beside), "{input} {exponent}");
    }
  }
  // A monochrome stream's factors give no chroma subsampling, so they withhold nothing and its `monochrome` stands, as
  // the mapper gives it; a subsampled RGB stream's give no chroma format at all; neither keeps an exact value (the
  // review of revision 212).
  for exponent in [53, 33_220] {
    let factor = |field: &str, value: Value| {
      with(
        with(record(), "log2_vertical_chroma_subsample", json!(exponent)),
        field,
        value,
      )
    };
    let mut monochrome = header("ffv1", &parsed(), &factor("chroma_planes", json!(false)));
    monochrome["video"]["chroma_format"] = json!({ "kind": "monochrome" });
    monochrome["video"]["chroma_format_provenance"] = json!("bitstream");
    round_trip(&monochrome);
    round_trip(&header("ffv1", &parsed(), &factor("colorspace_type", json!(1))));
  }
}

#[test]
fn a_header_cut_between_its_factors_judges_the_first_alone() {
  // The review of revision 212: a frame cut after `log2_horizontal_chroma_subsample` keeps that factor exactly, or past
  // 10,000 digits its exponent alone, and the stream's chroma format is absent either way.
  let cut = |exponent: u32| {
    let beyond = with(frame(), "log2_horizontal_chroma_subsample", json!(exponent));
    header(
      "ffv1",
      &truncated(),
      &without(without(beyond, "log2_vertical_chroma_subsample"), "extra_plane"),
    )
  };
  let with_chroma = |mut stream: Value| {
    stream["video"]["chroma_format"] = json!({ "kind": "chroma_420" });
    stream["video"]["chroma_format_provenance"] = json!("bitstream");
    stream
  };
  let mut kept = cut(53);
  assert!(!reads_stream(&kept));
  kept["codec_details"]["exact_values"] = json!([{
    "field": "chroma_format.horizontal", "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0,
    "numerator": "9007199254740992", "inputs": [{"name": "log2_horizontal_chroma_subsample", "value": "53"}]
  }]);
  round_trip(&kept);
  assert!(!reads_stream(&with_chroma(kept.clone())));
  for mut prefix in [kept, cut(33_220)] {
    prefix["video"]["chroma_format"] = json!({"kind":"chroma_422"});
    prefix["video"]["chroma_format_provenance"] = json!("derived");
    assert!(!reads_stream(&prefix));
    prefix["header_status"] = malformed();
    round_trip(&prefix);
    prefix["video"]["chroma_format_provenance"] = json!("bitstream");
    assert!(!reads_stream(&prefix));
    if let Some(exact) = prefix["codec_details"]["exact_values"].get_mut(0) {
      exact["owner"]["index"] = json!(1);
      exact["stream"] = json!(1);
      prefix["video"]["chroma_format_provenance"] = json!("derived");
      assert!(!reads_stream(&prefix));
    }
  }
  round_trip(&cut(33_220));
  assert!(!reads_stream(&with_chroma(cut(33_220))));
}

#[test]
fn a_bitstream_claim_needs_the_subsampling_that_the_prefix_establishes() {
  let mut complete = header("ffv1", &parsed(), &record());
  complete["video"]["chroma_format_provenance"] = json!("bitstream");
  complete["video"]["chroma_format"] = json!({"kind":"chroma_420"});
  round_trip(&complete);
  let mut cut = header(
    "ffv1",
    &truncated(),
    &json!({"version":3,"micro_version":4,"coder_type":1}),
  );
  cut["video"] = complete["video"].clone();
  complete["video"]["chroma_format"] = json!({"kind":"asymmetric", "asymmetric":{
    "blue_difference":{"horizontal":4,"vertical":1},"red_difference":{"horizontal":2,"vertical":1}
  }});
  assert!(!reads_stream(&complete));
  assert!(serde_json::from_value::<MediaReport>(with(report("1.0"), "streams", json!([complete]))).is_err());
  assert!(!reads_stream(&cut));
  cut["video"]["chroma_format_provenance"] = json!("derived");
  round_trip(&cut);
}

#[test]
fn a_bitstream_depth_names_only_components_of_the_retained_color_space_and_planes() {
  let mut stream = header("ffv1", &parsed(), &record());
  stream["video"]["embedded_alpha"] = json!(false);
  stream["video"]["bit_depth_provenance"] = json!("bitstream");
  stream["video"]["bit_depth"] = json!({"components": [{"component": "alpha", "bits": 8}]});
  assert!(!reads_stream(&stream));
  stream["video"]["bit_depth_provenance"] = json!("declared");
  round_trip(&stream);
  stream["video"]["bit_depth_provenance"] = json!("bitstream");
  stream["video"] = without(stream["video"].take(), "embedded_alpha");
  for (space, chroma, alpha, expected) in [
    (0, true, false, &["luma", "chroma"][..]),
    (0, false, true, &["luma", "alpha"][..]),
    (1, true, true, &["red", "green", "blue", "alpha"][..]),
  ] {
    stream["codec_details"]["colorspace_type"] = json!(space);
    stream["codec_details"]["chroma_planes"] = json!(chroma);
    stream["codec_details"]["extra_plane"] = json!(alpha);
    stream["codec_details"]["log2_horizontal_chroma_subsample"] = json!(0);
    stream["codec_details"]["log2_vertical_chroma_subsample"] = json!(0);
    for name in ["luma", "chroma", "red", "green", "blue", "alpha", "future_component"] {
      stream["video"]["bit_depth"]["components"][0]["component"] = json!(name);
      let stands = expected.contains(&name) || name == "future_component";
      assert_eq!(reads_stream(&stream), stands, "{name} {space} {chroma} {alpha}");
    }
  }
}
