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

//! H.266 details, JSON guide and `consistency-check.md` section 8.13: the fields of a parameter set, the first
//! picture's activation and what the walk of the byte stream counted.

use cc_media_probe::details::{CodecDetails, H266ActivationDetails};
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::fixtures::{stream, with};
use crate::given::Verdict::{Later, Malformed};
use crate::given::{gives_stream, verdict_of};
use crate::h265::joined;
use crate::stream_records::reads_stream;
use crate::vp::{malformed, without};

/// The lists of the details, each written when empty.
const LISTS: [&str; 3] = [
  "video_parameter_sets",
  "sequence_parameter_sets",
  "picture_parameter_sets",
];

/// A video stream of `codec` whose header has `status` and whose H.266 details have `members`, with every list.
pub(super) fn header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": "h266", "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for list in LISTS {
    details[list] = json!([]);
  }
  let mut stream = with(stream(0, "video"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", joined(details, members))
}

/// Whether the reader takes these details beside that header state.
fn reads(status: &Value, members: &Value) -> bool {
  reads_stream(&header("h266", status, members))
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(status: &Value, members: &Value) -> bool {
  gives_stream(&header("h266", status, members))
}

/// A video parameter set of two layers.
fn video() -> Value {
  json!({
    "video_parameter_set_identifier": "2", "maximum_layers_minus_one": 1, "maximum_sublayers_minus_one": 0
  })
}

/// The profile, tier and level of a Main 10 set at level 4.1.
fn profile() -> Value {
  json!({
    "profile_indication": 1, "tier_flag": false, "level_indication": 67, "frame_only_constraint_flag": true,
    "multilayer_enabled_flag": false, "general_constraints_present_flag": false, "number_of_sub_profiles": 0
  })
}

/// A sequence parameter set of 1920 by 1088 pictures without timing or a VUI.
pub(super) fn sequence() -> Value {
  joined(
    profile(),
    &json!({
      "sequence_parameter_set_identifier": "1", "video_parameter_set_identifier": "2",
      "maximum_sublayers_minus_one": 0, "chroma_format_indication": 1, "log2_coding_tree_unit_size_minus_five": 2,
      "profile_and_buffer_parameters_present_flag": true, "reference_picture_resampling_enabled_flag": false,
      "maximum_picture_width_in_luma_samples": 1920, "maximum_picture_height_in_luma_samples": 1088,
      "conformance_window_flag": false, "subpicture_information_present_flag": false, "bit_depth_minus_eight": 2,
      "timing_parameters_present_flag": false, "field_sequence_flag": false,
      "video_usability_information_present_flag": false, "extension_flag": false
    }),
  )
}

/// The same set with a rate fixed at two ticks a picture and the VUI of a progressive source.
fn described() -> Value {
  joined(
    sequence(),
    &json!({
      "timing_parameters_present_flag": true, "number_of_units_in_tick": 1001, "time_scale": 60000,
      "network_abstraction_layer_parameters_present_flag": false,
      "video_coding_layer_parameters_present_flag": false, "fixed_picture_rate_general_flag": true,
      "elemental_duration_in_ticks_minus_one": 1, "video_usability_information_present_flag": true,
      "video_usability_information_payload_size_minus_one": 9, "progressive_source_flag": true,
      "interlaced_source_flag": false, "non_packed_constraint_flag": true, "non_projected_constraint_flag": true,
      "aspect_ratio_information_present_flag": true, "aspect_ratio_constant_flag": true,
      "aspect_ratio_indication": 255, "sample_aspect_ratio_width": 4, "sample_aspect_ratio_height": 3,
      "overscan_information_present_flag": false, "color_description_present_flag": true, "color_primaries": 9,
      "transfer_characteristics": 16, "matrix_coefficients": 9, "video_full_range_flag": false,
      "chroma_location_information_present_flag": true, "chroma_sample_location_type_frame": 2
    }),
  )
}

/// A picture parameter set that names the sequence parameter set.
pub(super) fn picture() -> Value {
  json!({
    "picture_parameter_set_identifier": "3", "sequence_parameter_set_identifier": "1",
    "picture_width_in_luma_samples": 1920, "picture_height_in_luma_samples": 1088
  })
}

/// The details of a stream of one set of each kind whose walk reached its first slice, with the sequence parameter set
/// `sequence`.
pub(super) fn walked(sequence: &Value) -> Value {
  json!({
    "video_parameter_sets": [video()], "sequence_parameter_sets": [sequence], "picture_parameter_sets": [picture()],
    "activation": { "picture_parameter_set_identifier": "3" }, "primary_sequence_parameter_set": 0
  })
}

/// Those of a walk that stopped before its first slice.
fn stopped(sequence: &Value) -> Value {
  without(
    without(walked(sequence), "activation"),
    "primary_sequence_parameter_set",
  )
}

#[test]
fn the_sets_the_messages_and_the_activation_stand_beside_h266_alone() {
  round_trip(&header("h266", &parsed(), &walked(&sequence())));
  let more = json!({
    "mastering_display": {
      "display_primaries_x": [13250, 7500, 34000], "display_primaries_y": [34500, 3000, 16000], "white_point_x": 15635,
      "white_point_y": 16450, "maximum_display_mastering_luminance": 10_000_000,
      "minimum_display_mastering_luminance": 50
    },
    "content_light_level": { "maximum_content_light_level": 1000, "maximum_picture_average_light_level": 400 },
    "slices_passed_over": 2
  });
  round_trip(&header("h266", &parsed(), &joined(walked(&described()), &more)));
  assert!(!reads_stream(&header("h265", &parsed(), &walked(&sequence()))));
  for list in LISTS {
    let stream = header("h266", &parsed(), &walked(&sequence()));
    let details = without(stream["codec_details"].clone(), list);
    assert!(!reads_stream(&with(stream, "codec_details", details)), "{list}");
  }
}

#[test]
fn a_sets_fields_follow_its_syntax() {
  // A field that the branch leaves out, one that it needs, and a value that its syntax element cannot hold
  let cases = [
    (
      joined(sequence(), &json!({ "resolution_change_allowed_flag": false })),
      Later,
    ),
    (
      joined(sequence(), &json!({ "conformance_window_left_offset": 0 })),
      Later,
    ),
    (joined(sequence(), &json!({ "conformance_window_flag": true })), Later),
    (joined(sequence(), &json!({ "sublayer_level_present_flags": 0 })), Later),
    (joined(sequence(), &json!({ "number_of_units_in_tick": 1001 })), Later),
    (joined(sequence(), &json!({ "range_extension_flag": false })), Later),
    (joined(sequence(), &json!({ "extension_flag": true })), Later),
    (joined(sequence(), &json!({ "profile_indication": 128 })), Malformed),
    (joined(sequence(), &json!({ "chroma_format_indication": 4 })), Malformed),
    (
      joined(sequence(), &json!({ "bit_depth_minus_eight": u32::MAX })),
      Malformed,
    ),
    (
      joined(sequence(), &json!({ "sequence_parameter_set_identifier": "16" })),
      Malformed,
    ),
    (
      joined(sequence(), &json!({ "video_parameter_set_identifier": 2 })),
      Malformed,
    ),
    (
      joined(described(), &json!({ "fixed_picture_rate_within_sequence_flag": true })),
      Later,
    ),
    (joined(described(), &json!({ "aspect_ratio_indication": 1 })), Later),
    (joined(described(), &json!({ "interlaced_source_flag": true })), Later),
    (
      joined(described(), &json!({ "chroma_sample_location_type_top_field": 1 })),
      Later,
    ),
    (without(described(), "elemental_duration_in_ticks_minus_one"), Later),
    (without(sequence(), "maximum_picture_height_in_luma_samples"), Later),
    (without(sequence(), "extension_flag"), Later),
  ];
  for (case, refused) in cases {
    for status in [parsed(), malformed()] {
      let stream = header("h266", &status, &walked(&case));
      assert_eq!(verdict_of(&stream), refused, "{case}");
    }
  }
  let extended = json!({ "extension_flag": true, "range_extension_flag": true, "extension_reserved_bits": 127 });
  round_trip(&header("h266", &parsed(), &walked(&joined(sequence(), &extended))));
  // A mask of the levels of the sublayers below the highest, one bit for each
  let several = |mask: u8| {
    joined(
      sequence(),
      &json!({ "maximum_sublayers_minus_one": 2, "sublayer_level_present_flags": mask }),
    )
  };
  round_trip(&header("h266", &parsed(), &walked(&several(3))));
  assert!(!gives(&parsed(), &walked(&several(4))));
  // The reader stops at a count of sublayers beyond its range, and at a set whose bits run out.
  let first = [
    "sequence_parameter_set_identifier",
    "video_parameter_set_identifier",
    "maximum_sublayers_minus_one",
  ];
  let mut cut = json!({});
  for name in first {
    cut[name] = sequence()[name].clone();
  }
  let beyond = joined(cut.clone(), &json!({ "maximum_sublayers_minus_one": 7 }));
  let of = |set: &Value| json!({ "video_parameter_sets": [video()], "sequence_parameter_sets": [set] });
  assert!(gives(&malformed(), &of(&beyond)) && !gives(&parsed(), &of(&beyond)));
  assert!(!gives(&truncated(), &of(&beyond)));
  assert!(gives(&malformed(), &of(&cut)) && gives(&truncated(), &of(&cut)) && !gives(&parsed(), &of(&cut)));
  assert!(!gives(
    &truncated(),
    &json!({ "sequence_parameter_sets": [cut, sequence()] })
  ));
}

/// The set of `described` whose payload states `size` bytes less 1, with its fields as far as `last` alone.
fn within(size: u32, last: Option<&str>) -> Value {
  let mut set = joined(
    described(),
    &json!({ "video_usability_information_payload_size_minus_one": size }),
  );
  let order = [
    "video_usability_information_payload_size_minus_one",
    "progressive_source_flag",
    "interlaced_source_flag",
    "non_packed_constraint_flag",
    "non_projected_constraint_flag",
    "aspect_ratio_information_present_flag",
    "aspect_ratio_constant_flag",
    "aspect_ratio_indication",
    "sample_aspect_ratio_width",
    "sample_aspect_ratio_height",
    "overscan_information_present_flag",
    "color_description_present_flag",
    "color_primaries",
    "transfer_characteristics",
    "matrix_coefficients",
    "video_full_range_flag",
    "chroma_location_information_present_flag",
    "chroma_sample_location_type_frame",
    "extension_flag",
  ];
  for name in order
    .iter()
    .rev()
    .take_while(|name| last.is_some_and(|last| last != **name))
  {
    set = without(set, name);
  }
  set
}

#[test]
fn the_usability_information_lies_within_the_payload_whose_size_the_set_states() {
  let size = "video_usability_information_payload_size_minus_one";
  // Its fields take 77 bits, and a payload at most 1,024 bytes.
  for stated in [9, 1023] {
    round_trip(&header("h266", &parsed(), &walked(&within(stated, None))));
  }
  for stated in [0, 8, 1024, 1_000_000] {
    let details = walked(&within(stated, None));
    assert!(
      !gives(&parsed(), &details) && !gives(&malformed(), &details),
      "{stated}"
    );
  }
  // The reader stops at a size beyond them, and at the field that shows the payload too short: at 9 bytes, the flag of
  // the color, at 1 that of the aspect ratio, and at 3 the aspect ratio that states its two sizes.
  let alone = |set: &Value| json!({ "sequence_parameter_sets": [set] });
  for (stated, last) in [
    (1024, size),
    (8, "color_description_present_flag"),
    (0, "aspect_ratio_information_present_flag"),
    (2, "aspect_ratio_indication"),
  ] {
    let details = alone(&within(stated, Some(last)));
    round_trip(&header("h266", &malformed(), &details));
    assert!(!gives(&truncated(), &details), "{stated}");
  }
  for (stated, later) in [
    (1024, "progressive_source_flag"),
    (8, "color_primaries"),
    (0, "aspect_ratio_constant_flag"),
    (2, "sample_aspect_ratio_width"),
  ] {
    assert!(!gives(&malformed(), &alone(&within(stated, Some(later)))), "{stated}");
  }
  // A payload that holds what was read of it may be cut there.
  for (stated, last) in [(1023, size), (8, "overscan_information_present_flag")] {
    assert!(gives(&truncated(), &alone(&within(stated, Some(last)))), "{stated}");
  }
}

#[test]
fn the_links_of_the_activation_end_where_the_sets_say() {
  // A link without an answer: of a stream that began after its sets, whose header parses, or a damaged one.
  let unknown = without(walked(&sequence()), "primary_sequence_parameter_set");
  let naming = |identifier: &str| json!({ "activation": { "picture_parameter_set_identifier": identifier } });
  let other = joined(unknown.clone(), &naming("9"));
  round_trip(&header("h266", &malformed(), &other));
  round_trip(&header("h266", &parsed(), &other));
  // A primary set that the links do not reach, and links that reach a set which is not primary
  for contradictory in [
    joined(other, &json!({ "primary_sequence_parameter_set": 0 })),
    unknown,
    joined(stopped(&sequence()), &json!({ "primary_sequence_parameter_set": 0 })),
  ] {
    assert!(!gives(&parsed(), &contradictory), "{contradictory}");
  }
  // An index beyond the list names no set, which the reader refuses.
  let beyond = joined(walked(&sequence()), &json!({ "primary_sequence_parameter_set": 1 }));
  assert!(!reads(&parsed(), &beyond));
  // An identifier that no Exp-Golomb code of the reader gives
  let most = json!(u32::MAX.to_string());
  assert!(
    serde_json::from_value::<H266ActivationDetails>(json!({ "picture_parameter_set_identifier": most })).is_err()
  );
  // The last set of an identifier answers.
  let mut later = walked(&sequence());
  later["sequence_parameter_sets"] = json!([sequence(), described()]);
  assert!(!gives(&parsed(), &later));
  later["primary_sequence_parameter_set"] = json!(1);
  round_trip(&header("h266", &parsed(), &later));
}

#[test]
fn a_walk_that_stopped_before_its_first_slice_is_not_parsed() {
  let light = json!({
    "content_light_level": { "maximum_content_light_level": 1000, "maximum_picture_average_light_level": 400 }
  });
  for members in [stopped(&sequence()), light, json!({ "slices_passed_over": 3 })] {
    round_trip(&header("h266", &truncated(), &members));
    assert!(
      gives(&malformed(), &members) && !gives(&parsed(), &members),
      "{members}"
    );
  }
  // No count is 0, and a walk that passed over slices reached a sequence parameter set before its first picture.
  assert!(!gives(&truncated(), &json!({ "slices_passed_over": 0 })));
  let without_sets = joined(
    json!({ "slices_passed_over": 3 }),
    &json!({ "activation": { "picture_parameter_set_identifier": "3" } }),
  );
  assert!(!gives(&malformed(), &without_sets));
}

#[test]
fn sets_are_counted_once_as_many_are_kept() {
  let kept = |count: usize| {
    let mut details = walked(&sequence());
    details["video_parameter_sets"] = json!(vec![video(); count]);
    joined(details, &json!({ "omitted_video_parameter_sets": 1 }))
  };
  round_trip(&header("h266", &parsed(), &kept(16)));
  assert!(!gives(&parsed(), &kept(15)) && !gives(&parsed(), &kept(17)));
}

#[test]
fn the_accessors_give_the_fields_as_stored() {
  let stream = header("h266", &parsed(), &walked(&described()));
  let read: CodecDetails = serde_json::from_value(stream["codec_details"].clone()).unwrap();
  let CodecDetails::H266(details) = read else {
    panic!("no H.266 details");
  };
  let primary = details.primary_sequence_parameter_set().unwrap();
  assert_eq!(primary.sequence_parameter_set_identifier(), Some(1));
  assert_eq!(primary.maximum_picture_width_in_luma_samples(), Some(1920));
  assert_eq!(primary.sample_aspect_ratio_width(), Some(4));
  assert_eq!(primary.chroma_sample_location_type_frame(), Some(2));
  assert_eq!(primary.sublayer_level_present_flags(), None);
  assert_eq!(details.activation().unwrap().picture_parameter_set_identifier(), 3);
  assert_eq!(
    details.picture_parameter_sets()[0].picture_height_in_luma_samples(),
    Some(1088)
  );
}
