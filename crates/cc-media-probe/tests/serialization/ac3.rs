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

//! AC-3 and E-AC-3 details, JSON guide and `consistency-check.md` section 8.4.

use cc_media_probe::details::CodecDetails;
use serde_json::{Value, json};

use crate::fixtures::with;
use crate::given::Verdict::{Later, Malformed};
use crate::given::{gives_stream, verdict_of};
use crate::stream_records::{codec_header, reads_stream};

pub(crate) fn parsed() -> Value {
  json!({"state": "parsed"})
}

pub(crate) fn truncated() -> Value {
  json!({"state":"partially_parsed_for_lack_of_bytes","reason":{"kind":"truncated_input"}})
}

pub(crate) fn unsupported() -> Value {
  json!({"state": "identified", "identification": "unsupported_version"})
}

/// Checks that a probe of this version gives `stream`, whose details come back as they were.
pub(crate) fn round_trip(stream: &Value) {
  assert!(gives_stream(stream), "{stream}");
  let details = &stream["codec_details"];
  let read: CodecDetails = serde_json::from_value(details.clone()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), *details);
}

pub(crate) fn syncframe() -> Value {
  json!({
    "sample_rate_code": 0, "frame_size_code": 8, "frame_length": 256, "bit_stream_identification": 8,
    "bit_stream_mode": 0, "audio_coding_mode": 2, "low_frequency_effects": false, "dialogue_normalization": 31
  })
}

#[test]
fn ac3_details_follow_the_syncframe_or_the_specific_box() {
  round_trip(&codec_header("ac3", &parsed(), &syncframe()));
  for (field, wrong, refused) in [
    ("frame_length", json!(258), Later),
    ("bit_stream_identification", json!(12), Later),
    ("second_dialogue_normalization", json!(31), Later),
    ("bit_rate_code", json!(1), Later),
    ("bit_stream_mode", json!(8), Malformed),
  ] {
    let stream = codec_header("ac3", &parsed(), &with(syncframe(), field, wrong));
    assert_eq!(verdict_of(&stream), refused, "{field}");
  }
  // The 1+1 mode needs its second dialogue normalization before the header is whole.
  let dual = with(syncframe(), "audio_coding_mode", json!(0));
  assert!(!gives_stream(&codec_header("ac3", &parsed(), &dual)));
  round_trip(&codec_header("ac3", &truncated(), &dual));
  round_trip(&codec_header(
    "ac3",
    &parsed(),
    &with(dual, "second_dialogue_normalization", json!(20)),
  ));
  // The fields before `bsid` come with it.
  assert!(!gives_stream(&codec_header(
    "ac3",
    &truncated(),
    &json!({"sample_rate_code": 0, "frame_size_code": 8})
  )));
  let configuration = json!({
    "sample_rate_code": 0, "bit_stream_identification": 8, "bit_stream_mode": 0, "audio_coding_mode": 7,
    "low_frequency_effects": true, "bit_rate_code": 15, "reserved": 0
  });
  round_trip(&codec_header("ac3", &parsed(), &configuration));
  // The reserved bits keep their stored value, within their five bits, and share the last byte with `bit_rate_code`;
  // a syncframe has none.
  round_trip(&codec_header(
    "ac3",
    &parsed(),
    &with(configuration.clone(), "reserved", json!(31)),
  ));
  let mut cut = configuration.clone();
  cut.as_object_mut().unwrap().remove("reserved");
  for state in [parsed(), truncated()] {
    assert!(!gives_stream(&codec_header("ac3", &state, &cut)));
  }
  assert!(!reads_stream(&codec_header(
    "ac3",
    &parsed(),
    &with(configuration.clone(), "reserved", json!(32))
  )));
  assert!(!gives_stream(&codec_header(
    "ac3",
    &parsed(),
    &with(syncframe(), "reserved", json!(0))
  )));
  round_trip(&codec_header(
    "ac3",
    &truncated(),
    &json!({"sample_rate_code": 0, "bit_stream_identification": 8}),
  ));
  round_trip(&codec_header(
    "ac3",
    &unsupported(),
    &json!({"sample_rate_code": 0, "bit_stream_identification": 11}),
  ));
  round_trip(&codec_header(
    "ac3",
    &unsupported(),
    &json!({"bit_stream_identification": 17}),
  ));
  assert!(!gives_stream(&codec_header("ac3", &unsupported(), &syncframe())));
}

