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

//! H.265 details, JSON guide and `consistency-check.md` section 8.12: the fields of a parameter set. `h265_record.rs`
//! holds the record around them.

use cc_media_probe::details::{CodecDetails, H265HypotheticalReferenceDecoderDetails, H265SubLayerDetails};
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::fixtures::{stream, with};
use crate::given::Verdict::{Later, Malformed};
use crate::given::{gives_stream, verdict_of};
use crate::stream_records::reads_stream;
use crate::vp::{malformed, without};

/// The lists of the details, each written when empty.
const LISTS: [&str; 4] = [
  "configuration_arrays",
  "video_parameter_sets",
  "sequence_parameter_sets",
  "picture_parameter_sets",
];

/// A video stream of `codec` whose header has `status` and whose H.265 details have `members`, with every list.
pub(crate) fn header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": "h265", "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for list in LISTS {
    details[list] = json!([]);
  }
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "video"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", details)
}

/// Whether the reader takes these details beside that header state.
pub(crate) fn reads(status: &Value, members: &Value) -> bool {
  reads_stream(&header("h265", status, members))
}

/// Whether a probe of this version gives them, which the reader has to take.
pub(crate) fn gives(status: &Value, members: &Value) -> bool {
  gives_stream(&header("h265", status, members))
}

/// `object` with the members of `more`.
pub(crate) fn joined(mut object: Value, more: &Value) -> Value {
  for (name, value) in more.as_object().unwrap() {
    object[name] = value.clone();
  }
  object
}

/// The profile, tier and level of a Main 10 set or record at level 5.1.
fn profile() -> Value {
  json!({
    "profile_space": 0, "tier_flag": false, "profile_indication": 2, "profile_compatibility_flags": 0x2000_0000_u32,
    "constraint_indicator_flags": "193514046488576", "level_indication": 153
  })
}

/// A record of one array of each kind of parameter set.
pub(crate) fn record() -> Value {
  joined(
    profile(),
    &json!({
      "configuration_version": 1, "reserved_before_minimum_spatial_segmentation": 15,
      "minimum_spatial_segmentation_indication": 0, "reserved_before_parallelism_type": 63, "parallelism_type": 0,
      "reserved_before_chroma_format": 63, "chroma_format": 1, "reserved_before_bit_depth_luma": 31,
      "bit_depth_luma_minus_eight": 2, "reserved_before_bit_depth_chroma": 31, "bit_depth_chroma_minus_eight": 2,
      "average_frame_rate": 0, "constant_frame_rate": 0, "number_of_temporal_layers": 1,
      "temporal_identifier_nested": true, "length_size_minus_one": 3, "number_of_arrays": 3
    }),
  )
}

/// The header of an array of `count` units of `kind`.
pub(crate) fn array(kind: u8, count: u16) -> Value {
  json!({
    "array_completeness": true, "reserved_zero_bit": false, "network_abstraction_layer_unit_type": kind,
    "number_of_units": count
  })
}

/// A video parameter set of one layer and one sub-layer without timing.
pub(crate) fn video() -> Value {
  joined(
    profile(),
    &json!({
      "origin": "configuration_record", "video_parameter_set_identifier": "0", "base_layer_internal_flag": true,
      "base_layer_available_flag": true, "maximum_layers_minus_one": 0, "maximum_sub_layers_minus_one": 0,
      "temporal_identifier_nesting_flag": true, "reserved_ones": 65535,
      "sub_layer_ordering_information_present_flag": true, "maximum_layer_identifier": 0,
      "number_of_layer_sets_minus_one": 0, "timing_information_present_flag": false, "extension_flag": false
    }),
  )
}

