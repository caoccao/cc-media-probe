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
//! DTS details, JSON guide section 8.6: the fields at which the reader stops an extension substream's header, each
//! field that makes more bits due than the header or its descriptor holds, kept last (the second review of plan Phase
//! 4, task 5, part 5c).

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated};
use crate::dts::{asset, core, malformed, master, presentation, reads};
use crate::fixtures::{with, without};
use crate::stream_records::codec_header;

/// `fields` with each of `values` set.
fn set(fields: Value, values: &[(&str, Value)]) -> Value {
  values
    .iter()
    .fold(fields, |fields, (name, value)| with(fields, name, value.clone()))
}

/// The master fixture's fields through its counts, with `nuExtSSHeaderSize`, `nuNumAudioPresnt` and `nuNumAssets` of
/// `stored`, each one less than its count.
fn counted(stored: [u32; 3]) -> Value {
  let [header, presentations, assets] = stored;
  set(
    without(master(), "mixing_metadata_enabled"),
    &[
      ("extension_header_size_minus_one", json!(header)),
      ("presentation_count_minus_one", json!(presentations)),
      ("asset_count_minus_one", json!(assets)),
      ("presentations", json!([])),
      ("assets", json!([])),
    ],
  )
}

#[test]
fn dts_header_sizes_hold_the_least_of_their_fields() {
  // After `nuExtSSHeaderSize`, a header holds `nuExtSSFsize`, `bStaticFieldsPresent`, an asset's size, a descriptor of
  // 4 bytes and a `bBcCorePresent`, then its check: 17 bytes where the sizes take 16 bits, 19 where they take 20.
  let head = |long: bool, stored: u32| {
    set(
      core(),
      &[
        ("extension_substream_index", json!("0")),
        ("long_header_size", json!(long)),
        ("extension_header_size_minus_one", json!(stored)),
      ],
    )
  };
  for (long, short, enough) in [(false, 15, 16), (true, 17, 18)] {
    round_trip(&codec_header("dts", &malformed(), &head(long, short)));
    let sized = with(head(long, short), "extension_substream_size_minus_one", json!(63));
    assert!(!reads(&malformed(), &sized), "{long}");
    round_trip(&codec_header("dts", &truncated(), &head(long, enough)));
  }
  // A set `bStaticFieldsPresent` makes the static fields' least due, which a header of 21 bytes cannot hold.
  let flagged = |statics: bool| {
    set(
      head(false, 20),
      &[
        ("extension_substream_size_minus_one", json!(31)),
        ("static_fields_present", json!(statics)),
      ],
    )
  };
  round_trip(&codec_header("dts", &malformed(), &flagged(true)));
  round_trip(&codec_header("dts", &truncated(), &flagged(false)));
  assert!(!reads(
    &malformed(),
    &with(flagged(true), "reference_clock_code", json!(2))
  ));
}

#[test]
fn dts_static_fields_hold_what_they_make_due() {
  // In a header of 22 bytes, 8 presentations or 2 assets make more due than it holds at their counts, and the master
  // fixture's `nuActiveExSSMask` its asset mask; in one of 23, a set `bMixMetadataEnbl` the mixing configurations.
  let presentations = without(counted([21, 7, 0]), "asset_count_minus_one");
  let assets = counted([21, 0, 1]);
  let mask = with(
    counted([21, 0, 0]),
    "presentations",
    json!([{"active_substream_mask": 1}]),
  );
  let mixing = set(
    counted([22, 0, 0]),
    &[
      (
        "presentations",
        json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
      ),
      ("mixing_metadata_enabled", json!(true)),
    ],
  );
  for (stopped, after) in [
    (presentations, ("asset_count_minus_one", json!(0))),
    (assets, ("presentations", json!([{"active_substream_mask": 1}]))),
    (
      mask,
      (
        "presentations",
        json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
      ),
    ),
    (mixing, ("assets", json!([{"data_size_minus_one": 3}]))),
  ] {
    round_trip(&codec_header("dts", &malformed(), &stopped));
    assert!(!reads(&truncated(), &stopped), "{stopped}");
    assert!(
      !reads(&malformed(), &with(stopped.clone(), after.0, after.1)),
      "{stopped}"
    );
  }
}

