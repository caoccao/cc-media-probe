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

//! AC-4 details, JSON guide and `consistency-check.md` section 8.7: the decoder specific information's header at its
//! fixed places, each presentation, substream group, substream and target record by its own rules and in the order of
//! the syntax, and the lists held to the counts that the records state.

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::dts::malformed;
use crate::fixtures::{with, without};
use crate::given::gives_stream;
use crate::stream_records::{codec_header, reads_stream};

/// Whether the reader takes these details beside that header state.
fn reads(state: &Value, fields: &Value) -> bool {
  reads_stream(&codec_header("ac4", state, fields))
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(state: &Value, fields: &Value) -> bool {
  gives_stream(&codec_header("ac4", state, fields))
}

fn presentation() -> Value {
  json!({
    "version": 1, "size": 18, "configuration": 31, "decoder_compatibility": 1, "identifier_present": false,
    "frame_rate_multiplier": 0, "frame_rate_fraction": 0, "channel_coded": true, "channel_mode": 4,
    "channel_groups": 71, "core_differs": false, "filtered": false, "pre_virtualized": false,
    "bit_rate_present": false, "alternative": false, "dialogue_enhancement": true, "immersive": false,
    "extended_identifier_present": false
  })
}

fn group() -> Value {
  json!({
    "substreams_present": true, "high_sampling_frequency": false, "channel_coded": true, "substream_count": 1,
    "content_classifier": 0, "language_tag": "en"
  })
}

fn substream() -> Value {
  json!({"sampling_frequency_multiplier": 0, "channel_groups": 71})
}

/// The details of the fixture `ac4/specific-box`.
fn specific_box() -> Value {
  json!({
    "dsi_version": 1, "bitstream_version": 2, "sampling_frequency_index": 1, "frame_rate_index": 2,
    "presentation_count": 1, "program_identifier_present": false, "bit_rate_mode": 1, "bit_rate": 256_000,
    "bit_rate_precision": 0, "presentations": [presentation()], "substream_groups": [group()],
    "substreams": [substream()], "targets": []
  })
}

/// The details of the fixture `ac4/version-zero`.
fn version_zero() -> Value {
  json!({
    "dsi_version": 0, "bitstream_version": 0, "sampling_frequency_index": 1, "frame_rate_index": 1,
    "presentation_count": 1,
    "presentations": [{
      "single_substream": true, "configuration": 0, "version": 0, "decoder_compatibility": 0,
      "identifier_present": false, "frame_rate_multiplier": 0, "pre_virtualized": false
    }],
    "substream_groups": [],
    "substreams": [{"channel_mode": 1, "sampling_frequency_multiplier": 0, "content_classifier": 0, "language_tag": "de"}],
    "targets": []
  })
}

#[test]
fn ac4_details_follow_the_decoder_specific_information() {
  round_trip(&codec_header("ac4", &parsed(), &specific_box()));
  round_trip(&codec_header("ac4", &parsed(), &version_zero()));
  for (field, wrong) in [
    ("dsi_version", json!(8)),
    ("frame_rate_index", json!(16)),
    ("presentation_count", json!(512)),
    ("bit_rate_mode", json!(4)),
    ("sampling_frequency_index", json!(2)),
  ] {
    assert!(!reads(&parsed(), &with(specific_box(), field, wrong)), "{field}");
  }
  // The bit rate in `ac4_dsi_v1()` alone, and the program identifier above bitstream version 1 alone.
  assert!(!gives(&parsed(), &with(version_zero(), "bit_rate_mode", json!(0))));
  assert!(!gives(
    &parsed(),
    &without(specific_box(), "program_identifier_present")
  ));
  let older = without(
    with(specific_box(), "bitstream_version", json!(1)),
    "program_identifier_present",
  );
  round_trip(&codec_header("ac4", &parsed(), &older));
  let identified = with(
    with(specific_box(), "program_identifier_present", json!(true)),
    "short_program_identifier",
    json!("4660"),
  );
  assert!(!gives(&parsed(), &identified));
  let unique = with(identified, "program_unique_identifier_present", json!(false));
  round_trip(&codec_header("ac4", &parsed(), &unique));
  let named = with(
    with(unique, "program_unique_identifier_present", json!(true)),
    "program_unique_identifier",
    json!("000102030405060708090a0b0c0d0e0f"),
  );
  round_trip(&codec_header("ac4", &parsed(), &named));
}

#[test]
fn ac4_details_hold_the_lists_to_the_counts_of_their_records() {
  // Every presentation that `n_presentations` counts, every group of a configuration of one, and its substream.
  let two = with(specific_box(), "presentation_count", json!(2));
  assert!(!gives(&parsed(), &two));
  round_trip(&codec_header("ac4", &truncated(), &two));
  assert!(!gives(&parsed(), &with(specific_box(), "presentation_count", json!(0))));
  for (list, wrong) in [
    ("substream_groups", json!([group(), group()])),
    ("substream_groups", json!([])),
    ("substreams", json!([substream(), substream()])),
    ("targets", json!([{"decoder_compatibility": 1, "device_category": 0}])),
  ] {
    assert!(
      !gives(&parsed(), &with(specific_box(), list, wrong.clone())),
      "{list} {wrong}"
    );
    assert!(!gives(&truncated(), &with(specific_box(), list, wrong)), "{list}");
  }
  // A cut in the presentation's group keeps its leading fields alone, and nothing after it.
  let mut cut = with(specific_box(), "substreams", json!([]));
  cut["substream_groups"][0] = without(without(group(), "content_classifier"), "language_tag");
  for name in [
    "pre_virtualized",
    "bit_rate_present",
    "alternative",
    "dialogue_enhancement",
    "immersive",
  ] {
    cut["presentations"][0] = without(cut["presentations"][0].clone(), name);
  }
  cut["presentations"][0] = without(cut["presentations"][0].clone(), "extended_identifier_present");
  assert!(!gives(&parsed(), &cut));
  round_trip(&codec_header("ac4", &truncated(), &cut));
  let stray = with(
    cut,
    "targets",
    json!([{"decoder_compatibility": 1, "device_category": 0}]),
  );
  assert!(!gives(&truncated(), &stray));
  // A header cut before its presentations, at a byte that the next field needs.
  let header = json!({
    "dsi_version": 1, "bitstream_version": 2, "sampling_frequency_index": 1, "frame_rate_index": 2,
    "presentation_count": 1, "presentations": [], "substream_groups": [], "substreams": [], "targets": []
  });
  round_trip(&codec_header("ac4", &truncated(), &header));
  assert!(!gives(&parsed(), &header));
  assert!(!gives(
    &truncated(),
    &with(header, "presentations", json!([presentation()]))
  ));
  // A packet whose box is malformed keeps no field, and an empty record is no record.
  let empty = json!({"presentations": [], "substream_groups": [], "substreams": [], "targets": []});
  round_trip(&codec_header("ac4", &malformed(), &empty));
  let blank = with(specific_box(), "presentations", json!([{}]));
  assert!(!gives(&malformed(), &blank));
}

#[test]
fn ac4_details_keep_a_later_version_alone() {
  let newer = json!({
    "dsi_version": 2, "presentations": [], "substream_groups": [], "substreams": [], "targets": []
  });
  round_trip(&codec_header("ac4", &unsupported(), &newer));
  assert!(!gives(
    &unsupported(),
    &with(newer.clone(), "bitstream_version", json!(2))
  ));
  assert!(!gives(&unsupported(), &specific_box()));
  // A later reader of that version writes the fields that it reads beside a parsed header.
  round_trip(&codec_header(
    "ac4",
    &parsed(),
    &with(newer, "bitstream_version", json!(2)),
  ));
}

#[test]
fn ac4_records_hold_their_widths_and_texts_alone() {
  use cc_media_probe::details::{Ac4Presentation, Ac4Substream, Ac4SubstreamGroup, Ac4Target};

  let read: Ac4Presentation = serde_json::from_value(presentation()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), presentation());
  // What a record lacks or holds beside its branch is for the check of the details (the review of plan revision 361).
  let alternative = with(presentation(), "alternative", json!(true));
  for (value, reads) in [
    (with(presentation(), "channel_coded", json!(false)), true),
    (with(presentation(), "identifier", json!("1")), true),
    (with(presentation(), "channel_groups", json!(262_144)), false),
    (with(presentation(), "name", json!("Kids")), true),
    (
      with(
        with(alternative.clone(), "name", json!("Kids")),
        "undecoded_name",
        json!("c328"),
      ),
      false,
    ),
    (with(alternative, "undecoded_name", json!("4b696473")), false),
    (with(presentation(), "extended_identifier", json!("300")), true),
    (with(presentation(), "extended_identifier", json!("512")), false),
    (json!({"configuration": 31}), true),
    (json!({"configuration": 32}), false),
  ] {
    let read = serde_json::from_value::<Ac4Presentation>(value.clone());
    assert_eq!(read.is_ok(), reads, "{value}");
  }
  let named = with(
    with(
      with(presentation(), "alternative", json!(true)),
      "undecoded_name",
      json!("c328"),
    ),
    "target_count",
    json!(0),
  );
  let read: Ac4Presentation = serde_json::from_value(named.clone()).unwrap();
  assert_eq!(read.undecoded_name(), Some(&[0xc3, 0x28][..]));
  assert_eq!(serde_json::to_value(read).unwrap(), named);
  let read: Ac4SubstreamGroup = serde_json::from_value(group()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), group());
  for (value, reads) in [
    (without(group(), "content_classifier"), true),
    (without(group(), "channel_coded"), true),
    (with(group(), "content_classifier", json!(8)), false),
    (with(group(), "language_tag", json!("a".repeat(64))), false),
  ] {
    let read = serde_json::from_value::<Ac4SubstreamGroup>(value.clone());
    assert_eq!(read.is_ok(), reads, "{value}");
  }
  for value in [
    substream(),
    json!({"sampling_frequency_multiplier": 1, "advanced_joint_object_coding": true, "bed_objects": true, "dynamic_objects": false, "intermediate_spatial_format_objects": false}),
    json!({"channel_mode": 4, "sampling_frequency_multiplier": 0}),
  ] {
    let read: Ac4Substream = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), value);
  }
  for (value, reads) in [
    (with(substream(), "bed_objects", json!(true)), true),
    (json!({"channel_mode": 4, "channel_groups": 71}), true),
    (with(substream(), "sampling_frequency_multiplier", json!(4)), false),
  ] {
    let read = serde_json::from_value::<Ac4Substream>(value.clone());
    assert_eq!(read.is_ok(), reads, "{value}");
  }
  let target = json!({"decoder_compatibility": 3, "device_category": 9});
  let read: Ac4Target = serde_json::from_value(target.clone()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), target);
  for (value, reads) in [
    (json!({"decoder_compatibility": 8, "device_category": 0}), false),
    (json!({"device_category": 0}), true),
  ] {
    let read = serde_json::from_value::<Ac4Target>(value.clone());
    assert_eq!(read.is_ok(), reads, "{value}");
  }
}

