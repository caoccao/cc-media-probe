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

//! AV1 details with the configuration record and the operating points, JSON guide and `consistency-check.md` section
//! 8.9.

use cc_media_probe::details::{Av1CodecConfigurationDetails, Av1OperatingPoint};
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::{stream, with};
use crate::given::Verdict::{Later, Malformed};
use crate::given::{gives_stream, verdict_of};
use crate::stream_records::reads_stream;

/// A video stream of AV1 whose header has `status` and whose details have `members`.
pub(super) fn header(status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": "av1", "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "video"), "header_status", status.clone());
  stream["codec"]["codec"] = json!("av1");
  with(stream, "codec_details", details)
}

fn malformed() -> Value {
  json!({"state": "malformed", "reason": {"kind": "damaged_structure"}})
}

fn without(mut value: Value, field: &str) -> Value {
  value.as_object_mut().unwrap().remove(field);
  value
}

/// The OBU header of a sequence header of `size` bytes, without an extension.
fn obu_header(size: u32) -> Value {
  json!({ "obu_extension_flag": false, "obu_has_size_field": true, "obu_reserved_bit": false, "obu_size": size })
}

/// The sequence header of the fixture `av1/temporal-unit`.
pub(super) fn sequence() -> Value {
  let mut members = obu_header(23);
  let header = json!({
    "sequence_profile": 0, "still_picture": false, "reduced_still_picture_header": false,
    "timing_information_present_flag": true, "number_of_units_in_display_tick": 1001, "time_scale": 30000,
    "equal_picture_interval": true, "number_of_ticks_per_picture_minus_one": 0,
    "decoder_model_information_present_flag": false, "initial_display_delay_present_flag": false,
    "operating_points_count_minus_one": 0, "frame_width_bits_minus_one": 10, "frame_height_bits_minus_one": 10,
    "maximum_frame_width_minus_one": 1919, "maximum_frame_height_minus_one": 1079,
    "operating_points": [{ "operating_point_indicator": 0, "sequence_level_index": 8, "sequence_tier": false }]
  });
  let tools = json!({
    "frame_identifier_numbers_present_flag": false, "use_128_by_128_superblock": false, "enable_filter_intra": true,
    "enable_intra_edge_filter": true, "enable_inter_intra_compound": true, "enable_masked_compound": true,
    "enable_warped_motion": true, "enable_dual_filter": true, "enable_order_hint": true, "enable_joint_compound": true,
    "enable_reference_frame_motion_vectors": true, "sequence_choose_screen_content_tools": true,
    "sequence_choose_integer_motion_vector": true, "order_hint_bits_minus_one": 6, "enable_super_resolution": false,
    "enable_constrained_directional_enhancement_filter": true, "enable_restoration": true, "high_bit_depth": false,
    "monochrome": false, "color_description_present_flag": true, "color_primaries": 1, "transfer_characteristics": 1,
    "matrix_coefficients": 1, "color_range": false, "chroma_sample_position": 0,
    "separate_chroma_delta_quantizers": false, "film_grain_parameters_present": false
  });
  for group in [header, tools] {
    for (name, value) in group.as_object().unwrap() {
      members[name] = value.clone();
    }
  }
  members
}

/// The configuration record of the fixture `av1/configuration-record`.
fn configuration() -> Value {
  json!({
    "marker": true, "version": 1, "sequence_profile": 0, "sequence_level_index": 4, "sequence_tier": false,
    "high_bit_depth": true, "twelve_bit": false, "monochrome": false, "chroma_subsampling_x": true,
    "chroma_subsampling_y": true, "chroma_sample_position": 2, "reserved": 0,
    "initial_presentation_delay_present": false, "presentation_delay_reserved": 0
  })
}

