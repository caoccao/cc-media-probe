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

//! DV details, JSON guide and `consistency-check.md` section 8.10.

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::with;
use crate::given::gives_stream;
use crate::stream_records::reads_stream;
use crate::vp::{header, without};

fn partial() -> Value {
  json!({"state": "partially_parsed_by_design"})
}

pub(crate) fn header_block() -> Value {
  json!({
    "sequence_flag": false, "track_application_identifier": "0", "audio_application_identifier": "0",
    "video_application_identifier": "0", "subcode_application_identifier": "0", "audio_transmitting_flag": false,
    "video_transmitting_flag": false, "subcode_transmitting_flag": false
  })
}

pub(crate) fn frame() -> Value {
  let mut members = header_block();
  for (name, value) in [
    ("fifty_field_system", json!(false)),
    ("video_signal_type", json!(0)),
    ("display_mode", json!(0)),
    ("frame_field_flag", json!(true)),
    ("first_field_flag", json!(true)),
    ("frame_change_flag", json!(true)),
    ("interlace_flag", json!(true)),
    ("locked_mode_flag", json!(false)),
    ("audio_frame_size", json!(20)),
    ("channel_mode", json!(0)),
    ("audio_mode", json!(0)),
    ("audio_fifty_field_system", json!(false)),
    ("audio_signal_type", json!(0)),
    ("sampling_frequency", json!(0)),
    ("quantization", json!(0)),
  ] {
    members[name] = value;
  }
  members
}

/// Whether the reader takes these details beside that header state.
fn reads(status: &Value, members: &Value) -> bool {
  reads_stream(&header("dv", status, members))
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(status: &Value, members: &Value) -> bool {
  gives_stream(&header("dv", status, members))
}

#[test]
fn a_frame_reads_whole_and_a_missing_pack_partial() {
  round_trip(&header("dv", &parsed(), &frame()));
  let mut no_audio = frame();
  for name in [
    "locked_mode_flag",
    "audio_frame_size",
    "channel_mode",
    "audio_mode",
    "audio_fifty_field_system",
    "audio_signal_type",
    "sampling_frequency",
    "quantization",
  ] {
    no_audio = without(no_audio, name);
  }
  round_trip(&header("dv", &partial(), &no_audio));
  round_trip(&header("dv", &truncated(), &no_audio));
  assert!(!gives(&partial(), &frame()));
  // A structure's fields come together, after the header block's.
  assert!(!gives(&parsed(), &without(frame(), "quantization")));
  assert!(!gives(&truncated(), &without(frame(), "sequence_flag")));
  for (field, wrong) in [
    ("track_application_identifier", json!("8")),
    ("track_application_identifier", json!(0)),
    ("video_signal_type", json!(32)),
    ("audio_mode", json!(16)),
  ] {
    assert!(!reads(&parsed(), &with(frame(), field, wrong)), "{field}");
  }
}

#[test]
fn a_system_that_this_version_does_not_read_ends_the_fields() {
  let unknown = with(header_block(), "track_application_identifier", json!("7"));
  round_trip(&header("dv", &unsupported(), &unknown));
  assert!(!gives(
    &unsupported(),
    &with(frame(), "track_application_identifier", json!("7"))
  ));
  let smpte = with(
    with(frame(), "track_application_identifier", json!("1")),
    "video_signal_type",
    json!(20),
  );
  assert!(!gives(&unsupported(), &smpte));
  let mut stopped = smpte;
  for name in [
    "locked_mode_flag",
    "audio_frame_size",
    "channel_mode",
    "audio_mode",
    "audio_fifty_field_system",
    "audio_signal_type",
    "sampling_frequency",
    "quantization",
  ] {
    stopped = without(stopped, name);
  }
  // The reader stops at pack 39, so the source control pack's fields, at pack 40, stand beside a later version's reader
  // alone (the review of revision 209).
  assert!(!gives(&unsupported(), &stopped));
  for name in [
    "display_mode",
    "frame_field_flag",
    "first_field_flag",
    "frame_change_flag",
    "interlace_flag",
  ] {
    stopped = without(stopped, name);
  }
  round_trip(&header("dv", &unsupported(), &stopped));
  round_trip(&header("dv", &truncated(), &header_block()));
}

#[test]
fn the_packs_that_a_transmitting_flag_marks_invalid_are_absent() {
  // The review of revision 206: the reader passes over the VAUX blocks' packs where TF2 is set and the audio blocks'
  // where TF1 is, which leaves a frame partial by design.
  let video = [
    "fifty_field_system",
    "video_signal_type",
    "display_mode",
    "frame_field_flag",
    "first_field_flag",
    "frame_change_flag",
    "interlace_flag",
  ];
  let mut no_video = with(frame(), "video_transmitting_flag", json!(true));
  assert!(!gives(&parsed(), &no_video));
  assert!(!gives(&partial(), &no_video));
  for name in video {
    no_video = without(no_video, name);
  }
  round_trip(&header("dv", &partial(), &no_video));
  let audio = with(frame(), "audio_transmitting_flag", json!(true));
  assert!(!gives(&parsed(), &audio));
  assert!(!gives(&partial(), &audio));
  let mut neither = with(header_block(), "audio_transmitting_flag", json!(true));
  neither["video_transmitting_flag"] = json!(true);
  round_trip(&header("dv", &partial(), &neither));
}