/// The fixture's details with `presentations` alone, and no group or substream.
fn alone(presentations: Value) -> Value {
  let details = with(specific_box(), "presentations", presentations);
  with(with(details, "substream_groups", json!([])), "substreams", json!([]))
}

#[test]
fn ac4_details_hold_each_presentation_to_its_bytes() {
  // `presentation_config_v1` 31 makes 47 bits due at least, which 3 bytes cannot hold: a reader stops there, so the
  // presentation ends a malformed header's details, and stands beside no other state.
  let overrun = alone(json!([{"version": 1, "size": 3, "configuration": 31}]));
  round_trip(&codec_header("ac4", &malformed(), &overrun));
  assert!(!gives(&truncated(), &overrun));
  assert!(!gives(&parsed(), &overrun));
  // `presentation_config_v1` 5 makes two substream groups due beside the count, 63 bits, which 5 bytes cannot hold.
  let groups = alone(json!([{"version": 1, "size": 5, "configuration": 5}]));
  round_trip(&codec_header("ac4", &malformed(), &groups));
  assert!(!gives(&truncated(), &groups));
  // In 6 bytes the fixture's presentation holds its 47 fewest bits, but a set `b_presentation_channel_coded` makes 29
  // more due: a reader stops there and keeps nothing after it, so a field after it, or the whole presentation with its
  // records, is no reading's (the review of plan Phase 4, task 5, part 5d).
  let stopped = json!({
    "version": 1, "size": 6, "configuration": 31, "decoder_compatibility": 1, "identifier_present": false,
    "frame_rate_multiplier": 0, "frame_rate_fraction": 0, "channel_coded": true
  });
  let small = alone(json!([stopped.clone()]));
  round_trip(&codec_header("ac4", &malformed(), &small));
  assert!(!gives(&truncated(), &small));
  assert!(!gives(&parsed(), &small));
  assert!(!gives(
    &malformed(),
    &alone(json!([with(stopped, "channel_mode", json!(4))]))
  ));
  for size in [0, 1, 6] {
    let whole = with(
      specific_box(),
      "presentations",
      json!([with(presentation(), "size", json!(size))]),
    );
    for state in [parsed(), truncated(), malformed()] {
      assert!(!gives(&state, &whole), "{size}");
    }
  }
}