/// A sequence parameter set of 3840 by 2160 pictures without a VUI.
pub(crate) fn sequence() -> Value {
  joined(
    profile(),
    &json!({
      "origin": "configuration_record", "video_parameter_set_identifier": "0", "maximum_sub_layers_minus_one": 0,
      "temporal_identifier_nesting_flag": true, "sequence_parameter_set_identifier": "0",
      "chroma_format_indication": 1, "picture_width_in_luma_samples": 3840, "picture_height_in_luma_samples": 2160,
      "conformance_window_flag": false, "bit_depth_luma_minus_eight": 2, "bit_depth_chroma_minus_eight": 2,
      "log2_maximum_picture_order_count_least_significant_bits_minus_four": 4,
      "sub_layer_ordering_information_present_flag": true, "log2_minimum_luma_coding_block_size_minus_three": 0,
      "log2_difference_maximum_minimum_luma_coding_block_size": 3,
      "log2_minimum_luma_transform_block_size_minus_two": 0,
      "log2_difference_maximum_minimum_luma_transform_block_size": 3, "maximum_transform_hierarchy_depth_inter": 1,
      "maximum_transform_hierarchy_depth_intra": 1, "scaling_list_enabled_flag": false,
      "asymmetric_motion_partitions_enabled_flag": true, "sample_adaptive_offset_enabled_flag": true,
      "pulse_code_modulation_enabled_flag": false, "number_of_short_term_reference_picture_sets": 0,
      "long_term_reference_pictures_present_flag": false, "temporal_motion_vector_prediction_enabled_flag": true,
      "strong_intra_smoothing_enabled_flag": true, "video_usability_information_present_flag": false,
      "extension_present_flag": false
    }),
  )
}

/// The same set with the VUI of a stream whose HRD parameters are `decoder`.
fn timed(decoder: &Value) -> Value {
  joined(
    sequence(),
    &json!({
      "video_usability_information_present_flag": true, "aspect_ratio_information_present_flag": false,
      "overscan_information_present_flag": false, "video_signal_type_present_flag": false,
      "chroma_location_information_present_flag": false, "neutral_chroma_indication_flag": false,
      "field_sequence_flag": false, "frame_field_information_present_flag": false,
      "default_display_window_flag": false, "timing_information_present_flag": true, "number_of_units_in_tick": 1001,
      "time_scale": 60000, "picture_order_count_proportional_to_timing_flag": false,
      "hypothetical_reference_decoder_parameters_present_flag": true, "hypothetical_reference_decoder": decoder,
      "bitstream_restriction_flag": false
    }),
  )
}

/// A picture parameter set.
pub(crate) fn picture() -> Value {
  json!({
    "origin": "configuration_record", "picture_parameter_set_identifier": "0", "sequence_parameter_set_identifier": "0"
  })
}

/// The sub-layer of a rate of one picture a tick.
fn layer() -> Value {
  json!({
    "fixed_picture_rate_general_flag": true, "elemental_duration_in_ticks_minus_one": 0,
    "coded_picture_buffer_count_minus_one": 0
  })
}

/// HRD parameters without buffers of the sub-layers `layers`.
fn decoder(layers: &[Value]) -> Value {
  json!({
    "network_abstraction_layer_parameters_present_flag": false, "video_coding_layer_parameters_present_flag": false,
    "sub_layers": layers
  })
}

/// The details of the record whose reader stopped at the sequence parameter set `sequence`, before its third array.
pub(crate) fn stopped(sequence: &Value) -> Value {
  json!({
    "configuration_record": record(), "configuration_arrays": [array(32, 1), array(33, 1)],
    "video_parameter_sets": [video()], "sequence_parameter_sets": [sequence]
  })
}

/// The details of the record with the sequence parameter set `sequence` between its two others.
pub(crate) fn whole(sequence: &Value) -> Value {
  json!({
    "configuration_record": record(), "configuration_arrays": [array(32, 1), array(33, 1), array(34, 1)],
    "video_parameter_sets": [video()], "sequence_parameter_sets": [sequence], "picture_parameter_sets": [picture()]
  })
}

