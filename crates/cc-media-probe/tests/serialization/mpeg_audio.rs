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

//! MPEG audio and AAC details, JSON guide and `consistency-check.md` section 8.3.

use cc_media_probe::details::CodecDetails;
use serde_json::{Value, json};

use crate::fixtures::with;
use crate::given::Verdict::{Later, Malformed};
use crate::given::{gives_stream, verdict, verdict_of};
use crate::stream_records::{codec_header, reads_stream};

fn partial() -> Value {
  json!({"state": "partially_parsed_by_design"})
}

fn complete() -> Value {
  json!({"state": "parsed"})
}

fn malformed() -> Value {
  json!({"state":"malformed","reason":{"kind":"damaged_structure"}})
}

fn truncated() -> Value {
  json!({"state":"partially_parsed_for_lack_of_bytes","reason":{"kind":"truncated_input"}})
}

fn configuration() -> Value {
  json!({
    "audio_object_type": "2", "sampling_frequency_index": 4, "channel_configuration": 2, "core_channel_count": 2,
    "frame_length_flag": false, "depends_on_core_coder": false, "extension_flag": false,
    "implicit_extension_possible": true
  })
}

fn round_trip(stream: &Value) {
  assert!(gives_stream(stream), "{stream}");
  let details = &stream["codec_details"];
  let read: CodecDetails = serde_json::from_value(details.clone()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), *details);
}