#[test]
fn ac4_details_hold_a_presentation_size_to_its_version_and_its_indicators() {
  // The two bytes of a presentation's fewest fields: a smaller size of version 0 or 1 is never kept, and a later
  // version, which is skipped whole, may state any.
  for (version, size, holds) in [(1, 1, false), (0, 0, false), (1, 2, true), (2, 0, true)] {
    let details = alone(json!([{ "version": version, "size": size }]));
    assert_eq!(gives(&truncated(), &details), holds, "{version} {size}");
  }
  // The fixture's 18 bytes end with its indicators: 17 hold its fields alone, not the indicators after them.
  let short = with(presentation(), "size", json!(17));
  let indicated = with(specific_box(), "presentations", json!([short.clone()]));
  for state in [parsed(), truncated(), malformed()] {
    assert!(!gives(&state, &indicated));
  }
  let mut plain = short;
  for name in ["dialogue_enhancement", "immersive", "extended_identifier_present"] {
    plain = without(plain, name);
  }
  round_trip(&codec_header(
    "ac4",
    &parsed(),
    &with(specific_box(), "presentations", json!([plain])),
  ));
  // EMDF substreams alone fill 2 bytes, which leave no room for the indicators; 3 bytes hold them.
  let emdf = json!({
    "version": 1, "size": 2, "configuration": 6, "bit_rate_present": false, "alternative": false,
    "dialogue_enhancement": false, "immersive": false, "extended_identifier_present": false
  });
  assert!(!gives(&parsed(), &alone(json!([emdf.clone()]))));
  round_trip(&codec_header(
    "ac4",
    &parsed(),
    &alone(json!([with(emdf, "size", json!(3))])),
  ));
  // A set `b_extended_presentation_id` makes the identifier's other 8 bits due, which the fixture's last byte cannot
  // hold: a reader stops at the flag, and a 19th byte holds the identifier.
  let extended = with(presentation(), "extended_identifier_present", json!(true));
  let flagged = with(specific_box(), "presentations", json!([extended.clone()]));
  round_trip(&codec_header("ac4", &malformed(), &flagged));
  assert!(!gives(&truncated(), &flagged));
  let identified = with(extended, "extended_identifier", json!("300"));
  assert!(!gives(
    &malformed(),
    &with(specific_box(), "presentations", json!([identified.clone()]))
  ));
  round_trip(&codec_header(
    "ac4",
    &parsed(),
    &with(
      specific_box(),
      "presentations",
      json!([with(identified, "size", json!(19))]),
    ),
  ));
}

