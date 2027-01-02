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

//! H.264 details, JSON guide and `consistency-check.md` section 8.11.

use cc_media_probe::details::{H264ConfigurationRecordDetails, H264Details, H264HypotheticalReferenceDecoderDetails};
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::fixtures::{stream, with};
use crate::given::gives_stream;
use crate::stream_records::reads_stream;
use crate::vp::{malformed, without};

/// A video stream of `codec` whose header has `status` and whose H.264 details have `members`, with both lists
/// unless `members` gives them.
pub(crate) fn header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({
    "kind": "h264", "conflicts": [], "observed_lower_bounds": [], "exact_values": [],
    "sequence_parameter_sets": [], "picture_parameter_sets": []
  });
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "video"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", details)
}

/// A record of one sequence and one picture parameter set, without its extension.
fn record() -> Value {
  json!({
    "configuration_version": 1, "profile_indication": 100, "profile_compatibility": 0, "level_indication": 40,
    "reserved_before_length_size": 63, "length_size_minus_one": 3, "reserved_before_sequence_parameter_set_count": 7,
    "number_of_sequence_parameter_sets": 1, "number_of_picture_parameter_sets": 1
  })
}

/// A High profile sequence parameter set of `origin`, its VUI with a NAL HRD of two buffers.
pub(crate) fn sequence(origin: &str) -> Value {
  json!({
    "origin": origin, "network_abstraction_layer_reference_indication": 3, "profile_indication": 100,
    "constraint_set_flags": 0, "reserved_zero_bits": 0, "level_indication": 40,
    "sequence_parameter_set_identifier": "0", "chroma_format_indication": 1, "bit_depth_luma_minus_eight": 0,
    "bit_depth_chroma_minus_eight": 0, "quantization_parameter_prime_y_zero_transform_bypass_flag": false,
    "sequence_scaling_matrix_present_flag": false, "log2_maximum_frame_number_minus_four": 0,
    "picture_order_count_type": 0, "log2_maximum_picture_order_count_least_significant_bits_minus_four": 2,
    "maximum_number_of_reference_frames": 4, "gaps_in_frame_number_value_allowed_flag": false,
    "picture_width_in_macroblocks_minus_one": 119, "picture_height_in_map_units_minus_one": 67,
    "frame_macroblocks_only_flag": true, "direct_8_by_8_inference_flag": true, "frame_cropping_flag": false,
    "video_usability_information_present_flag": true, "aspect_ratio_information_present_flag": false,
    "overscan_information_present_flag": false, "video_signal_type_present_flag": false,
    "chroma_location_information_present_flag": false, "timing_information_present_flag": false,
    "network_abstraction_layer_hypothetical_reference_decoder_present_flag": true,
    "network_abstraction_layer_hypothetical_reference_decoder": {
      "coded_picture_buffer_count_minus_one": 1, "bit_rate_scale": 2, "coded_picture_buffer_size_scale": 3,
      "bit_rate_values_minus_one": [999, 4999], "coded_picture_buffer_size_values_minus_one": [1999, 5999],
      "constant_bit_rate_flags": [true, false], "initial_coded_picture_buffer_removal_delay_length_minus_one": 23,
      "coded_picture_buffer_removal_delay_length_minus_one": 23,
      "decoded_picture_buffer_output_delay_length_minus_one": 23, "time_offset_length": 24
    },
    "video_coding_layer_hypothetical_reference_decoder_present_flag": false,
    "low_delay_hypothetical_reference_decoder_flag": false, "picture_structure_present_flag": false,
    "bitstream_restriction_flag": false
  })
}

/// A picture parameter set of `origin` without the fields that `more_rbsp_data()` announces.
pub(crate) fn picture(origin: &str) -> Value {
  json!({
    "origin": origin, "network_abstraction_layer_reference_indication": 3, "picture_parameter_set_identifier": "0",
    "sequence_parameter_set_identifier": "0", "entropy_coding_mode_flag": false,
    "bottom_field_picture_order_in_frame_present_flag": false, "number_of_slice_groups_minus_one": 0,
    "number_of_reference_indices_in_list_0_default_active_minus_one": 0,
    "number_of_reference_indices_in_list_1_default_active_minus_one": 0, "weighted_prediction_flag": false,
    "weighted_biprediction_indication": 0, "picture_initial_quantization_parameter_minus_26": 0,
    "picture_initial_switching_quantization_parameter_minus_26": 0, "chroma_quantization_parameter_index_offset": 0,
    "deblocking_filter_control_present_flag": true, "constrained_intra_prediction_flag": false,
    "redundant_picture_count_present_flag": false
  })
}