pub(super) fn independent() -> Value {
  json!({
    "stream_type": 0, "substream_identifier": "0", "frame_size": 15, "sample_rate_code": 0, "block_count_code": 3,
    "audio_coding_mode": 7, "low_frequency_effects": true, "bit_stream_identification": 16,
    "dialogue_normalization": 24, "bit_stream_mode": 0
  })
}

pub(crate) fn dependent(identifier: u8) -> Value {
  json!({
    "stream_type": 1, "substream_identifier": identifier.to_string(), "frame_size": 15, "sample_rate_code": 0,
    "block_count_code": 3, "audio_coding_mode": 2, "low_frequency_effects": false, "bit_stream_identification": 16,
    "dialogue_normalization": 24, "channel_map": 512
  })
}

#[test]
fn enhanced_ac3_details_hold_program_0_in_stream_order() {
  let program = json!({"substreams": [independent(), dependent(0), dependent(1)]});
  round_trip(&codec_header("enhanced_ac3", &parsed(), &program));
  for (substreams, refused) in [
    (json!([dependent(0)]), Later),
    (json!([independent(), dependent(1)]), Later),
    (
      json!([with(independent(), "channel_map", json!(512)), dependent(0)]),
      Later,
    ),
    (json!([with(independent(), "stream_type", json!(4))]), Malformed),
    (json!([with(independent(), "associated_service", json!(false))]), Later),
    (json!([independent(), independent()]), Later),
  ] {
    let stream = codec_header("enhanced_ac3", &parsed(), &json!({ "substreams": substreams }));
    assert_eq!(verdict_of(&stream), refused, "{stream}");
  }
  let many: Vec<Value> = std::iter::once(independent()).chain((0..9).map(dependent)).collect();
  assert!(!reads_stream(&codec_header(
    "enhanced_ac3",
    &parsed(),
    &json!({ "substreams": many })
  )));
  // An AC-3 syncframe as independent substream 0, and a cut dependent substream after it.
  let ac3 = json!({
    "frame_size_code": 8, "sample_rate_code": 0, "bit_stream_identification": 8,
    "bit_stream_mode": 0, "audio_coding_mode": 2, "low_frequency_effects": false, "dialogue_normalization": 31
  });
  round_trip(&codec_header("enhanced_ac3", &parsed(), &json!({"substreams": [ac3]})));
  let cut = json!({"substreams": [independent(), {"stream_type": 1, "substream_identifier": "0", "frame_size": 15,
    "sample_rate_code": 0, "block_count_code": 3, "audio_coding_mode": 2, "low_frequency_effects": false,
    "bit_stream_identification": 16}]});
  round_trip(&codec_header("enhanced_ac3", &truncated(), &cut));
  round_trip(&codec_header(
    "enhanced_ac3",
    &unsupported(),
    &json!({"substreams": [{"bit_stream_identification": 17}]}),
  ));
}

#[test]
fn the_enhanced_specific_box_has_an_entry_for_each_independent_substream() {
  let entry = json!({
    "sample_rate_code": 0, "bit_stream_identification": 16, "first_reserved": 0, "associated_service": false,
    "bit_stream_mode": 0, "audio_coding_mode": 7, "low_frequency_effects": true, "second_reserved": 0,
    "dependent_substreams": 1, "channel_locations": 2
  });
  let configuration = json!({"data_rate": 768, "independent_substreams": 0, "substreams": [entry]});
  round_trip(&codec_header("enhanced_ac3", &parsed(), &configuration));
  let unlocated = with(entry.clone(), "dependent_substreams", json!(0));
  let sized = with(entry.clone(), "frame_size", json!(15));
  for (field, wrong, refused) in [
    ("independent_substreams", json!(1), Later),
    ("substreams", json!([unlocated]), Later),
    ("substreams", json!([entry.clone(), entry.clone()]), Later),
    ("substreams", json!([sized]), Later),
    ("data_rate", json!(8192), Malformed),
  ] {
    let wrong = with(configuration.clone(), field, wrong);
    let stream = codec_header("enhanced_ac3", &parsed(), &wrong);
    assert_eq!(verdict_of(&stream), refused, "{wrong}");
  }
  // A box cut before its first entry writes its empty list, which every reader requires, as the review of revision 183
  // found it left out (`json-output.md` section 5.2).
  let cut = json!({"data_rate": 768, "independent_substreams": 0, "substreams": []});
  round_trip(&codec_header("enhanced_ac3", &truncated(), &cut));
  let mut unlisted = cut.clone();
  unlisted.as_object_mut().unwrap().remove("substreams");
  assert!(!reads_stream(&codec_header("enhanced_ac3", &truncated(), &unlisted)));
  let future = json!({"data_rate": 768, "independent_substreams": 0,
                      "substreams": [{"sample_rate_code": 0, "bit_stream_identification": 17}]});
  round_trip(&codec_header("enhanced_ac3", &unsupported(), &future));
}

