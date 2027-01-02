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

//! Codec headers that a later version can read further than this one does (`docs/guide/stability.md` section 4.1), from
//! the review of plan revision 361, which wrote five of them by hand and found each refused: more parameter sets kept,
//! a damaged set passed over, the fields of another profile, and another place at which a parser stops. The reader
//! judges each field of a codec header by itself, and the check of this version's parsers alone holds the fields to
//! their order, their branches and their limits (`json-output.md` section 8, `consistency-check.md` section 8). So it is
//! for the version at which a header ends: a release after this one and one before it stop at others, as the review of
//! plan revision 362 found refused.

use serde_json::{Value, json};

use crate::ac3::{parsed, truncated, unsupported};
use crate::fixtures::with;
use crate::given::Verdict::{Given, Later, Malformed};
use crate::given::{gives_stream, verdict_of};
use crate::h265::joined;
use crate::later_headers::{KINDS, header, not_found, protected};
use crate::later_values::is_of_a_later_version;
use crate::stream_records::reads_stream;
use crate::vp::{malformed, without};
use crate::{av1, dts, dv, h264, h264_activation, h265, h265_activation, h266};

/// For each kind, a field that its parser reads behind others, without any of them, as no parser of this version gives
/// it.
fn far_field(kind: &str) -> Value {
  match kind {
    "flac" | "alac" => json!({ "sample_rate": 48000 }),
    "aac" => json!({ "extension_flag": false }),
    "mpeg_audio" => json!({ "emphasis": 0 }),
    "ac3" => json!({ "dialogue_normalization": 31 }),
    "enhanced_ac3" => json!({ "substreams": [{ "bit_stream_mode": 0 }] }),
    "truehd" => json!({ "substream_information": 1 }),
    "dts" => json!({ "dialog_normalization": 1 }),
    "ac4" => json!({ "targets": [{ "device_category": 1 }] }),
    "audio_specific_configuration" => json!({ "channel_configuration": 2 }),
    "opus" => json!({ "coupled_count": 1 }),
    "vorbis" => json!({ "framing_flag": true }),
    "pcm" => json!({ "bits_per_sample": 16 }),
    "vp8" => json!({ "width": 320 }),
    "vp9" => json!({ "frame_width_minus_one": 319 }),
    "av1" => json!({ "high_bit_depth": false }),
    "prores" => json!({ "alpha_channel_type": 0 }),
    "motion_jpeg" => json!({ "component_count": 3 }),
    "mpeg_video" => json!({ "chroma_format": 1 }),
    "dv" => json!({ "quantization": 0 }),
    "ffv1" => json!({ "intra": 0 }),
    "h264" | "h265" => json!({ "sequence_parameter_sets": [{ "origin": "sample", "bit_depth_luma_minus_eight": 0 }] }),
    "h266" => json!({ "sequence_parameter_sets": [{ "bit_depth_minus_eight": 2 }] }),
    "three_gpp_timed_text" => json!({ "font_size": 18 }),
    "webvtt" => json!({ "regions": [{ "lines": 3 }] }),
    "vobsub" => json!({ "frame_width": 720 }),
    "pgs" => json!({ "composition_object_count": 1 }),
    "dvb_subtitle" => json!({ "page_state": 2 }),
    other => panic!("no field of {other}"),
  }
}

#[test]
fn a_field_of_each_kind_stands_alone_beside_a_header_that_was_read() {
  for (kind, ..) in KINDS {
    let field = far_field(kind);
    for status in [parsed(), malformed(), truncated()] {
      let stream = header(kind, &status, &field);
      // Each part of a WebVTT header may be absent, but for a cut, which gives none.
      let expected = if kind == "webvtt" && status != truncated() {
        Given
      } else {
        Later
      };
      assert_eq!(verdict_of(&stream), expected, "{kind} {status}");
    }
    is_of_a_later_version(&without(header(kind, &truncated(), &field), "protection"));
    // A later version can stop at a version that no field here states.
    is_of_a_later_version(&without(header(kind, &unsupported(), &field), "protection"));
    assert!(reads_stream(&header(kind, &unsupported(), &json!({}))), "{kind}");
    // A state that says that no field was read holds none in any version.
    let pending = json!({ "state": "identified", "identification": "pending_parser" });
    let compressed =
      json!({ "state": "compression_unavailable", "reason": { "kind": "feature_disabled", "feature": "zlib" } });
    let skipped = json!({ "state": "not_attempted" });
    for status in [protected(), not_found(), pending, compressed, skipped] {
      assert!(reads_stream(&header(kind, &status, &json!({}))), "{kind} {status}");
      assert_eq!(verdict_of(&header(kind, &status, &field)), Malformed, "{kind} {status}");
    }
  }
}