#[test]
fn dts_descriptors_hold_their_navigation_data() {
  // A descriptor holds its coding components' sizes, its navigation data and the flags after them (table 7-7): the
  // master asset's XBR in 10 bytes, coding mode 3 in 8 bytes, or the lossless component without static fields in 6
  // bytes stop the reader at their mask or mode, kept last.
  let masks = json!([{"active_substream_mask": 1, "active_asset_masks": 1}]);
  let bit_rate = set(
    without(asset(), "stream_identifier"),
    &[
      ("descriptor_size_minus_one", json!(9)),
      ("core_extension_mask", json!(33)),
    ],
  );
  let auxiliary = json!({
    "data_size_minus_one": 3, "descriptor_size_minus_one": 7, "index": "0", "bit_resolution_minus_one": 23,
    "maximum_sample_rate": 12, "channel_count_minus_one": 1, "one_to_one": false, "representation_type": 0,
    "coding_mode": 3
  });
  for stopped in [bit_rate, auxiliary] {
    let complete = with(master(), "assets", json!([stopped.clone()]));
    assert!(!reads(&parsed(), &complete), "{stopped}");
    let cut = with(complete, "presentations", masks.clone());
    round_trip(&codec_header("dts", &malformed(), &cut));
    assert!(!reads(&truncated(), &cut), "{stopped}");
  }
  let lossless = |declared: u16| {
    json!({
      "data_size_minus_one": 3, "descriptor_size_minus_one": declared, "index": "0", "coding_mode": 0,
      "core_extension_mask": 512, "stream_identifier": "0"
    })
  };
  let bare = set(
    core(),
    &[
      ("extension_substream_index", json!("0")),
      ("long_header_size", json!(false)),
      ("extension_header_size_minus_one", json!(19)),
      ("extension_substream_size_minus_one", json!(23)),
      ("static_fields_present", json!(false)),
      ("presentations", json!([{"backward_compatible_core": false}])),
      ("assets", json!([lossless(6)])),
    ],
  );
  round_trip(&codec_header("dts", &parsed(), &bare));
  assert!(!reads(&parsed(), &with(bare, "assets", json!([lossless(5)]))));
}

#[test]
fn dts_coding_components_take_a_byte_of_their_asset_each() {
  // XBR and XXCH cannot share the asset's one byte, which their mask shows.
  let shared = set(
    without(asset(), "stream_identifier"),
    &[
      ("data_size_minus_one", json!(0)),
      ("descriptor_size_minus_one", json!(13)),
      ("core_extension_mask", json!(96)),
    ],
  );
  let header = set(
    master(),
    &[
      ("extension_header_size_minus_one", json!(29)),
      ("extension_substream_size_minus_one", json!(31)),
    ],
  );
  assert!(!reads(
    &parsed(),
    &with(header.clone(), "assets", json!([shared.clone()]))
  ));
  let cut = set(
    header.clone(),
    &[
      ("assets", json!([shared.clone()])),
      (
        "presentations",
        json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
      ),
    ],
  );
  round_trip(&codec_header("dts", &malformed(), &cut));
  let two = with(shared, "data_size_minus_one", json!(1));
  round_trip(&codec_header("dts", &parsed(), &with(header, "assets", json!([two]))));
}

#[test]
fn dts_headers_hold_whole_descriptors_and_the_core_indices() {
  // Each later descriptor takes 7 bytes at least: in a header of 36, the master asset's descriptor of 12 leaves the
  // second no room, at its size.
  let masks = json!([{"active_substream_mask": 1, "active_asset_masks": 1}]);
  let two = set(
    master(),
    &[
      ("extension_header_size_minus_one", json!(35)),
      ("extension_substream_size_minus_one", json!(43)),
      ("asset_count_minus_one", json!(1)),
      ("presentations", masks.clone()),
      (
        "assets",
        json!([{"data_size_minus_one": 3, "descriptor_size_minus_one": 11}, {"data_size_minus_one": 3}]),
      ),
    ],
  );
  round_trip(&codec_header("dts", &malformed(), &two));
  assert!(!reads(&truncated(), &two));
  let read = with(two, "assets", json!([asset(), {"data_size_minus_one": 3}]));
  assert!(!reads(&malformed(), &read));
  // A set `bBcCorePresent` makes its indices due: the master fixture of index 1, whose `nuActiveExSSMask` takes a bit
  // more, leaves them no room.
  let indexed = with(master(), "extension_substream_index", json!("1"));
  assert!(!reads(&parsed(), &indexed));
  let flagged = without(without(presentation(), "core_substream_index"), "core_asset_index");
  let flagged = with(indexed, "presentations", json!([flagged]));
  round_trip(&codec_header("dts", &malformed(), &flagged));
  assert!(!reads(&truncated(), &flagged));
}