/// The details of the record with its two sets.
pub(crate) fn whole() -> Value {
  json!({
    "configuration_record": record(),
    "sequence_parameter_sets": [sequence("configuration_record")],
    "picture_parameter_sets": [picture("configuration_record")]
  })
}

#[test]
fn a_record_and_its_sets_stand_beside_h264_alone() {
  round_trip(&header("h264", &parsed(), &whole()));
  // A walk of the stream's own data that reached its first slice gives both counts.
  round_trip(&header(
    "h264",
    &parsed(),
    &json!({
      "sequence_parameter_sets": [sequence("sample")],
      "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0
    }),
  ));
  assert!(!reads_stream(&header("h265", &parsed(), &whole())));
}

#[test]
fn the_lists_of_version_1_0_are_required() {
  let counts = json!({ "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0 });
  let mut details = header("h264", &parsed(), &counts);
  round_trip(&details);
  // This version writes something of a parsed header; without a field, a later version read a header of another form.
  round_trip(&header("h264", &parsed(), &json!({})));
  details["codec_details"] = without(details["codec_details"].clone(), "picture_parameter_sets");
  assert!(!reads_stream(&details));
}

#[test]
fn no_probe_gives_a_record_without_its_version() {
  let counts = json!({ "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0 });
  assert!(gives_stream(&header("h264", &parsed(), &counts)));
  let mut empty = counts;
  empty["configuration_record"] = json!({});
  assert!(!gives_stream(&header("h264", &parsed(), &empty)));
  assert!(serde_json::from_value::<H264ConfigurationRecordDetails>(json!({})).is_ok());
}

#[test]
fn an_identifier_is_a_decimal_string() {
  let mut members = whole();
  members["sequence_parameter_sets"][0]["sequence_parameter_set_identifier"] = json!(0);
  assert!(!reads_stream(&header("h264", &parsed(), &members)));
  members["sequence_parameter_sets"][0]["sequence_parameter_set_identifier"] = json!("01");
  assert!(!reads_stream(&header("h264", &parsed(), &members)));
}

#[test]
fn a_field_off_the_branch_or_after_a_cut_is_refused() {
  let mut members = whole();
  members["sequence_parameter_sets"][0]["separate_color_plane_flag"] = json!(false);
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
  let mut members = whole();
  members["sequence_parameter_sets"][0] = without(members["sequence_parameter_sets"][0].clone(), "level_indication");
  assert!(!gives_stream(&header("h264", &truncated(), &members)));
  let mut members = whole();
  members["sequence_parameter_sets"][0]["network_abstraction_layer_hypothetical_reference_decoder"]["bit_rate_values_minus_one"] =
    json!([999, 4999, 1]);
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
}

#[test]
fn a_set_cut_short_stands_beside_a_header_that_lacks_bytes_or_is_malformed() {
  let mut members = whole();
  let cut = json!({
    "origin": "configuration_record", "network_abstraction_layer_reference_indication": 3, "profile_indication": 66
  });
  members["sequence_parameter_sets"][0] = cut;
  members["picture_parameter_sets"] = json!([]);
  // The record's reader stops at the set, before the count of picture parameter sets.
  members["configuration_record"] = without(
    members["configuration_record"].clone(),
    "number_of_picture_parameter_sets",
  );
  round_trip(&header("h264", &malformed(), &members));
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
}

#[test]
fn the_record_holds_no_more_sets_than_its_counts_and_they_come_first() {
  let mut members = whole();
  members["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("configuration_record")]);
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
  let mut members = whole();
  members["sequence_parameter_sets"] = json!([sequence("sample"), sequence("configuration_record")]);
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
}

#[test]
fn an_origin_of_a_newer_version_is_kept() {
  round_trip(&header(
    "h264",
    &parsed(),
    &json!({ "picture_parameter_sets": [picture("layered_track")] }),
  ));
}

#[test]
fn the_details_and_a_decoder_read_and_write_alone() {
  let details = header("h264", &parsed(), &whole())["codec_details"].clone();
  let read: H264Details = serde_json::from_value(details.clone()).unwrap();
  assert_eq!(serde_json::to_value(&read).unwrap(), details);
  let decoder =
    details["sequence_parameter_sets"][0]["network_abstraction_layer_hypothetical_reference_decoder"].clone();
  let read: H264HypotheticalReferenceDecoderDetails = serde_json::from_value(decoder.clone()).unwrap();
  assert_eq!(serde_json::to_value(&read).unwrap(), decoder);
  // Another kind's details are refused.
  assert!(serde_json::from_value::<H264Details>(json!({ "kind": "av1" })).is_err());
}

/// A sample's sequence parameter set cut within its NAL HRD after `kept`, the HRD's members.
pub(crate) fn cut_decoder(kept: &Value) -> Value {
  let mut set = sequence("sample");
  for name in [
    "video_coding_layer_hypothetical_reference_decoder_present_flag",
    "low_delay_hypothetical_reference_decoder_flag",
    "picture_structure_present_flag",
    "bitstream_restriction_flag",
  ] {
    set = without(set, name);
  }
  set["network_abstraction_layer_hypothetical_reference_decoder"] = kept.clone();
  json!({ "sequence_parameter_sets": [set] })
}

#[test]
fn a_decoder_writes_its_lists_even_empty_and_requires_them() {
  let kept = json!({
    "coded_picture_buffer_count_minus_one": 1, "bit_rate_scale": 2, "coded_picture_buffer_size_scale": 3,
    "bit_rate_values_minus_one": [], "coded_picture_buffer_size_values_minus_one": [], "constant_bit_rate_flags": []
  });
  round_trip(&header("h264", &truncated(), &cut_decoder(&kept)));
  let lacking = without(kept, "constant_bit_rate_flags");
  assert!(!reads_stream(&header("h264", &truncated(), &cut_decoder(&lacking))));
}

#[test]
fn a_field_that_its_flag_or_a_count_beyond_31_leaves_out_is_refused() {
  let mut members = whole();
  members["sequence_parameter_sets"][0]["aspect_ratio_indication"] = json!(1);
  assert!(!gives_stream(&header("h264", &parsed(), &members)));
  let lists = json!({
    "bit_rate_values_minus_one": [], "coded_picture_buffer_size_values_minus_one": [], "constant_bit_rate_flags": []
  });
  let mut kept = lists.clone();
  kept["coded_picture_buffer_count_minus_one"] = json!(32);
  round_trip(&header("h264", &malformed(), &cut_decoder(&kept)));
  kept["bit_rate_scale"] = json!(2);
  assert!(!gives_stream(&header("h264", &malformed(), &cut_decoder(&kept))));
}

#[test]
fn a_cut_record_set_ends_the_lists_and_sample_sets_keep_32_before_any_omitted() {
  let mut members = whole();
  members["sequence_parameter_sets"][0] = json!({
    "origin": "configuration_record", "network_abstraction_layer_reference_indication": 3, "profile_indication": 66
  });
  assert!(!gives_stream(&header("h264", &malformed(), &members)));
  let kept = vec![sequence("sample"); 32];
  let mut counted = json!({
    "sequence_parameter_sets": kept, "omitted_sequence_parameter_sets": 1, "omitted_picture_parameter_sets": 0
  });
  round_trip(&header("h264", &parsed(), &counted));
  counted["sequence_parameter_sets"] = json!(vec![sequence("sample"); 33]);
  counted["omitted_sequence_parameter_sets"] = json!(0);
  assert!(!gives_stream(&header("h264", &parsed(), &counted)));
  // The pool of the sequence parameter sets' RBSPs can fill before 32 are kept (part 8b), so a sequence parameter set
  // omitted stands after fewer, while a picture parameter set omitted still comes after 32 kept.
  counted["sequence_parameter_sets"] = json!([]);
  counted["omitted_sequence_parameter_sets"] = json!(1);
  round_trip(&header("h264", &parsed(), &counted));
  counted["omitted_sequence_parameter_sets"] = json!(0);
  counted["omitted_picture_parameter_sets"] = json!(1);
  assert!(!gives_stream(&header("h264", &parsed(), &counted)));
}

#[test]
fn the_limit_of_32_sets_holds_the_stream_own_sets_alone() {
  let mut kept = vec![sequence("sample"); 32];
  kept.push(sequence("parameter_set_track"));
  round_trip(&header(
    "h264",
    &parsed(),
    &json!({
      "sequence_parameter_sets": kept, "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0
    }),
  ));
  let linked = json!({
    "picture_parameter_sets": vec![picture("parameter_set_track"); 32], "omitted_sequence_parameter_sets": 0,
    "omitted_picture_parameter_sets": 1
  });
  assert!(!gives_stream(&header("h264", &parsed(), &linked)));
}

/// A sequence parameter set of the stream's own data that its `profile_indication` ends.
pub(crate) fn cut_sample() -> Value {
  json!({ "origin": "sample", "network_abstraction_layer_reference_indication": 3, "profile_indication": 66 })
}

#[test]
fn a_set_omitted_comes_after_32_whole_sets_and_a_count_of_0_after_a_walk_that_reached_its_slice() {
  // A cut 32nd set is the last read, so that no set of its kind was omitted after it.
  let mut kept = vec![sequence("sample"); 31];
  kept.push(cut_sample());
  let mut cut = json!({ "sequence_parameter_sets": kept });
  round_trip(&header("h264", &truncated(), &cut));
  cut["omitted_sequence_parameter_sets"] = json!(1);
  assert!(!gives_stream(&header("h264", &truncated(), &cut)));
  cut["omitted_sequence_parameter_sets"] = json!(0);
  cut["omitted_picture_parameter_sets"] = json!(0);
  assert!(!gives_stream(&header("h264", &truncated(), &cut)));
  // A count of 0 stands only beside the other count, after sets read whole.
  let mut reached = json!({ "sequence_parameter_sets": [sequence("sample")], "omitted_sequence_parameter_sets": 0 });
  assert!(!gives_stream(&header("h264", &parsed(), &reached)));
  reached["omitted_picture_parameter_sets"] = json!(0);
  round_trip(&header("h264", &parsed(), &reached));
  // The slices passed over stand only where any was.
  reached["slices_passed_over"] = json!(0);
  assert!(!gives_stream(&header("h264", &parsed(), &reached)));
  reached["slices_passed_over"] = json!(1);
  round_trip(&header("h264", &parsed(), &reached));
}

#[test]
fn a_byte_stream_reaches_its_first_slice_after_a_sequence_parameter_set() {
  let mut reached = json!({
    "slices_passed_over": 1, "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0
  });
  assert!(!gives_stream(&header("h264", &parsed(), &reached)));
  reached["sequence_parameter_sets"] = json!([sequence("sample")]);
  round_trip(&header("h264", &parsed(), &reached));
  // A walk that the end stopped before its first slice may hold no set; one that a malformed unit stopped neither.
  let stopped = json!({ "slices_passed_over": 77 });
  round_trip(&header("h264", &truncated(), &stopped));
  round_trip(&header("h264", &malformed(), &stopped));
  // A walk that gives neither count did not reach its first slice, so its header is not parsed (the review of
  // revision 218).
  assert!(!gives_stream(&header("h264", &parsed(), &stopped)));
}

#[test]
fn the_walk_counts_follow_a_record_read_whole() {
  // A record whose reader stopped after its sequence parameter sets, before its count of picture parameter sets.
  let mut members = whole();
  members["picture_parameter_sets"] = json!([]);
  members["configuration_record"] = without(
    members["configuration_record"].clone(),
    "number_of_picture_parameter_sets",
  );
  round_trip(&header("h264", &truncated(), &members));
  for (name, count) in [
    ("omitted_sequence_parameter_sets", 1),
    ("omitted_picture_parameter_sets", 1),
    ("slices_passed_over", 1),
  ] {
    let mut counted = members.clone();
    counted[name] = json!(count);
    assert!(!gives_stream(&header("h264", &truncated(), &counted)), "{name}");
  }
  // The first picture's activation is header work beside a record read whole too, so that a walk after it that gives
  // neither count, which stopped before its first slice, its sets whole or the last of them cut, stands beside a header
  // that lacks bytes, never a parsed one, while the record alone stands beside either, since a limit can end the walk
  // before it reads a unit (the maintainer's choice at the review of revision 241 of plan Phase 4, task 8).
  let mut counted = whole();
  counted["slices_passed_over"] = json!(1);
  let mut sample = whole();
  sample["sequence_parameter_sets"] = json!([sequence("configuration_record"), sequence("sample")]);
  let mut cut = sample.clone();
  cut["sequence_parameter_sets"][1] = cut_sample();
  for stopped in [&counted, &sample, &cut] {
    round_trip(&header("h264", &truncated(), stopped));
    round_trip(&header("h264", &malformed(), stopped));
    assert!(!gives_stream(&header("h264", &parsed(), stopped)));
  }
  round_trip(&header("h264", &truncated(), &whole()));
  // A set of the stream's own data that its fields show malformed makes the header malformed.
  let beyond = json!({
    "coded_picture_buffer_count_minus_one": 32, "bit_rate_values_minus_one": [],
    "coded_picture_buffer_size_values_minus_one": [], "constant_bit_rate_flags": []
  });
  sample["sequence_parameter_sets"][1] = cut_decoder(&beyond)["sequence_parameter_sets"][0].clone();
  round_trip(&header("h264", &malformed(), &sample));
  assert!(!gives_stream(&header("h264", &parsed(), &sample)));
  // Without a record, such a walk stopped before its first slice, so its header is not parsed.
  let alone = json!({ "sequence_parameter_sets": [sequence("sample")] });
  round_trip(&header("h264", &truncated(), &alone));
  assert!(!gives_stream(&header("h264", &parsed(), &alone)));
  let mut reached = whole();
  reached["omitted_sequence_parameter_sets"] = json!(0);
  reached["omitted_picture_parameter_sets"] = json!(0);
  round_trip(&header("h264", &parsed(), &reached));
}

#[test]
fn a_buffer_count_beyond_31_stands_beside_a_malformed_header_alone() {
  let kept = json!({
    "coded_picture_buffer_count_minus_one": 32, "bit_rate_values_minus_one": [],
    "coded_picture_buffer_size_values_minus_one": [], "constant_bit_rate_flags": []
  });
  round_trip(&header("h264", &malformed(), &cut_decoder(&kept)));
  assert!(!gives_stream(&header("h264", &truncated(), &cut_decoder(&kept))));
}

/// The fields of the record's High-profile extension, without sequence parameter set extensions.
pub(super) fn extension() -> [(&'static str, Value); 7] {
  [
    ("reserved_before_chroma_format", json!(63)),
    ("chroma_format", json!(1)),
    ("reserved_before_bit_depth_luma", json!(31)),
    ("bit_depth_luma_minus_eight", json!(0)),
    ("reserved_before_bit_depth_chroma", json!(31)),
    ("bit_depth_chroma_minus_eight", json!(0)),
    ("number_of_sequence_parameter_set_extensions", json!(0)),
  ]
}

#[test]
fn the_record_fields_follow_its_lists_and_share_their_bytes() {
  let mut members = whole();
  for (name, value) in extension() {
    members["configuration_record"][name] = value;
  }
  round_trip(&header("h264", &parsed(), &members));
  // The extension follows the lists read whole.
  let mut lacking = members.clone();
  lacking["sequence_parameter_sets"] = json!([]);
  lacking["picture_parameter_sets"] = json!([]);
  assert!(!gives_stream(&header("h264", &malformed(), &lacking)));
  // The count of picture parameter sets follows every sequence parameter set that the record declares.
  let mut early = whole();
  early["configuration_record"]["number_of_sequence_parameter_sets"] = json!(2);
  early["picture_parameter_sets"] = json!([]);
  for status in [malformed(), truncated()] {
    assert!(!gives_stream(&header("h264", &status, &early)));
  }
  // Reserved bits come with the field of their byte.
  let mut alone = whole();
  alone["configuration_record"] = json!({
    "configuration_version": 1, "profile_indication": 100, "profile_compatibility": 0, "level_indication": 40,
    "reserved_before_length_size": 63
  });
  alone["sequence_parameter_sets"] = json!([]);
  alone["picture_parameter_sets"] = json!([]);
  assert!(!gives_stream(&header("h264", &truncated(), &alone)));
}

/// A picture parameter set of `origin` with its 8 by 8 transform and the scaling lists that `flags` mark present.
pub(crate) fn scaled(origin: &str, flags: u16) -> Value {
  let mut set = picture(origin);
  set["transform_8_by_8_mode_flag"] = json!(true);
  set["picture_scaling_matrix_present_flag"] = json!(true);
  set["picture_scaling_list_present_flags"] = json!(flags);
  set["second_chroma_quantization_parameter_index_offset"] = json!(0);
  set
}

#[test]
fn a_picture_set_has_at_most_the_scaling_lists_of_a_four_four_four_set() {
  // The record's set 0 is 4:2:0, which gives eight lists, but a set 0 of a linked parameter-set track, of which the
  // details say nothing, may be the one that the picture parameter set names, and 4:4:4, which gives twelve (the review
  // of revision 242 of plan Phase 4, task 8).
  let mut members = whole();
  for flags in [0x80, 0x400, 0x800] {
    members["picture_parameter_sets"] = json!([scaled("configuration_record", flags)]);
    round_trip(&header("h264", &parsed(), &members));
  }
  members["picture_parameter_sets"] = json!([scaled("configuration_record", 0x1000)]);
  assert!(!reads_stream(&header("h264", &parsed(), &members)));
  let sample = json!({
    "picture_parameter_sets": [scaled("sample", 0x400)],
    "omitted_sequence_parameter_sets": 0, "omitted_picture_parameter_sets": 0
  });
  round_trip(&header("h264", &parsed(), &sample));
}