#[test]
fn the_sequence_header_follows_its_syntax() {
  round_trip(&header(&parsed(), &sequence()));
  for (field, wrong, refused) in [
    ("sequence_profile", json!(8), Malformed),
    ("maximum_frame_width_minus_one", json!(2048), Later),
    ("twelve_bit", json!(false), Later),
    ("subsampling_x", json!(true), Later),
    ("chroma_sample_position", json!(4), Malformed),
    ("temporal_identifier", json!("0"), Later),
  ] {
    let stream = header(&parsed(), &with(sequence(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
  // A field missing before others, the OBU header without its size, and an operating point beyond the count.
  for field in ["time_scale", "obu_size", "frame_width_bits_minus_one"] {
    assert!(
      !gives_stream(&header(&truncated(), &without(sequence(), field))),
      "{field}"
    );
  }
  let two = json!([
    { "operating_point_indicator": 0, "sequence_level_index": 8, "sequence_tier": false },
    { "operating_point_indicator": 1, "sequence_level_index": 4 }
  ]);
  assert!(!gives_stream(&header(
    &parsed(),
    &with(sequence(), "operating_points", two)
  )));
  // A header without the operating points that it states is no header that a reader gives.
  assert!(!gives_stream(&header(
    &parsed(),
    &with(sequence(), "operating_points", json!([]))
  )));
}

#[test]
fn a_cut_falls_at_a_byte_and_a_malformed_size_anywhere() {
  // The OBU header alone: the profile needs the next byte.
  let mut cut = obu_header(23);
  cut["operating_points"] = json!([]);
  round_trip(&header(&truncated(), &cut));
  assert!(!gives_stream(&header(&parsed(), &cut)));
  // The first byte of the payload, through `initial_display_delay_present_flag` and part of the count: a cut there
  // would leave `operating_points_cnt_minus_1` within a byte read, which only a size that overruns does.
  let mut stopped = obu_header(5);
  for (name, value) in [
    ("sequence_profile", json!(0)),
    ("still_picture", json!(false)),
    ("reduced_still_picture_header", json!(false)),
  ] {
    stopped[name] = value;
  }
  stopped["operating_points"] = json!([]);
  round_trip(&header(&malformed(), &stopped));
  assert!(!gives_stream(&header(&truncated(), &stopped)));
  // A size that holds the rest of the header does not stop it there.
  assert!(!gives_stream(&header(
    &malformed(),
    &with(stopped.clone(), "obu_size", json!(23))
  )));
  // Beside a configuration record of a newer version, the prefix keeps its own completeness (the review of revision
  // 202 of plan Phase 4, task 6, part 6b).
  let newer = with(stopped, "configuration", json!({ "marker": true, "version": 2 }));
  round_trip(&header(&malformed(), &newer));
  assert!(!gives_stream(&header(&truncated(), &newer)));
}

#[test]
fn obu_size_holds_the_fields_read_and_the_trailing_one_bit() {
  // The review of revision 202 of plan Phase 4, task 6, part 6b: the fixture's 178 bits of fields and its trailing one
  // bit need 23 bytes, and a reader that a smaller size stops keeps no field after the first that shows it.
  for size in [0, 1, 22] {
    let small = with(sequence(), "obu_size", json!(size));
    assert!(!gives_stream(&header(&parsed(), &small)), "{size}");
    assert!(!gives_stream(&header(&malformed(), &small)), "{size}");
  }
  round_trip(&header(&parsed(), &with(sequence(), "obu_size", json!(200))));
  // A prefix through the timing flag, a byte cut after it: ten bytes leave fewer bits than the timing information
  // takes, which only that flag shows, while sixteen hold the header at its fewest.
  let mut timed = obu_header(10);
  for (name, value) in [
    ("sequence_profile", json!(0)),
    ("still_picture", json!(false)),
    ("reduced_still_picture_header", json!(false)),
    ("timing_information_present_flag", json!(true)),
  ] {
    timed[name] = value;
  }
  timed["operating_points"] = json!([]);
  round_trip(&header(&malformed(), &timed));
  assert!(!gives_stream(&header(&truncated(), &timed)));
  round_trip(&header(&truncated(), &with(timed.clone(), "obu_size", json!(16))));
  // Five bytes already leave too few bits at `reduced_still_picture_header`, where the reader stops.
  assert!(!gives_stream(&header(&malformed(), &with(timed, "obu_size", json!(5)))));
  // The review of revision 203: a field that needs a bit past `obu_size` is no field that the reader keeps, nor is a
  // `uvlc()` whose leading zeros already left too few bits. Through 31 leading zeros and their value bits, the ticks
  // end at bit 134 of a header of 16 bytes; through 26, at bit 124, though its second zero left too few. The review of
  // revision 204: nor is one whose one bit gives a width that leaves too few, in twenty bytes, and one kept, in
  // twenty-three, left enough for the fields after it, so no size shows it malformed after it.
  for size in [16, 20, 23] {
    for ticks in [4_294_967_294_u64, 67_108_863] {
      let ticked = with(interval(size), "number_of_ticks_per_picture_minus_one", json!(ticks));
      assert!(!gives_stream(&header(&malformed(), &ticked)), "{size} {ticks}");
      assert!(!gives_stream(&header(&truncated(), &ticked)), "{size} {ticks}");
    }
  }
  // Without the `uvlc()`, its leading zeros or its one bit stop a reader that a size of twenty bytes bounds, as a cut
  // in its zeros does, within a byte read.
  round_trip(&header(&malformed(), &interval(20)));
  round_trip(&header(&truncated(), &interval(20)));
  // The OBU header alone: a size of no byte holds no profile, which only a malformed header keeps.
  let mut empty = obu_header(0);
  empty["operating_points"] = json!([]);
  round_trip(&header(&malformed(), &empty));
  assert!(!gives_stream(&header(&truncated(), &empty)));
}

/// A sequence header of `size` bytes through `equal_picture_interval`, which is set.
fn interval(size: u32) -> Value {
  let mut timed = obu_header(size);
  for (name, value) in [
    ("sequence_profile", json!(0)),
    ("still_picture", json!(false)),
    ("reduced_still_picture_header", json!(false)),
    ("timing_information_present_flag", json!(true)),
    ("number_of_units_in_display_tick", json!(1)),
    ("time_scale", json!(25)),
    ("equal_picture_interval", json!(true)),
  ] {
    timed[name] = value;
  }
  timed["operating_points"] = json!([]);
  timed
}

#[test]
fn a_header_is_malformed_with_its_fields_cut_only_where_a_bound_stops_its_reader() {
  // The review of revision 204: without its size, a header is bounded by the end of its packet, which may fall at any
  // byte, but `still_picture`, which takes the branch of no more bits, is never the field at which one stops it.
  let mut unsized_header =
    json!({ "obu_extension_flag": false, "obu_has_size_field": false, "obu_reserved_bit": false });
  for (name, value) in [("sequence_profile", json!(0)), ("still_picture", json!(false))] {
    unsized_header[name] = value;
  }
  unsized_header["operating_points"] = json!([]);
  assert!(!gives_stream(&header(&malformed(), &unsized_header)));
  assert!(!gives_stream(&header(&truncated(), &unsized_header)));
  // `reduced_still_picture_header` 0 then `timing_info_present_flag` 1 take branches of more bits, so a packet's end
  // stops the reader at each.
  let mut longer = with(unsized_header.clone(), "reduced_still_picture_header", json!(false));
  round_trip(&header(&malformed(), &longer));
  longer["timing_information_present_flag"] = json!(true);
  round_trip(&header(&malformed(), &longer));
  // `initial_display_delay_present_flag` 1 takes one bit more, the 60th that the reader needs, past the 59 needed
  // before it, so no packet's end, at a byte, falls between them: only a cut, where the count needs the next byte,
  // leaves it.
  let mut display = with(longer, "timing_information_present_flag", json!(false));
  display["initial_display_delay_present_flag"] = json!(true);
  round_trip(&header(&truncated(), &display));
  assert!(!gives_stream(&header(&malformed(), &display)));
  // Three bytes through the first `operating_point_idc`, which ends at a byte: a cut leaves it with or without a size,
  // but no bound stops the reader there, as the indicator takes the bits that the check before it counted.
  let mut point = with(unsized_header, "reduced_still_picture_header", json!(false));
  for (name, value) in [
    ("timing_information_present_flag", json!(false)),
    ("initial_display_delay_present_flag", json!(false)),
    ("operating_points_count_minus_one", json!(0)),
  ] {
    point[name] = value;
  }
  point["operating_points"] = json!([{ "operating_point_indicator": 0 }]);
  let sized = with(
    with(point.clone(), "obu_has_size_field", json!(true)),
    "obu_size",
    json!(23),
  );
  for fields in [point, sized] {
    round_trip(&header(&truncated(), &fields));
    assert!(!gives_stream(&header(&malformed(), &fields)));
  }
}

#[test]
fn a_reserved_profile_keeps_its_obu_header_and_profile_alone() {
  let mut later = obu_header(23);
  later["sequence_profile"] = json!(3);
  later["operating_points"] = json!([]);
  round_trip(&header(&unsupported(), &later));
  // A newer reader may read more of it, though this version stops at the profile.
  let newer = with(later.clone(), "still_picture", json!(false));
  round_trip(&header(&parsed(), &newer));
  assert!(!gives_stream(&header(&unsupported(), &newer)));
  // The reader reads the profile after the whole OBU header, within a size above 0 (the review of revision 202 of plan
  // Phase 4, task 6, part 6b).
  let bare = json!({ "sequence_profile": 3, "operating_points": [] });
  assert!(!gives_stream(&header(&unsupported(), &bare)));
  for size in [0, 1] {
    let sized = with(later.clone(), "obu_size", json!(size));
    assert_eq!(gives_stream(&header(&unsupported(), &sized)), size > 0, "{size}");
  }
  assert!(!gives_stream(&header(
    &unsupported(),
    &without(later, "obu_reserved_bit")
  )));
}

#[test]
fn the_record_holds_alone_and_before_its_sequence_header() {
  let record = json!({ "configuration": configuration(), "operating_points": [] });
  round_trip(&header(&parsed(), &record));
  round_trip(&header(&parsed(), &with(sequence(), "configuration", configuration())));
  let read: Av1CodecConfigurationDetails = serde_json::from_value(configuration()).unwrap();
  assert_eq!(
    (read.sequence_level_index(), read.chroma_sample_position()),
    (Some(4), Some(2))
  );
  // A record of another version keeps its marker and version alone.
  let later = json!({ "configuration": { "marker": true, "version": 2 }, "operating_points": [] });
  round_trip(&header(&unsupported(), &later));
  for (field, wrong, refused) in [
    ("marker", json!(false), Later),
    ("chroma_sample_position", json!(4), Malformed),
    ("version", json!(128), Malformed),
  ] {
    let record = json!({ "configuration": with(configuration(), field, wrong), "operating_points": [] });
    assert_eq!(verdict_of(&header(&parsed(), &record)), refused, "{field}");
  }
  // A record of version 1 holds a sequence header that states its size, as every OBU of its `configOBUs` does (the
  // review of revision 203 of plan Phase 4, task 6, part 6b), which a packet's rest bounds where it is alone.
  let without_size = without(with(sequence(), "obu_has_size_field", json!(false)), "obu_size");
  round_trip(&header(&parsed(), &without_size));
  for status in [parsed(), malformed(), truncated()] {
    assert!(!gives_stream(&header(
      &status,
      &with(without_size.clone(), "configuration", configuration())
    )));
  }
  round_trip(&header(
    &parsed(),
    &with(without_size, "configuration", json!({ "marker": true, "version": 2 })),
  ));
  // A cut record has no sequence header after it.
  let cut = without(
    without(configuration(), "presentation_delay_reserved"),
    "initial_presentation_delay_present",
  );
  assert!(!gives_stream(&header(
    &truncated(),
    &with(sequence(), "configuration", cut)
  )));
}

#[test]
fn an_operating_point_holds_alone() {
  let point: Av1OperatingPoint = serde_json::from_value(
    json!({ "operating_point_indicator": 259, "sequence_level_index": 9, "sequence_tier": true }),
  )
  .unwrap();
  assert_eq!(point.sequence_tier(), Some(true));
  // Alone as inside the details, each field fits its bits, while the check holds a point to its first field and to the
  // branch that its flags take (the reviews of revision 202 and of plan revision 361).
  for (wrong, refused) in [
    (json!({}), Later),
    (json!({ "operating_point_indicator": 4096 }), Malformed),
    (json!({ "sequence_level_index": 4, "sequence_tier": true }), Later),
    (
      json!({ "operating_point_indicator": 0, "sequence_level_index": 4, "decoder_buffer_delay": 5 }),
      Later,
    ),
    (
      json!({ "operating_point_indicator": 0, "decoder_model_present": true }),
      Later,
    ),
  ] {
    let read = serde_json::from_value::<Av1OperatingPoint>(wrong.clone());
    assert_eq!(read.is_ok(), refused == Later, "{wrong}");
    let inside = header(&parsed(), &with(sequence(), "operating_points", json!([wrong])));
    assert_eq!(verdict_of(&inside), refused, "{inside}");
  }
}

#[test]
fn a_frame_rate_beyond_the_exact_range_has_its_exact_value() {
  // The `uvlc()` of 63 bits that the ticks take needs 31 bytes in all.
  let beyond = with(
    with(sequence(), "number_of_units_in_display_tick", json!(4_294_967_295_u32)),
    "time_scale",
    json!(1),
  );
  let beyond = with(beyond, "obu_size", json!(31));
  let beyond = with(
    beyond,
    "number_of_ticks_per_picture_minus_one",
    json!(4_294_967_294_u32),
  );
  let exact = json!([{
    "field": "frame_rate", "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0, "numerator": "1",
    "denominator": "18446744065119617025",
    "inputs": [
      {"name": "number_of_units_in_display_tick", "value": "4294967295"},
      {"name": "time_scale", "value": "1"},
      {"name": "number_of_ticks_per_picture_minus_one", "value": "4294967294"}
    ]
  }]);
  let mut kept = header(&parsed(), &beyond);
  kept["codec_details"]["exact_values"] = exact.clone();
  crate::mixed_headers::check(&kept, true);
  let mut unrelated = crate::vp::header("vp9", &parsed(), &crate::vp::vp9_key_frame());
  unrelated["codec_details"]["exact_values"] = exact.clone();
  crate::mixed_headers::check(&unrelated, false);
  // The codec rate is ineligible for normalization, while container timing still takes precedence.
  let with_rate = |mut stream: Value| {
    stream["video"]["frame_rate"] = json!({ "numerator": 30000, "denominator": 1001 });
    stream["video"]["frame_rate_provenance"] = json!("bitstream");
    stream
  };
  assert!(gives_stream(&with_rate(header(&parsed(), &sequence()))));
  assert!(!reads_stream(&with_rate(kept.clone())));
  for origin in ["declared", "derived"] {
    let mut timed = kept.clone();
    timed["video"]["frame_rate"] = json!({"numerator":25,"denominator":1});
    timed["video"]["frame_rate_provenance"] = json!(origin);
    round_trip(&timed);
    timed["codec_details"]["exact_values"][0]["owner"]["index"] = json!(1);
    timed["codec_details"]["exact_values"][0]["stream"] = json!(1);
    assert!(!reads_stream(&timed));
  }
  let mut elsewhere = kept.clone();
  elsewhere["codec_details"]["exact_values"][0]["stream"] = json!(1);
  elsewhere["codec_details"]["exact_values"][0]["owner"]["index"] = json!(1);
  assert!(!reads_stream(&elsewhere));
  // Without its exact value, or with one where the rate is in range, the details break their rule.
  assert!(!gives_stream(&header(&parsed(), &beyond)));
  let mut wrong = header(&parsed(), &sequence());
  wrong["codec_details"]["exact_values"] = exact;
  assert!(!gives_stream(&wrong));
}