#[test]
fn a_record_its_sets_and_its_messages_stand_beside_h265_alone() {
  round_trip(&header("h265", &parsed(), &whole(&sequence())));
  // The messages of a record come from an array of SEI NAL units.
  let messages = json!({
    "configuration_record": joined(record(), &json!({ "number_of_arrays": 4 })),
    "configuration_arrays": [array(32, 1), array(33, 1), array(34, 1), array(39, 1)],
    "mastering_display": {
      "display_primaries_x": [13250, 7500, 34000], "display_primaries_y": [34500, 3000, 16000], "white_point_x": 15635,
      "white_point_y": 16450, "maximum_display_mastering_luminance": 10_000_000,
      "minimum_display_mastering_luminance": 50
    },
    "content_light_level": { "maximum_content_light_level": 1000, "maximum_picture_average_light_level": 400 },
    "unread_bytes": "3"
  });
  round_trip(&header(
    "h265",
    &parsed(),
    &joined(whole(&timed(&decoder(&[layer()]))), &messages),
  ));
  assert!(!reads_stream(&header("h264", &parsed(), &whole(&sequence()))));
  for list in LISTS {
    let stream = header("h265", &parsed(), &whole(&sequence()));
    let details = without(stream["codec_details"].clone(), list);
    assert!(!reads_stream(&with(stream, "codec_details", details)), "{list}");
  }
}

#[test]
fn a_sets_fields_follow_its_syntax() {
  // A field that the branch leaves out, one that it needs, and a value that its syntax element cannot hold
  let cases = [
    (json!({ "separate_color_plane_flag": false }), Later),
    (json!({ "conformance_window_left_offset": 0 }), Later),
    (json!({ "conformance_window_flag": true }), Later),
    (json!({ "sub_layer_level_present_flags": 0 }), Later),
    (json!({ "aspect_ratio_information_present_flag": false }), Later),
    (json!({ "range_extension_flag": false }), Later),
    (json!({ "picture_width_in_luma_samples": u32::MAX }), Malformed),
    (json!({ "profile_indication": 32 }), Malformed),
    (json!({ "video_parameter_set_identifier": "16" }), Malformed),
    (json!({ "sequence_parameter_set_identifier": 0 }), Malformed),
  ]
  .map(|(members, refused)| (joined(sequence(), &members), refused));
  let lacking = (without(sequence(), "picture_height_in_luma_samples"), Later);
  for (case, refused) in cases.into_iter().chain([lacking]) {
    for status in [parsed(), malformed()] {
      let stream = header("h265", &status, &whole(&case));
      assert_eq!(verdict_of(&stream), refused, "{case}");
    }
  }
  let several = joined(
    sequence(),
    &json!({
      "maximum_sub_layers_minus_one": 2, "sub_layer_profile_present_flags": 0, "sub_layer_level_present_flags": 3,
      "sub_layer_reserved_bits": 0xfff
    }),
  );
  assert!(gives(&parsed(), &whole(&several)));
  round_trip(&header("h265", &parsed(), &whole(&several)));
  // The six places of the sub-layers that a set of three does not have take twelve bits, and they are read with them.
  for case in [
    joined(several.clone(), &json!({ "sub_layer_level_present_flags": 4 })),
    joined(several.clone(), &json!({ "sub_layer_reserved_bits": 0x1000 })),
    joined(sequence(), &json!({ "sub_layer_reserved_bits": 0 })),
    without(several, "sub_layer_reserved_bits"),
  ] {
    assert!(!gives(&parsed(), &whole(&case)), "{case}");
  }
}