#[test]
fn a_substream_identifier_is_a_decimal_string() {
  // R24, as the review of revision 180 asked: an identity is a string at every coded width, in canonical decimal.
  let program = |identifier: Value| json!({"substreams": [with(independent(), "substream_identifier", identifier)]});
  round_trip(&codec_header("enhanced_ac3", &parsed(), &program(json!("0"))));
  for wrong in [json!(0), json!("00"), json!("+0"), json!("8")] {
    assert!(
      !reads_stream(&codec_header("enhanced_ac3", &parsed(), &program(wrong.clone()))),
      "{wrong}"
    );
  }
}

#[test]
fn a_substream_record_holds_its_widths_alone_as_in_its_details() {
  use cc_media_probe::details::EnhancedAc3Substream;
  let entry = json!({
    "sample_rate_code": 0, "bit_stream_identification": 16, "first_reserved": 0, "associated_service": false,
    "bit_stream_mode": 0, "audio_coding_mode": 7, "low_frequency_effects": true, "second_reserved": 0,
    "dependent_substreams": 0
  });
  let alone = |record: &Value| serde_json::from_value::<EnhancedAc3Substream>(record.clone());
  for record in [
    entry.clone(),
    independent(),
    dependent(0),
    json!({"bit_stream_identification": 17}),
  ] {
    let read = alone(&record).unwrap_or_else(|error| panic!("{record}: {error}"));
    assert_eq!(serde_json::to_value(read).unwrap(), record);
  }
  // The reader answers for a record alone as it does inside the details (the review of revision 180), which hold it to
  // its widths, while the check holds the details to the order of its fields (the review of plan revision 361).
  for (wrong, refused) in [
    (with(entry.clone(), "channel_locations", json!(2)), Later),
    (with(independent(), "associated_service", json!(false)), Later),
    (with(independent(), "stream_type", json!(3)), Later),
    (with(independent(), "channel_map", json!(512)), Later),
    (with(entry.clone(), "frame_size", json!(15)), Later),
    (json!({}), Later),
    (json!({"bit_stream_mode": 0}), Later),
    (json!({"sample_rate_code": 0}), Later),
    (
      json!({"sample_rate_code": 0, "bit_stream_identification": 16, "associated_service": false}),
      Later,
    ),
    (
      json!({"sample_rate_code": 0, "bit_stream_identification": 16, "frame_size_code": 8}),
      Later,
    ),
    (with(independent(), "first_reserved", json!(2)), Malformed),
  ] {
    assert_eq!(alone(&wrong).is_ok(), refused == Later, "{wrong}");
    let inside = codec_header("enhanced_ac3", &parsed(), &json!({ "substreams": [wrong] }));
    assert_eq!(verdict_of(&inside), refused, "{inside}");
  }
}