#[test]
fn the_object_type_selects_the_codec_and_the_detail_variant() {
  let fields = json!({"audio_object_type": "32", "sampling_frequency_index": 15, "sampling_frequency": 44100,
                      "channel_configuration": 1});
  round_trip(&codec_header("mpeg_audio", &partial(), &fields));
  round_trip(&codec_header("mpeg_audio", &complete(), &fields));
  for (field, wrong, refused) in [
    ("audio_object_type", json!("35"), Later),
    ("audio_object_type", json!("2"), Later),
    ("sampling_frequency_index", json!(5), Later),
    ("sampling_frequency", json!(16_777_216), Malformed),
    ("version", json!(3), Later),
  ] {
    let stream = codec_header("mpeg_audio", &partial(), &with(fields.clone(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
  let mut stream = codec_header("audio_specific_configuration", &partial(), &fields);
  stream["codec"]["codec"] = json!("unknown");
  assert!(!gives_stream(&stream));
  stream["codec_details"]["audio_object_type"] = json!("95");
  round_trip(&stream);
  stream["codec"]["codec"] = json!("aac");
  assert!(!reads_stream(&stream));
  stream["codec"]["codec"] = json!("unknown");
  for object in [json!(95), json!("095"), json!("31"), json!("96")] {
    stream["codec_details"]["audio_object_type"] = object;
    assert!(!reads_stream(&stream));
  }
  // An object type of AAC's is for the kind of its codec.
  stream["codec_details"]["audio_object_type"] = json!("39");
  assert!(!gives_stream(&stream));
}

#[test]
fn an_implicit_extension_is_distinct_from_explicit_absence() {
  let fields = configuration();
  round_trip(&codec_header("aac", &partial(), &fields));
  round_trip(&codec_header("aac", &complete(), &fields));
  for (field, wrong, refused) in [
    ("audio_object_type", json!(2), Malformed),
    ("audio_object_type", json!("02"), Malformed),
    ("audio_object_type", json!("32"), Later),
    ("core_channel_count", json!(1), Later),
    ("implicit_extension_possible", json!(false), Later),
    ("core_coder_delay", json!(0), Later),
    ("mpeg_version", json!(0), Later),
    ("extension_flag_3", json!(false), Later),
    ("sampling_frequency_index", json!(15), Later),
  ] {
    let stream = codec_header("aac", &partial(), &with(fields.clone(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
  let mut explicit = fields;
  explicit["extension_identifier"] = json!("695");
  explicit["extension_audio_object_type"] = json!("5");
  explicit["spectral_band_replication"] = json!(false);
  explicit["implicit_extension_possible"] = json!(false);
  round_trip(&codec_header("aac", &complete(), &explicit));
  for (field, wrong, refused) in [
    ("extension_identifier", json!(695), Malformed),
    ("extension_identifier", json!("696"), Later),
    ("extension_audio_object_type", json!(5), Malformed),
    ("extension_sampling_frequency_index", json!(4), Later),
    ("spectral_band_replication", json!(true), Later),
  ] {
    let stream = codec_header("aac", &complete(), &with(explicit.clone(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
}

#[test]
fn hierarchical_stereo_requires_its_core_and_both_flags() {
  let mut fields = configuration();
  fields["audio_object_type"] = json!("29");
  fields["channel_configuration"] = json!(1);
  fields["core_channel_count"] = json!(1);
  fields["extension_sampling_frequency_index"] = json!(1);
  fields["core_audio_object_type"] = json!("2");
  fields["spectral_band_replication"] = json!(true);
  fields["parametric_stereo"] = json!(true);
  fields["implicit_extension_possible"] = json!(false);
  round_trip(&codec_header("aac", &complete(), &fields));
  for name in [
    "core_audio_object_type",
    "parametric_stereo",
    "spectral_band_replication",
    "extension_sampling_frequency_index",
  ] {
    let mut broken = fields.clone();
    broken.as_object_mut().unwrap().remove(name);
    assert!(!gives_stream(&codec_header("aac", &complete(), &broken)), "{name}");
  }
}

#[test]
fn adts_protection_and_block_count_determine_the_last_header_word() {
  let fields = json!({
    "mpeg_version":0, "layer":0, "protection_absent":false, "profile_object_type":"1",
    "sampling_frequency_index":4, "private_bit":false, "channel_configuration":2, "core_channel_count":2,
    "original_copy":false, "home":false, "copyright_identification_bit":false, "copyright_identification_start":false,
    "frame_length":20, "buffer_fullness":2047, "raw_data_blocks_minus_one":1,
    "second_block_position":4, "crc_check":42, "implicit_extension_possible":true
  });
  round_trip(&codec_header("aac", &partial(), &fields));
  for (field, wrong, refused) in [
    ("frame_length", json!(14), Later),
    ("protection_absent", json!(true), Later),
    ("profile_object_type", json!(1), Malformed),
    ("buffer_fullness", json!(2048), Malformed),
    ("third_block_position", json!(6), Later),
    ("raw_data_blocks_minus_one", json!(2), Later),
    ("extension_flag", json!(false), Later),
  ] {
    let stream = codec_header("aac", &partial(), &with(fields.clone(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
  round_trip(&codec_header("aac", &complete(), &fields));
  assert!(!gives_stream(&codec_header("aac", &truncated(), &fields)));
  assert!(!gives_stream(&codec_header("aac", &malformed(), &fields)));
  for (field, value) in [
    ("layer", 1),
    ("sampling_frequency_index", 15),
    ("second_block_position", 0),
    ("second_block_position", 8),
  ] {
    let forbidden = with(fields.clone(), field, json!(value));
    round_trip(&codec_header("aac", &malformed(), &forbidden));
    round_trip(&codec_header("aac", &partial(), &forbidden));
  }
  let reserved = with(fields.clone(), "sampling_frequency_index", json!(13));
  round_trip(&codec_header("aac", &malformed(), &reserved));
  round_trip(&codec_header("aac", &partial(), &reserved));
  assert!(!gives_stream(&codec_header("aac", &truncated(), &reserved)));
  let mut mpeg_two = with(fields.clone(), "mpeg_version", json!(1));
  mpeg_two["sampling_frequency_index"] = json!(12);
  round_trip(&codec_header("aac", &malformed(), &mpeg_two));
  mpeg_two["mpeg_version"] = json!(0);
  assert!(!gives_stream(&codec_header("aac", &malformed(), &mpeg_two)));
  let mut unprotected = fields.clone();
  for name in ["second_block_position", "crc_check"] {
    unprotected.as_object_mut().unwrap().remove(name);
  }
  unprotected["protection_absent"] = json!(true);
  round_trip(&codec_header("aac", &complete(), &unprotected));
  assert!(!gives_stream(&codec_header("aac", &truncated(), &unprotected)));
  assert!(!gives_stream(&codec_header("aac", &malformed(), &unprotected)));
  unprotected["channel_configuration"] = json!(0);
  unprotected.as_object_mut().unwrap().remove("core_channel_count");
  round_trip(&codec_header("aac", &partial(), &unprotected));
  unprotected
    .as_object_mut()
    .unwrap()
    .remove("implicit_extension_possible");
  assert!(!gives_stream(&codec_header("aac", &truncated(), &unprotected)));
  let mut short = fields;
  short.as_object_mut().unwrap().remove("implicit_extension_possible");
  let cut = truncated();
  assert!(!gives_stream(&codec_header("aac", &cut, &short)));
  for field in ["second_block_position", "crc_check"] {
    short.as_object_mut().unwrap().remove(field);
  }
  short["frame_length"] = json!(14);
  assert!(gives_stream(&codec_header("aac", &malformed(), &short)));
  assert!(!gives_stream(&codec_header("aac", &cut, &short)));
  short["frame_length"] = json!(20);
  assert!(gives_stream(&codec_header("aac", &cut, &short)));
}

#[test]
fn frame_properties_agree_with_the_indices_and_padding() {
  let frame = json!({
    "version":3,"layer":1,"protection_absent":true,"bit_rate_index":9,"frame_bit_rate":128_000,
    "sampling_rate_index":0,"padding":false,"private_bit":false,"channel_mode":0,"mode_extension":0,
    "copyright":false,"original":true,"emphasis":0,"samples_per_frame":1152,"frame_length":417
  });
  round_trip(&codec_header("mpeg_audio", &complete(), &frame));
  assert!(!gives_stream(&codec_header("mpeg_audio", &truncated(), &frame)));
  assert!(!gives_stream(&codec_header("mpeg_audio", &malformed(), &frame)));
  round_trip(&codec_header("mpeg_audio", &malformed(), &json!({})));
  let reserved = with(frame.clone(), "emphasis", json!(2));
  round_trip(&codec_header("mpeg_audio", &malformed(), &reserved));
  round_trip(&codec_header("mpeg_audio", &complete(), &reserved));
  assert!(!gives_stream(&codec_header("mpeg_audio", &truncated(), &reserved)));
  let mut free = with(frame.clone(), "bit_rate_index", json!(0));
  for name in ["frame_bit_rate", "frame_length"] {
    free.as_object_mut().unwrap().remove(name);
  }
  round_trip(&codec_header("mpeg_audio", &complete(), &free));
  assert!(!gives_stream(&codec_header("mpeg_audio", &malformed(), &free)));
  let mut pair = with(free.clone(), "layer", json!(2));
  pair["bit_rate_index"] = json!(1);
  for forbidden in [pair, with(free, "bit_rate_index", json!(15))] {
    round_trip(&codec_header("mpeg_audio", &malformed(), &forbidden));
    round_trip(&codec_header("mpeg_audio", &complete(), &forbidden));
  }
  for (field, wrong, refused) in [
    ("frame_bit_rate", json!(128), Later),
    ("frame_length", json!(418), Later),
    ("padding", json!(true), Later),
    ("samples_per_frame", json!(576), Later),
    ("emphasis", json!(4), Malformed),
    ("bit_rate_index", json!(0), Later),
    ("channel_configuration", json!(2), Later),
  ] {
    let stream = codec_header("mpeg_audio", &complete(), &with(frame.clone(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
}

#[test]
fn a_new_writer_can_finish_deferred_syntax_without_changing_known_fields() {
  let mut fields = configuration();
  fields["channel_configuration"] = json!(0);
  fields.as_object_mut().unwrap().remove("core_channel_count");
  fields["program_configuration"] = json!({"future_count": 2});
  assert!(gives_stream(&codec_header("aac", &complete(), &fields)));
  fields["core_channel_count"] = json!(2);
  assert!(!gives_stream(&codec_header("aac", &complete(), &fields)));
  let unknown = json!({"audio_object_type":"95","sampling_frequency_index":3,"channel_configuration":1});
  let mut header = codec_header("audio_specific_configuration", &complete(), &unknown);
  header["codec"]["codec"] = json!("unknown");
  round_trip(&header);
  header["codec_details"]
    .as_object_mut()
    .unwrap()
    .remove("channel_configuration");
  assert!(!gives_stream(&header));
}

#[test]
fn finishing_a_program_configuration_requires_the_selected_extension_flag() {
  let mut fields = configuration();
  fields["channel_configuration"] = json!(0);
  fields.as_object_mut().unwrap().remove("core_channel_count");
  fields["extension_flag"] = json!(true);
  round_trip(&codec_header("aac", &partial(), &fields));
  assert!(!gives_stream(&codec_header("aac", &complete(), &fields)));
  fields["extension_flag_3"] = json!(false);
  round_trip(&codec_header("aac", &complete(), &fields));
  fields["extension_flag"] = json!(false);
  assert!(!gives_stream(&codec_header("aac", &complete(), &fields)));
}

#[test]
fn a_new_writer_can_read_extensions_after_a_program_configuration() {
  let mut fields = configuration();
  fields["channel_configuration"] = json!(0);
  fields.as_object_mut().unwrap().remove("core_channel_count");
  assert!(gives_stream(&codec_header("aac", &truncated(), &fields)));
  fields["extension_identifier"] = json!("695");
  fields["extension_audio_object_type"] = json!("5");
  fields["spectral_band_replication"] = json!(true);
  fields["extension_sampling_frequency_index"] = json!(3);
  round_trip(&codec_header("aac", &complete(), &fields));
  fields["parametric_stereo"] = json!(true);
  fields["implicit_extension_possible"] = json!(false);
  round_trip(&codec_header("aac", &complete(), &fields));
  fields["program_configuration"] = json!({"future_count": 1});
  assert!(gives_stream(&codec_header("aac", &complete(), &fields)));
  fields["extension_flag"] = json!(true);
  assert!(!gives_stream(&codec_header("aac", &complete(), &fields)));
  fields["extension_flag_3"] = json!(false);
  assert!(gives_stream(&codec_header("aac", &complete(), &fields)));
  for (field, wrong, refused) in [
    ("extension_flag", json!(false), Later),
    ("extension_flag_3", json!(true), Later),
    ("extension_sampling_frequency_index", json!(16), Malformed),
    ("extension_identifier", json!("696"), Later),
    ("spectral_band_replication", json!(false), Later),
  ] {
    let stream = codec_header("aac", &complete(), &with(fields.clone(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
}

#[test]
fn unfinished_configurations_keep_the_unknown_identity_without_claiming_fields() {
  let missing = json!({"state":"not_found_within_budget","reason":{"kind":"truncated_input"}});
  let mut header = codec_header("audio_specific_configuration", &missing, &json!({}));
  header["codec"]["codec"] = json!("unknown");
  round_trip(&header);
  header["codec_details"]["kind"] = json!("aac");
  assert!(!reads_stream(&header));
  round_trip(&codec_header("aac", &missing, &json!({})));
}

#[test]
fn truncation_requires_a_possible_byte_boundary() {
  let cut = truncated();
  for (kind, fields) in [
    ("aac", json!({"mpeg_version":0})),
    ("aac", json!({"mpeg_version":0,"layer":0})),
    (
      "aac",
      json!({"mpeg_version":0,"layer":0,"protection_absent":true,"profile_object_type":"1"}),
    ),
    ("mpeg_audio", json!({"version":3})),
    ("mpeg_audio", json!({"version":3,"layer":1,"samples_per_frame":1152})),
    ("aac", json!({"audio_object_type":"2","sampling_frequency_index":4})),
    (
      "aac",
      json!({"audio_object_type":"2","sampling_frequency_index":4,"channel_configuration":1,"core_channel_count":1}),
    ),
    (
      "aac",
      json!({"audio_object_type":"2","sampling_frequency_index":4,"channel_configuration":1,"core_channel_count":1,
      "frame_length_flag":false,"depends_on_core_coder":false}),
    ),
    (
      "aac",
      json!({"audio_object_type":"2","sampling_frequency_index":15,"sampling_frequency":48000}),
    ),
    ("aac", json!({"audio_object_type":"39"})),
    ("mpeg_audio", json!({"audio_object_type":"32"})),
  ] {
    let stream = codec_header(kind, &cut, &fields);
    assert!(!gives_stream(&stream), "{fields}");
    assert_eq!(verdict::<CodecDetails>(&stream["codec_details"]), Later, "{fields}");
  }
  for (kind, fields) in [
    ("aac", json!({"mpeg_version":0,"layer":0,"protection_absent":true})),
    (
      "mpeg_audio",
      json!({"version":3,"layer":1,"protection_absent":true,"samples_per_frame":1152}),
    ),
    ("aac", json!({"audio_object_type":"2"})),
    ("aac", json!({"audio_object_type":"39","sampling_frequency_index":4})),
    (
      "mpeg_audio",
      json!({"audio_object_type":"34","sampling_frequency_index":4}),
    ),
    ("aac", json!({"audio_object_type":"2","sampling_frequency_index":15})),
    (
      "aac",
      json!({"audio_object_type":"2","sampling_frequency_index":4,"channel_configuration":1,"core_channel_count":1,
      "frame_length_flag":false,"depends_on_core_coder":true}),
    ),
  ] {
    round_trip(&codec_header(kind, &cut, &fields));
  }
}