#[test]
fn the_48_constraint_bits_are_a_decimal_string_in_every_structure() {
  // The record, the video parameter set and the sequence parameter set store them at 64 bits, so that their JSON type
  // is a string whatever the value (JSON guide section 5.5); no value beyond the 48 bits reads.
  let with_bits = |bits: &Value| {
    let more = json!({ "constraint_indicator_flags": bits });
    let mut record_changed = whole(&sequence());
    record_changed["configuration_record"] = joined(record(), &more);
    let mut video_changed = whole(&sequence());
    video_changed["video_parameter_sets"] = json!([joined(video(), &more)]);
    [record_changed, video_changed, whole(&joined(sequence(), &more))]
  };
  let most = (1_u64 << 48) - 1;
  for bits in [0, 1, 0xb000_0000_0000, most] {
    for details in with_bits(&json!(bits.to_string())) {
      round_trip(&header("h265", &parsed(), &details));
    }
    for details in with_bits(&json!(bits)) {
      assert!(!reads(&parsed(), &details), "{details}");
    }
  }
  for text in [
    "281474976710656",
    "18446744073709551616",
    "01",
    "+1",
    "-1",
    "1.0",
    "0x1",
    "",
  ] {
    for details in with_bits(&json!(text)) {
      assert!(!reads(&parsed(), &details), "{details}");
    }
  }
  let read: CodecDetails =
    serde_json::from_value(header("h265", &parsed(), &whole(&sequence()))["codec_details"].clone()).unwrap();
  let CodecDetails::H265(details) = read else {
    panic!("no H.265 details");
  };
  let kept = [
    details.configuration_record().unwrap().constraint_indicator_flags(),
    details.video_parameter_sets()[0].constraint_indicator_flags(),
    details.sequence_parameter_sets()[0].constraint_indicator_flags(),
  ];
  assert_eq!(kept, [Some(0xb000_0000_0000); 3]);
}

#[test]
fn both_masks_of_the_sub_layers_stand_together() {
  // The review's case: a set cut after the first mask, whose flags alternate with the second's, so that no cut falls
  // between them.
  let cut = |set: &Value, masks: &[&str]| {
    let mut cut = json!({ "origin": "configuration_record" });
    for name in [
      "video_parameter_set_identifier",
      "base_layer_internal_flag",
      "base_layer_available_flag",
      "maximum_layers_minus_one",
      "temporal_identifier_nesting_flag",
      "reserved_ones",
      "profile_space",
      "tier_flag",
      "profile_indication",
      "profile_compatibility_flags",
      "constraint_indicator_flags",
      "level_indication",
    ] {
      if let Some(value) = set.get(name) {
        cut[name] = value.clone();
      }
    }
    cut["maximum_sub_layers_minus_one"] = json!(2);
    for name in masks {
      cut[name] = json!(1);
    }
    cut
  };
  let (profiles, levels) = ("sub_layer_profile_present_flags", "sub_layer_level_present_flags");
  let first = |set: Value| {
    json!({
      "configuration_record": record(), "configuration_arrays": [array(32, 1)], "video_parameter_sets": [set]
    })
  };
  let second = |set: Value| {
    json!({
      "configuration_record": record(), "configuration_arrays": [array(32, 1), array(33, 1)],
      "video_parameter_sets": [video()], "sequence_parameter_sets": [set]
    })
  };
  for (masks, stands) in [
    (&[][..], true),
    (&[profiles, levels], true),
    (&[profiles], false),
    (&[levels], false),
  ] {
    for status in [malformed(), truncated()] {
      assert_eq!(gives(&status, &first(cut(&video(), masks))), stands, "{masks:?}");
      assert_eq!(gives(&status, &second(cut(&sequence(), masks))), stands, "{masks:?}");
    }
  }
}

#[test]
fn a_cut_set_stands_last_beside_a_header_that_lacks_it() {
  let mut cut = json!({ "origin": "configuration_record" });
  for name in [
    "video_parameter_set_identifier",
    "maximum_sub_layers_minus_one",
    "temporal_identifier_nesting_flag",
  ] {
    cut[name] = sequence()[name].clone();
  }
  let mut details = stopped(&cut);
  assert!(gives(&truncated(), &details) && reads(&malformed(), &details));
  assert!(!gives(&parsed(), &details));
  // A set after it in its list, and a second cut set, are read by no reader.
  let mut later = details.clone();
  later["sequence_parameter_sets"] = json!([cut, sequence()]);
  later["configuration_arrays"][1]["number_of_units"] = json!(2);
  assert!(!gives(&truncated(), &later));
  details["video_parameter_sets"] =
    json!([{ "origin": "configuration_record", "video_parameter_set_identifier": "0" }]);
  assert!(!gives(&truncated(), &details));
}

