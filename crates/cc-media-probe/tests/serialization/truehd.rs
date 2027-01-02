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

//! TrueHD details, JSON guide and `consistency-check.md` section 8.5: the major sync's fields or the MLP specific
//! box's, each cut at a byte that the parser can stop at, and the 16-channel fields only where `substream_info` marks
//! their presentation.

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::fixtures::{with, without};
use crate::given::gives_stream;
use crate::stream_records::{codec_header, reads_stream};

fn format_information() -> Value {
  json!({
    "sample_rate_code": 0, "six_channel_multichannel_type": 0, "eight_channel_multichannel_type": 0,
    "two_channel_presentation_modifier": 0, "six_channel_presentation_modifier": 0,
    "six_channel_presentation_assignment": 15, "eight_channel_presentation_modifier": 0,
    "eight_channel_presentation_assignment": 79
  })
}

fn major() -> Value {
  let mut fields = format_information();
  for (name, value) in [
    ("flags", json!(0)),
    ("variable_rate", json!(true)),
    ("peak_data_rate", json!(3199)),
    ("substream_count", json!(3)),
    ("extended_substream_information", json!(0)),
    ("substream_information", json!(124)),
  ] {
    fields = with(fields, name, value);
  }
  fields
}

fn sixteen_channel() -> Value {
  let mut fields = with(major(), "substream_information", json!(252));
  for (name, value) in [
    ("sixteen_channel_count_minus_one", json!(15)),
    ("dynamic_objects_only", json!(false)),
    ("sixteen_channel_content_description", json!(5)),
    ("low_frequency_effects_only", json!(false)),
    ("sixteen_channel_assignment", json!(63)),
    ("sixteen_channel_dynamic_object_count_minus_one", json!(5)),
  ] {
    fields = with(fields, name, value);
  }
  fields
}