#[test]
fn a_syncframe_holds_its_header_within_its_declared_size() {
  let program = |substream: Value| json!({ "substreams": [substream] });
  let header = |state: &Value, size: u16| {
    codec_header(
      "enhanced_ac3",
      state,
      &program(with(independent(), "frame_size", json!(size))),
    )
  };
  // Its fields through `bsid` take 6 bytes, with `dialnorm` 7: a syncframe of 2, 4 or 6 bytes ends malformed there.
  let start = json!({
    "stream_type": 0, "substream_identifier": "0", "sample_rate_code": 0, "block_count_code": 3, "audio_coding_mode": 7,
    "low_frequency_effects": true, "bit_stream_identification": 16
  });
  let malformed = json!({"state": "malformed", "reason": {"kind": "damaged_structure"}});
  for size in [0_u16, 1, 2] {
    assert!(!gives_stream(&header(&parsed(), size)), "{size}");
    let cut = program(with(start.clone(), "frame_size", json!(size)));
    round_trip(&codec_header("enhanced_ac3", &malformed, &cut));
    assert!(
      !gives_stream(&codec_header("enhanced_ac3", &truncated(), &cut)),
      "{size}"
    );
  }
  round_trip(&codec_header(
    "enhanced_ac3",
    &truncated(),
    &program(with(start, "frame_size", json!(3))),
  ));
  // A whole 3/2 header with informational metadata takes 63 bits, which 8 bytes hold; a 2/0 one takes 65, with
  // `dsurmod` and `dheadphonmod`, so 8 bytes hold only a cut one.
  round_trip(&header(&parsed(), 3));
  let stereo = |state: &Value, size: u16| {
    let substream = with(
      with(independent(), "audio_coding_mode", json!(2)),
      "low_frequency_effects",
      json!(false),
    );
    codec_header(
      "enhanced_ac3",
      state,
      &program(with(substream, "frame_size", json!(size))),
    )
  };
  round_trip(&stereo(&parsed(), 4));
  assert!(!gives_stream(&stereo(&parsed(), 3)));
  round_trip(&stereo(&truncated(), 3));
  // A channel map runs past a syncframe of 8 bytes in the 1+1 mode.
  let dual = with(
    with(dependent(0), "audio_coding_mode", json!(0)),
    "second_dialogue_normalization",
    json!(20),
  );
  let unit = |size: u16| json!({"substreams": [independent(), with(dual.clone(), "frame_size", json!(size))]});
  round_trip(&codec_header("enhanced_ac3", &parsed(), &unit(5)));
  assert!(!gives_stream(&codec_header("enhanced_ac3", &malformed, &unit(3))));
  // A dependent substream after a 2/0 one too long for its size, which no walk reads whole.
  let first = with(
    with(independent(), "audio_coding_mode", json!(2)),
    "low_frequency_effects",
    json!(false),
  );
  for (size, reads) in [(3, false), (4, true)] {
    let after = json!({"substreams": [with(first.clone(), "frame_size", json!(size)), dependent(0)]});
    assert_eq!(
      gives_stream(&codec_header("enhanced_ac3", &parsed(), &after)),
      reads,
      "{size}"
    );
  }
}

#[test]
fn an_ac3_syncframe_without_a_length_breaks_the_walk() {
  // The review of revision 181 read an AC-3 syncframe of the reserved `fscod` or of a `frmsizecod` past table 4.13 as
  // a parsed independent substream 0, even with a dependent substream after it, which no walk reaches: its header
  // ends malformed once read whole, and a cut one keeps its shape. The review of revision 182 cut the bit stream
  // information after `dialnorm`, which the reader passes over, and found the fields kept refused.
  let malformed = json!({"state": "malformed", "reason": {"kind": "damaged_structure"}});
  let ac3 = json!({
    "frame_size_code": 8, "sample_rate_code": 0, "bit_stream_identification": 8,
    "bit_stream_mode": 0, "audio_coding_mode": 2, "low_frequency_effects": false, "dialogue_normalization": 31
  });
  for (field, value) in [("frame_size_code", json!(63)), ("sample_rate_code", json!(3))] {
    let unknown = with(ac3.clone(), field, value);
    let alone = json!({ "substreams": [unknown.clone()] });
    assert!(
      !gives_stream(&codec_header("enhanced_ac3", &parsed(), &alone)),
      "{field}"
    );
    round_trip(&codec_header("enhanced_ac3", &malformed, &alone));
    round_trip(&codec_header("enhanced_ac3", &truncated(), &alone));
    for state in [parsed(), malformed.clone(), truncated()] {
      let after = json!({ "substreams": [unknown.clone(), dependent(0)] });
      assert!(
        !gives_stream(&codec_header("enhanced_ac3", &state, &after)),
        "{field} {state}"
      );
    }
    let mut cut = unknown.clone();
    cut.as_object_mut().unwrap().remove("dialogue_normalization");
    round_trip(&codec_header(
      "enhanced_ac3",
      &truncated(),
      &json!({ "substreams": [cut] }),
    ));
  }
}
