/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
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
  // value of the field `vertical`, whose input is its log2 field (R24).
  let beyond = with(record(), "log2_vertical_chroma_subsample", json!(53));
  let exact = json!([{
    "field": "vertical", "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0,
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
  let mut within = header("ffv1", &parsed(), &record());
  within["codec_details"]["exact_values"] = exact;
  assert!(!reads_stream(&within));
}