/// Whether the reader takes these details beside that header state.
fn reads(state: &Value, fields: &Value) -> bool {
  reads_stream(&codec_header("truehd", state, fields))
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(state: &Value, fields: &Value) -> bool {
  gives_stream(&codec_header("truehd", state, fields))
}

#[test]
fn truehd_details_follow_the_major_synchronization() {
  round_trip(&codec_header("truehd", &parsed(), &major()));
  for (field, wrong) in [
    ("sample_rate_code", json!(16)),
    ("eight_channel_multichannel_type", json!(2)),
    ("eight_channel_presentation_assignment", json!(8192)),
    ("peak_data_rate", json!(32768)),
    ("substream_count", json!(16)),
    ("extended_substream_information", json!(4)),
  ] {
    assert!(!reads(&parsed(), &with(major(), field, wrong)), "{field}");
  }
  // A cut keeps whole fields up to a byte that the parser stops at: `substream_info` ends the major sync's fields.
  let cut = without(major(), "substream_information");
  assert!(!gives(&parsed(), &cut));
  round_trip(&codec_header("truehd", &truncated(), &cut));
  round_trip(&codec_header(
    "truehd",
    &truncated(),
    &json!({"sample_rate_code": 0, "six_channel_multichannel_type": 0, "eight_channel_multichannel_type": 0}),
  ));
  // The first three fields share their byte, so none stands without the others; a field after a gap never stands.
  assert!(!gives(&truncated(), &json!({"sample_rate_code": 0})));
  assert!(!gives(&truncated(), &without(major(), "flags")));
}

#[test]
fn truehd_details_follow_the_specific_box() {
  let configuration = with(format_information(), "peak_data_rate", json!(3199));
  round_trip(&codec_header("truehd", &parsed(), &configuration));
  assert!(!gives(&parsed(), &format_information()));
  round_trip(&codec_header("truehd", &truncated(), &format_information()));
  // The box has no field of the major sync after `format_info`.
  assert!(!gives(
    &parsed(),
    &with(configuration.clone(), "variable_rate", json!(false))
  ));
  assert!(!gives(
    &parsed(),
    &without(configuration, "eight_channel_presentation_assignment")
  ));
}

#[test]
fn the_sixteen_channel_fields_follow_their_presentation_and_branch() {
  round_trip(&codec_header("truehd", &parsed(), &sixteen_channel()));
  // A 16-channel presentation whose channel meaning is absent stands as parsed, with the warning of its stream.
  round_trip(&codec_header(
    "truehd",
    &parsed(),
    &with(major(), "substream_information", json!(252)),
  ));
  // No 16-channel field without the presentation.
  assert!(!gives(
    &parsed(),
    &with(sixteen_channel(), "substream_information", json!(124))
  ));
  // The object count after the feeds needs a later byte, so its absence is a cut; the count and `dyn_object_only`
  // share a byte.
  let objects = without(sixteen_channel(), "sixteen_channel_dynamic_object_count_minus_one");
  assert!(!gives(&parsed(), &objects));
  round_trip(&codec_header("truehd", &truncated(), &objects));
  assert!(!gives(&truncated(), &without(objects, "dynamic_objects_only")));
  // Objects alone have `lfe_present` and no content description.
  let only = json!({"dynamic_objects_only": true, "low_frequency_effects_present": false});
  let mut alone = without(sixteen_channel(), "sixteen_channel_content_description");
  for name in [
    "low_frequency_effects_only",
    "sixteen_channel_assignment",
    "sixteen_channel_dynamic_object_count_minus_one",
  ] {
    alone = without(alone, name);
  }
  for (name, value) in only.as_object().unwrap() {
    alone = with(alone, name, value.clone());
  }
  round_trip(&codec_header("truehd", &parsed(), &alone));
  assert!(!gives(
    &parsed(),
    &with(alone, "sixteen_channel_content_description", json!(1))
  ));
  // An `lfe_only` channel has no assignment.
  let lfe = with(sixteen_channel(), "low_frequency_effects_only", json!(true));
  assert!(!gives(&parsed(), &lfe));
  round_trip(&codec_header(
    "truehd",
    &parsed(),
    &without(lfe, "sixteen_channel_assignment"),
  ));
}

#[test]
fn a_known_truehd_header_cannot_supply_a_sample_format() {
  let mut stream = codec_header("truehd", &parsed(), &major());
  stream["audio"] = json!({"sample_format": {"encoding":"a_law"}, "sample_format_provenance": "bitstream"});
  assert!(!gives_stream(&stream));
  stream["audio"]["sample_format_provenance"] = json!("declared");
  round_trip(&stream);
}

#[test]
fn immersive_audio_requires_a_carried_presentation_and_the_kinds_that_it_shows() {
  let mut stream = codec_header("truehd", &parsed(), &major());
  stream["audio"] = json!({"immersive": {"kinds": ["objects"]}, "immersive_provenance": "bitstream"});
  assert!(!gives_stream(&stream));
  stream["audio"]["immersive_provenance"] = json!("declared");
  round_trip(&stream);
  let mut stream = codec_header("truehd", &parsed(), &sixteen_channel());
  stream["audio"] = json!({"immersive": {"kinds": ["height_channels","objects"]}, "immersive_provenance": "bitstream"});
  // A signal for substream 3 needs at least four substreams.
  assert!(!gives_stream(&stream));
  stream["codec_details"]["substream_count"] = json!(4);
  round_trip(&stream);
  for kinds in [json!([]), json!(["height_channels"])] {
    stream["audio"]["immersive"]["kinds"] = kinds;
    assert!(!gives_stream(&stream));
  }
  stream["audio"]["immersive"]["kinds"] = json!(["objects", "height_channels"]);
  assert!(!reads_stream(&stream));
  stream["audio"]["immersive"]["kinds"] = json!(["height_channels", "objects", "future_kind"]);
  round_trip(&stream);
  stream["codec_details"]["sixteen_channel_count_minus_one"] = json!(14);
  assert!(!gives_stream(&stream));
}

#[test]
fn a_truehd_presentation_of_dynamic_objects_can_have_only_the_low_frequency_channel() {
  let mut fields = with(major(), "substream_information", json!(252));
  fields["substream_count"] = json!(4);
  fields["sixteen_channel_count_minus_one"] = json!(1);
  fields["dynamic_objects_only"] = json!(true);
  fields["low_frequency_effects_present"] = json!(true);
  let mut stream = codec_header("truehd", &parsed(), &fields);
  stream["audio"] = json!({"immersive": {"kinds": ["objects"]}, "immersive_provenance": "bitstream"});
  round_trip(&stream);
  stream["codec_details"]["sixteen_channel_count_minus_one"] = json!(0);
  assert!(!gives_stream(&stream));
}