#[test]
fn a_set_without_a_field_stands_last_beside_a_malformed_or_cut_header() {
  let empty = json!({ "origin": "configuration_record" });
  assert!(gives(&malformed(), &stopped(&empty)) && reads(&truncated(), &stopped(&empty)));
  assert!(!gives(&parsed(), &stopped(&empty)));
  let mut before = stopped(&sequence());
  before["sequence_parameter_sets"] = json!([empty, sequence()]);
  before["configuration_arrays"][1]["number_of_units"] = json!(2);
  assert!(!gives(&malformed(), &before));
}

#[test]
fn a_count_beyond_its_range_shows_its_set_malformed() {
  let mut beyond = json!({ "origin": "configuration_record", "video_parameter_set_identifier": "0" });
  beyond["maximum_sub_layers_minus_one"] = json!(7);
  assert!(gives(&malformed(), &stopped(&beyond)));
  assert!(!gives(&parsed(), &stopped(&beyond)) && !gives(&truncated(), &stopped(&beyond)));
  // No field follows it.
  beyond["temporal_identifier_nesting_flag"] = json!(true);
  assert!(!gives(&malformed(), &stopped(&beyond)));
  let buffers = json!({
    "fixed_picture_rate_general_flag": true, "elemental_duration_in_ticks_minus_one": 0,
    "coded_picture_buffer_count_minus_one": 32
  });
  let set = without(
    without(timed(&decoder(&[buffers])), "bitstream_restriction_flag"),
    "extension_present_flag",
  );
  assert!(gives(&malformed(), &stopped(&set)) && !gives(&truncated(), &stopped(&set)));
}

#[test]
fn a_reference_decoder_holds_no_more_sub_layers_than_its_set() {
  assert!(gives(&parsed(), &whole(&timed(&decoder(&[layer()])))));
  assert!(!gives(&parsed(), &whole(&timed(&decoder(&[layer(), layer()])))));
  assert!(!gives(&parsed(), &whole(&timed(&decoder(&[])))));
  // Alone as inside its set, the reader takes as many sub-layers as the syntax has, each field of its width, and the
  // check holds the set to the order of both (the review of plan revision 361).
  let alone = |value: &Value| serde_json::from_value::<H265HypotheticalReferenceDecoderDetails>(value.clone()).is_ok();
  assert!(alone(&decoder(&vec![layer(); 7])));
  assert!(!alone(&decoder(&vec![layer(); 8])));
  assert!(!alone(&without(decoder(&[]), "sub_layers")));
  assert!(!alone(&joined(decoder(&[layer()]), &json!({ "bit_rate_scale": 16 }))));
  let sub_layer = |value: &Value| serde_json::from_value::<H265SubLayerDetails>(value.clone()).is_ok();
  assert!(!sub_layer(&joined(
    layer(),
    &json!({ "coded_picture_buffer_count_minus_one": u32::MAX })
  )));
  let delayed = json!({
    "fixed_picture_rate_general_flag": false, "fixed_picture_rate_within_sequence_flag": false, "low_delay_flag": true
  });
  assert!(sub_layer(&delayed));
  for disordered in [
    joined(decoder(&[layer()]), &json!({ "bit_rate_scale": 0 })),
    json!({ "sub_layers": [] }),
    decoder(&[json!({})]),
    decoder(&[joined(layer(), &json!({ "low_delay_flag": true }))]),
    decoder(&[joined(delayed, &json!({ "coded_picture_buffer_count_minus_one": 0 }))]),
  ] {
    assert!(alone(&disordered), "{disordered}");
    assert!(!gives(&parsed(), &whole(&timed(&disordered))), "{disordered}");
  }
}