#[test]
fn dts_mixing_makes_a_bit_due_at_the_one_to_one_flag() {
  // Where the header enables mixing metadata, `bOne2OneMapChannels2Speakers` makes a bit more due, for
  // `bOnetoOneMixingFlag` or the metadata (tables 7-6 and 7-7), and the reader stops there where the descriptor
  // cannot hold it: two such channels in 7 bytes, kept last. Eight in 8 bytes then leave a set `bSpkrMaskEnabled` no
  // room for the mask's size code and least mask, so the reader stops at the flag, after `bEmbeddedSixChFlag`, and
  // keeps no code (the third review of plan Phase 4, task 5, part 5c).
  let header = |asset: Value| {
    set(
      master(),
      &[
        ("mixing_metadata_enabled", json!(true)),
        (
          "presentations",
          json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
        ),
        ("assets", json!([asset])),
      ],
    )
  };
  let two = json!({
    "data_size_minus_one": 3, "descriptor_size_minus_one": 6, "index": "0", "bit_resolution_minus_one": 23,
    "maximum_sample_rate": 12, "channel_count_minus_one": 1, "one_to_one": true
  });
  round_trip(&codec_header("dts", &malformed(), &header(two.clone())));
  assert!(!reads(&truncated(), &header(two)));
  let eight = json!({
    "data_size_minus_one": 3, "descriptor_size_minus_one": 7, "index": "0", "bit_resolution_minus_one": 23,
    "maximum_sample_rate": 12, "channel_count_minus_one": 7, "one_to_one": true, "embedded_stereo": false,
    "embedded_six_channels": true
  });
  round_trip(&codec_header("dts", &malformed(), &header(eight.clone())));
  let coded = set(
    eight,
    &[
      ("speaker_mask_size_code", json!(0)),
      ("speaker_activity_mask", json!(15)),
    ],
  );
  assert!(!reads(&malformed(), &header(coded)));
}

#[test]
fn dts_an_asset_alone_takes_the_size_width_that_its_data_needs() {
  // An asset that no header of 16-bit sizes can hold with its data shows that its header's sizes take 20, so its
  // descriptor holds the lossless component's size at that width alone as in its header: a descriptor of coding mode 1
  // and 5 bytes holds the 38 bits that 16-bit sizes give it and not the 42 of 20-bit sizes (the fourth review of plan
  // Phase 4, task 5, part 5c). The least such header holds 125 bits of fields with this descriptor and the 2 bytes of
  // the check, so 18 bytes, which leave a 16-bit substream 65,518 bytes of data at most: the review of revision 193
  // found 65,536 bytes accepted alone, which leave the header none (the fifth review of that part).
  use cc_media_probe::details::DtsAsset;
  let lossless = |data: u32, declared: u16| {
    json!({
      "data_size_minus_one": data, "descriptor_size_minus_one": declared, "index": "0", "coding_mode": 1,
      "stream_identifier": "2"
    })
  };
  let nested = |asset: Value, long: bool, header: u32| {
    let data = asset["data_size_minus_one"].as_u64().unwrap();
    set(
      core(),
      &[
        ("extension_substream_index", json!("0")),
        ("long_header_size", json!(long)),
        ("extension_header_size_minus_one", json!(header)),
        (
          "extension_substream_size_minus_one",
          json!(u64::from(header) + 1 + data),
        ),
        ("static_fields_present", json!(false)),
        ("presentations", json!([{"backward_compatible_core": false}])),
        ("assets", json!([asset])),
      ],
    )
  };
  let cases = [
    (65_517, 4, true),
    (65_518, 4, false),
    (65_518, 5, true),
    (65_535, 4, false),
    (65_535, 5, true),
    (65_536, 4, false),
    (65_536, 5, true),
  ];
  for (data, declared, holds) in cases {
    let asset = lossless(data, declared);
    assert_eq!(
      serde_json::from_value::<DtsAsset>(asset.clone()).is_ok(),
      holds,
      "{data} {declared}"
    );
    if data > 65_517 {
      assert_eq!(reads(&parsed(), &nested(asset, true, 20)), holds, "{data} {declared}");
    }
  }
  // The least header of 16-bit sizes, of 18 bytes, holds the asset of 65,518 bytes in a substream of 65,536; one of 17
  // bytes cannot hold its fields.
  assert!(reads(&parsed(), &nested(lossless(65_517, 4), false, 17)));
  assert!(!reads(&parsed(), &nested(lossless(65_517, 4), false, 16)));
}