#[test]
fn ac4_details_hold_a_presentation_read_whole_to_the_indicators_that_its_bytes_leave() {
  // A reader reads the indicators where the fields end before the presentation's last byte. EMDF substreams alone end
  // 14 bits in, 15 more for each that `n_add_emdf_substreams` counts, which the details do not keep, then a byte
  // alignment: in 2, 4, 6, 8, 10, 12, 13 bytes and on. A presentation read whole of another size holds the indicators,
  // which a reader reads whatever the count; without them, it is a prefix that a cut ends (the second review of plan
  // Phase 4, task 5, part 5d).
  let emdf = json!({"version": 1, "configuration": 6, "bit_rate_present": false, "alternative": false});
  let indicators = [
    ("dialogue_enhancement", json!(false)),
    ("immersive", json!(false)),
    ("extended_identifier_present", json!(false)),
  ];
  for size in 2..=18_u64 {
    let ends = (0..=127_u64).any(|count| (14 + 15 * count).div_ceil(8) == size);
    let plain = alone(json!([with(emdf.clone(), "size", json!(size))]));
    assert_eq!(gives(&parsed(), &plain), ends, "{size}");
    if !ends {
      round_trip(&codec_header("ac4", &truncated(), &plain));
    }
    let mut indicated = with(emdf.clone(), "size", json!(size));
    for (name, value) in &indicators {
      indicated = with(indicated, name, value.clone());
    }
    assert_eq!(gives(&parsed(), &alone(json!([indicated]))), size > 2, "{size}");
  }
  // The alternative information comes after a byte alignment of its own: with an empty name and no target, 21 bits.
  let named = with(
    with(with(emdf, "alternative", json!(true)), "name", json!("")),
    "target_count",
    json!(0),
  );
  for size in 4..=14_u64 {
    let ends = (0..=127_u64).any(|count| ((14 + 15 * count).div_ceil(8) * 8 + 21).div_ceil(8) == size);
    let plain = alone(json!([with(named.clone(), "size", json!(size))]));
    assert_eq!(gives(&parsed(), &plain), ends, "{size}");
  }
  // The fixture's presentation ends 129 bits in, its last substream's bit rate indicator giving 5 bits more where it is
  // set, and `b_add_emdf_substreams` 7 and 15 for each EMDF substream: in 17 to 27 bytes, 29, 31 and on, up to 256.
  let mut plain = presentation();
  for (name, _) in &indicators {
    plain = without(plain, name);
  }
  for size in (17..=32_u64).chain([256, 257]) {
    let ends = (0..=127_u64)
      .flat_map(|count| [0, 7 + 15 * count])
      .flat_map(|emdf| [emdf, emdf + 5])
      .any(|bits| (129 + bits).div_ceil(8) == size);
    let details = with(
      specific_box(),
      "presentations",
      json!([with(plain.clone(), "size", json!(size))]),
    );
    assert_eq!(gives(&parsed(), &details), ends, "{size}");
  }
}