/// For a kind, the list whose one record holds the fields, or none for the details themselves, and for each field the
/// largest value of its syntax element and one that the element cannot give.
type FieldValues = (&'static str, Option<&'static str>, Vec<(&'static str, Value, Value)>);

/// Fields of the kinds and records whose own tests hold no value past its syntax element. An Exp-Golomb code of 31
/// leading zero bits gives at most 4,294,967,294 (ITU-T H.264, section 9.1).
fn field_values() -> Vec<FieldValues> {
  let code = |name| (name, json!(u32::MAX - 1), json!(u32::MAX));
  let identifier = |name| (name, json!("4294967294"), json!("4294967295"));
  let up_to = |name, largest: u32| (name, json!(largest), json!(largest.saturating_add(1)));
  let decoder = |scale: u8| {
    json!({
      "bit_rate_scale": scale, "bit_rate_values_minus_one": [], "coded_picture_buffer_size_values_minus_one": [],
      "constant_bit_rate_flags": []
    })
  };
  vec![
    (
      "vorbis",
      None,
      vec![up_to("block_size_zero", 15), up_to("block_size_one", 15)],
    ),
    (
      "vp9",
      None,
      vec![
        up_to("profile", 3),
        up_to("frame_type", 1),
        up_to("reset_frame_context", 3),
        up_to("color_space", 7),
      ],
    ),
    (
      "h264",
      Some("sequence_parameter_sets"),
      vec![
        identifier("sequence_parameter_set_identifier"),
        code("chroma_format_indication"),
        code("maximum_decoded_frame_buffering"),
        ("constraint_set_flags", json!(0b1111_1100), json!(0b1111_1110)),
        up_to("reserved_zero_bits", 3),
        up_to("video_format", 7),
        ("offset_for_non_reference_picture", json!(-i32::MAX), json!(i32::MIN)),
        (
          "network_abstraction_layer_hypothetical_reference_decoder",
          decoder(15),
          decoder(16),
        ),
      ],
    ),
    (
      "h265",
      Some("picture_parameter_sets"),
      vec![
        identifier("picture_parameter_set_identifier"),
        identifier("sequence_parameter_set_identifier"),
      ],
    ),
    (
      "h266",
      Some("video_parameter_sets"),
      vec![
        ("video_parameter_set_identifier", json!("15"), json!("16")),
        up_to("maximum_layers_minus_one", 63),
        up_to("maximum_sublayers_minus_one", 7),
      ],
    ),
    (
      "h266",
      Some("picture_parameter_sets"),
      vec![
        ("picture_parameter_set_identifier", json!("63"), json!("64")),
        ("sequence_parameter_set_identifier", json!("15"), json!("16")),
        code("picture_width_in_luma_samples"),
      ],
    ),
  ]
}

#[test]
fn a_reader_holds_each_field_to_its_own_syntax_element() {
  for (kind, list, fields) in field_values() {
    for (name, largest, beyond) in fields {
      let stream = |value: &Value| {
        let mut record = json!({ name: value });
        let members = match list {
          None => record,
          Some(list) => {
            if kind != "h266" {
              record["origin"] = json!("sample");
            }
            json!({ list: [record] })
          }
        };
        header(kind, &malformed(), &members)
      };
      assert!(reads_stream(&stream(&largest)), "{kind} {name} {largest}");
      assert_eq!(verdict_of(&stream(&beyond)), Malformed, "{kind} {name} {beyond}");
    }
  }
}

/// What this version keeps of a header that ends at a version that it does not read, and the fields of the same header
/// as far as a later one reads it, which stops at a second version or at another field.
fn headers_of_two_steps() -> Vec<(&'static str, Value, Value)> {
  let block = with(dv::header_block(), "track_application_identifier", json!("2"));
  let source = with(block.clone(), "fifty_field_system", json!(false));
  let micro = |micro: u8| {
    (
      "ffv1",
      json!({ "version": 4 }),
      json!({ "version": 4, "micro_version": micro }),
    )
  };
  let boxed = |codec| {
    (
      codec,
      json!({ "configuration": { "version": 2 } }),
      json!({ "configuration": { "version": 2, "flags": 0 } }),
    )
  };
  vec![
    // RFC 9043 reads `micro_version` from version 3 up (section 4.2.2).
    micro(0),
    micro(1),
    micro(2),
    ("dv", block, with(source, "video_signal_type", json!(20))),
    (
      "av1",
      json!({ "configuration": { "marker": true, "version": 2 } }),
      json!({ "configuration": { "marker": true, "version": 2, "sequence_profile": 5 } }),
    ),
    (
      "alac",
      json!({ "wrapper_version": 1 }),
      json!({ "wrapper_version": 1, "wrapper_flags": 0, "frame_length": 4096, "compatible_version": 1 }),
    ),
    (
      "flac",
      json!({ "configuration_version": 1 }),
      json!({ "configuration_version": 1, "configuration_flags": 0 }),
    ),
    boxed("vp8"),
    boxed("vp9"),
  ]
}

#[test]
fn a_later_version_can_stop_at_a_second_version() {
  for (kind, first, second) in headers_of_two_steps() {
    let stream = |members: &Value| without(header(kind, &unsupported(), members), "protection");
    assert!(gives_stream(&stream(&first)), "{kind} {first}");
    is_of_a_later_version(&stream(&second));
  }
}

/// For each kind whose header states a version, what a release that did not read one of this version's keeps of it.
fn versions_that_this_one_reads() -> Vec<(&'static str, Value)> {
  vec![
    ("flac", json!({ "configuration_version": 0 })),
    ("ac3", json!({ "sample_rate_code": 0, "bit_stream_identification": 10 })),
    (
      "enhanced_ac3",
      json!({ "substreams": [{ "bit_stream_identification": 16 }] }),
    ),
    ("dts", dts::through_revision(7)),
    ("ac4", json!({ "dsi_version": 1 })),
    ("opus", json!({ "version": 1 })),
    ("vorbis", json!({ "version": 0 })),
    ("alac", json!({ "frame_length": 4096, "compatible_version": 0 })),
    ("pcm", json!({ "data_format": "6c70636d", "sound_version": 2 })),
    (
      "vp8",
      json!({ "frame_type": 0, "version": 3, "show_frame": true, "first_partition_size": 4 }),
    ),
    ("vp9", json!({ "configuration": { "version": 1 } })),
    ("av1", json!({ "configuration": { "marker": true, "version": 1 } })),
    (
      "prores",
      json!({ "frame_size": 4096, "frame_header_size": 148, "bitstream_version": 1 }),
    ),
    ("motion_jpeg", json!({ "frame_marker": 192 })),
    ("dv", dv::header_block()),
    ("ffv1", json!({ "version": 3, "micro_version": 4 })),
    (
      "h264",
      json!({ "configuration_record": { "configuration_version": 1 } }),
    ),
    (
      "h265",
      json!({ "configuration_record": { "configuration_version": 1 } }),
    ),
  ]
}

#[test]
fn an_earlier_release_stopped_at_a_version_that_this_one_reads() {
  // A reader that asked its own parsers where the header ends would refuse the reports of the releases before it, once
  // its parsers learn the version at which those stopped.
  for (kind, members) in versions_that_this_one_reads() {
    is_of_a_later_version(&without(header(kind, &unsupported(), &members), "protection"));
  }
}

#[test]
fn a_later_version_can_keep_more_parameter_sets() {
  let h264 = |count: usize| {
    let mut members = h264_activation::walked(&json!([h264::sequence("sample")]), Some(0));
    members["picture_parameter_sets"] = json!(vec![h264::picture("sample"); count]);
    h264::header("h264", &parsed(), &members)
  };
  let h265 = |count: usize| {
    let sets = vec![h265_activation::own(h265::picture()); count];
    h265::header(
      "h265",
      &parsed(),
      &joined(h265_activation::walked(), &json!({ "picture_parameter_sets": sets })),
    )
  };
  let h266 = |count: usize| {
    let sets = json!({ "picture_parameter_sets": vec![h266::picture(); count] });
    h266::header("h266", &parsed(), &joined(h266::walked(&h266::sequence()), &sets))
  };
  for (kept, more) in [(h264(32), h264(33)), (h265(64), h265(65)), (h266(64), h266(65))] {
    assert!(gives_stream(&kept));
    is_of_a_later_version(&more);
  }
}

#[test]
fn a_later_version_can_pass_over_a_damaged_parameter_set() {
  // The second set is good, and the picture that names it parses, though the first one broke off.
  let intact = h264::sequence("sample");
  let sets = json!([h264::cut_sample(), intact]);
  let h264 = |status: &Value| h264::header("h264", status, &h264_activation::walked(&sets, Some(1)));
  let broken = json!({ "origin": "sample", "video_parameter_set_identifier": "0" });
  let sets = json!({
    "sequence_parameter_sets": [broken, h265_activation::own(h265::sequence())], "primary_sequence_parameter_set": 1
  });
  let members = joined(h265_activation::walked(), &sets);
  let h265 = |status: &Value| h265::header("h265", status, &members);
  let broken = json!({ "sequence_parameter_set_identifier": "0" });
  let sets = json!({ "sequence_parameter_sets": [broken, h266::sequence()], "primary_sequence_parameter_set": 1 });
  let members = joined(h266::walked(&h266::sequence()), &sets);
  let h266 = |status: &Value| h266::header("h266", status, &members);
  for status in [parsed(), malformed()] {
    for stream in [h264(&status), h265(&status), h266(&status)] {
      is_of_a_later_version(&stream);
    }
  }
}

#[test]
fn a_later_version_can_read_the_fields_of_another_profile() {
  // The public notes name the profiles 100, 110, 122 and 144 beside the extension of the record, and "do not establish
  // the complete profile condition".
  let extended = |profile: u8| {
    let mut members = h264::whole();
    for (name, value) in h264::extension() {
      members["configuration_record"][name] = value;
    }
    members["configuration_record"]["profile_indication"] = json!(profile);
    h264::header("h264", &parsed(), &members)
  };
  assert!(gives_stream(&extended(100)));
  is_of_a_later_version(&extended(244));
  // A profile that a later edition lists beside `chroma_format_idc`, and one that it takes off the list.
  let chroma = |profile: u8| {
    let mut members = h264::whole();
    members["sequence_parameter_sets"][0]["profile_indication"] = json!(profile);
    h264::header("h264", &parsed(), &members)
  };
  assert!(gives_stream(&chroma(244)));
  is_of_a_later_version(&chroma(200));
  let mut plain = chroma(244);
  let set = &mut plain["codec_details"]["sequence_parameter_sets"][0];
  for name in [
    "chroma_format_indication",
    "bit_depth_luma_minus_eight",
    "bit_depth_chroma_minus_eight",
    "quantization_parameter_prime_y_zero_transform_bypass_flag",
    "sequence_scaling_matrix_present_flag",
  ] {
    *set = without(set.take(), name);
  }
  is_of_a_later_version(&plain);
}

/// The fields of the sequence header that `av1::sequence` gives behind its OBU header, in their order (AV1 Bitstream &
/// Decoding Process Specification, section 5.5), its one operating point among them.
const AV1_ORDER: [&str; 42] = [
  "sequence_profile",
  "still_picture",
  "reduced_still_picture_header",
  "timing_information_present_flag",
  "number_of_units_in_display_tick",
  "time_scale",
  "equal_picture_interval",
  "number_of_ticks_per_picture_minus_one",
  "decoder_model_information_present_flag",
  "initial_display_delay_present_flag",
  "operating_points_count_minus_one",
  "operating_points",
  "frame_width_bits_minus_one",
  "frame_height_bits_minus_one",
  "maximum_frame_width_minus_one",
  "maximum_frame_height_minus_one",
  "frame_identifier_numbers_present_flag",
  "use_128_by_128_superblock",
  "enable_filter_intra",
  "enable_intra_edge_filter",
  "enable_inter_intra_compound",
  "enable_masked_compound",
  "enable_warped_motion",
  "enable_dual_filter",
  "enable_order_hint",
  "enable_joint_compound",
  "enable_reference_frame_motion_vectors",
  "sequence_choose_screen_content_tools",
  "sequence_choose_integer_motion_vector",
  "order_hint_bits_minus_one",
  "enable_super_resolution",
  "enable_constrained_directional_enhancement_filter",
  "enable_restoration",
  "high_bit_depth",
  "monochrome",
  "color_description_present_flag",
  "color_primaries",
  "transfer_characteristics",
  "matrix_coefficients",
  "color_range",
  "chroma_sample_position",
  "separate_chroma_delta_quantizers",
];

#[test]
fn a_later_parser_can_stop_a_malformed_header_at_any_field() {
  let whole = av1::sequence();
  let mut stopped = json!({ "operating_points": [] });
  for name in [
    "obu_extension_flag",
    "obu_has_size_field",
    "obu_reserved_bit",
    "obu_size",
  ] {
    stopped[name] = whole[name].clone();
  }
  let mut given = Vec::new();
  for name in AV1_ORDER {
    stopped[name] = whole[name].clone();
    let stream = av1::header(&malformed(), &stopped);
    assert!(reads_stream(&stream), "{name}");
    if gives_stream(&stream) {
      given.push(name);
    } else {
      is_of_a_later_version(&stream);
    }
  }
  // The size that the OBU states shows this version's parser one place to stop.
  assert!(given.len() < 3, "{given:?}");
}