#[test]
fn only_selectable_immersive_presentations_supply_their_kinds() {
  let mut stream = codec_header("ac4", &parsed(), &specific_box());
  stream["audio"] = json!({"immersive": {"kinds": []}, "immersive_provenance": "bitstream"});
  assert!(!gives_stream(&stream));
  stream["codec_details"]["presentations"][0]["immersive"] = json!(true);
  round_trip(&stream);
  stream["audio"]["immersive"]["kinds"] = json!(["height_channels"]);
  assert!(!gives_stream(&stream));
  stream["codec_details"]["presentations"][0]["channel_groups"] = json!(87);
  round_trip(&stream);
  stream["codec_details"]["presentations"][0]["filtered"] = json!(true);
  stream["codec_details"]["presentations"][0]["enabled"] = json!(false);
  stream["codec_details"]["presentations"][0]["size"] = json!(30);
  round_trip(&with(stream.clone(), "audio", json!({})));
  assert!(!gives_stream(&stream));
}

pub(super) fn two_presentations() -> Value {
  let mut fields = specific_box();
  fields["presentation_count"] = json!(2);
  fields["presentations"] = json!([presentation(), with(presentation(), "immersive", json!(true))]);
  fields["substream_groups"] = json!([with(group(), "channel_coded", json!(false)), group()]);
  fields["substreams"] = json!([{
    "sampling_frequency_multiplier": 0, "advanced_joint_object_coding": false, "bed_objects": false,
    "dynamic_objects": true, "intermediate_spatial_format_objects": false
  }, substream()]);
  codec_header("ac4", &parsed(), &fields)
}

#[test]
fn objects_belong_to_the_presentation_that_holds_their_substreams() {
  let mut stream = two_presentations();
  stream["audio"] = json!({"immersive": {"kinds": []}, "immersive_provenance":"bitstream"});
  round_trip(&stream);
  stream["audio"]["immersive"]["kinds"] = json!(["objects"]);
  assert!(!gives_stream(&stream));
  stream["codec_details"]["presentations"][0]["immersive"] = json!(true);
  round_trip(&stream);
  stream["header_status"] = truncated();
  stream["codec_details"]["presentation_count"] = json!(3);
  assert!(!gives_stream(&stream));
}
