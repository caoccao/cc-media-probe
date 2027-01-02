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

//! DTS details, JSON guide and `consistency-check.md` section 8.6: a core frame header cut at a byte that the parser
//! can stop at, an extension substream's fields in the order that its header reads them, each presentation and asset
//! record by its own rules, and the DTS specific box's fields.

use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::{with, without};
use crate::given::gives_stream;
use crate::stream_records::{codec_header, reads_stream};

pub(crate) fn malformed() -> Value {
  json!({"state": "malformed", "reason": {"kind": "damaged_structure"}})
}

pub(crate) fn core() -> Value {
  json!({
    "frame_type": 1, "deficit_sample_count": 31, "crc_present": false, "sample_blocks": 15, "frame_size": 95,
    "channel_arrangement": 9, "sample_frequency": 13, "transmission_rate": 29, "fixed_bit": 0,
    "dynamic_range": false, "time_stamp": false, "auxiliary_data": false,
    "high_definition_compatible_digital": false, "extension_audio_descriptor": 0, "extended_coding": false,
    "audio_synchronization_word_insertion": false, "low_frequency_effects": 2, "predictor_history": true,
    "multirate_interpolator": false, "encoder_software_revision": 7, "copy_history": 0,
    "source_pcm_resolution": 6, "front_sum_difference": false, "surround_sum_difference": false,
    "dialog_normalization": 0, "presentations": [], "assets": []
  })
}

/// The fields of a core frame header through its `VERNUM`, where a reader that does not read that revision stops.
pub(super) fn through_revision(revision: u8) -> Value {
  let fields = with(core(), "encoder_software_revision", json!(revision));
  [
    "copy_history",
    "source_pcm_resolution",
    "front_sum_difference",
    "surround_sum_difference",
    "dialog_normalization",
  ]
  .into_iter()
  .fold(fields, without)
}

pub(crate) fn presentation() -> Value {
  json!({
    "active_substream_mask": 1, "active_asset_masks": 1, "backward_compatible_core": true,
    "core_substream_index": "0", "core_asset_index": "0"
  })
}

pub(crate) fn asset() -> Value {
  json!({
    "data_size_minus_one": 3, "descriptor_size_minus_one": 11, "index": "0", "bit_resolution_minus_one": 23,
    "maximum_sample_rate": 12, "channel_count_minus_one": 7, "one_to_one": true, "embedded_stereo": false,
    "embedded_six_channels": true, "speaker_mask_size_code": 3, "speaker_activity_mask": 79, "coding_mode": 0,
    "core_extension_mask": 513, "stream_identifier": "0"
  })
}

pub(crate) fn master() -> Value {
  let mut fields = core();
  for (name, value) in [
    ("extension_substream_index", json!("0")),
    ("long_header_size", json!(false)),
    ("extension_header_size_minus_one", json!(27)),
    ("extension_substream_size_minus_one", json!(31)),
    ("static_fields_present", json!(true)),
    ("reference_clock_code", json!(2)),
    ("frame_duration_code", json!(0)),
    ("presentation_count_minus_one", json!(0)),
    ("asset_count_minus_one", json!(0)),
    ("mixing_metadata_enabled", json!(false)),
    ("presentations", json!([presentation()])),
    ("assets", json!([asset()])),
  ] {
    fields = with(fields, name, value);
  }
  fields
}

fn configuration() -> Value {
  json!({
    "sampling_frequency": 48000, "maximum_bit_rate": 0, "average_bit_rate": 3_000_000, "pcm_sample_depth": 24,
    "frame_duration": 0, "stream_construction": 14, "core_low_frequency_effects": true, "core_layout": 9,
    "core_size": 1006, "stereo_downmix": false, "representation_type": 0, "channel_layout": 79,
    "multiple_assets": false, "low_bit_rate_duration_modifier": false, "reserved_box_present": false, "reserved": 0,
    "presentations": [], "assets": []
  })
}

/// Whether the reader takes these details beside that header state.
pub(crate) fn reads(state: &Value, fields: &Value) -> bool {
  reads_stream(&codec_header("dts", state, fields))
}

/// Whether a probe of this version gives them, which the reader has to take.
pub(crate) fn gives(state: &Value, fields: &Value) -> bool {
  gives_stream(&codec_header("dts", state, fields))
}

#[test]
fn dts_details_follow_the_core_frame_header() {
  round_trip(&codec_header("dts", &parsed(), &core()));
  for (field, wrong) in [
    ("deficit_sample_count", json!(32)),
    ("frame_size", json!(16384)),
    ("channel_arrangement", json!(64)),
    ("fixed_bit", json!(2)),
    ("low_frequency_effects", json!(4)),
    ("source_pcm_resolution", json!(8)),
  ] {
    assert!(!reads(&parsed(), &with(core(), field, wrong)), "{field}");
  }
  // `HCRC` only where `CPF` is 1.
  assert!(!gives(&parsed(), &with(core(), "header_crc", json!(4660))));
  let checked = with(with(core(), "crc_present", json!(true)), "header_crc", json!(4660));
  round_trip(&codec_header("dts", &parsed(), &checked));
  assert!(!gives(&parsed(), &without(checked, "header_crc")));
  // A cut keeps whole fields up to a byte: `FSIZE` ends at bit 60, before `AMODE`, which needs the ninth byte; the
  // flags after `RATE` share their byte with it.
  let mut cut = core();
  for name in [
    "channel_arrangement",
    "sample_frequency",
    "transmission_rate",
    "fixed_bit",
    "dynamic_range",
    "time_stamp",
    "auxiliary_data",
    "high_definition_compatible_digital",
    "extension_audio_descriptor",
    "extended_coding",
    "audio_synchronization_word_insertion",
    "low_frequency_effects",
    "predictor_history",
    "multirate_interpolator",
    "encoder_software_revision",
    "copy_history",
    "source_pcm_resolution",
    "front_sum_difference",
    "surround_sum_difference",
    "dialog_normalization",
  ] {
    cut = without(cut, name);
  }
  assert!(!gives(&parsed(), &cut));
  round_trip(&codec_header("dts", &truncated(), &cut));
  assert!(!gives(&truncated(), &without(core(), "dialog_normalization")));
  // An `FSIZE` below 95 ends a malformed header there, whatever byte the next field would share.
  let small = with(cut.clone(), "frame_size", json!(94));
  round_trip(&codec_header("dts", &malformed(), &small));
  assert!(!gives(&truncated(), &small));
  assert!(!gives(&malformed(), &with(small, "channel_arrangement", json!(9))));
  // A `VERNUM` above 7 stops the header after it, as an unsupported version.
  let newer = through_revision(8);
  round_trip(&codec_header("dts", &unsupported(), &newer));
  // An `FSIZE` below 95 stops the header before `VERNUM`, so no unsupported version keeps it.
  assert!(!gives(&unsupported(), &with(newer.clone(), "frame_size", json!(2))));
  assert!(!gives(
    &unsupported(),
    &with(core(), "encoder_software_revision", json!(8))
  ));
  assert!(!gives(&unsupported(), &without(newer, "multirate_interpolator")));
}

#[test]
fn dts_details_follow_the_extension_substream() {
  round_trip(&codec_header("dts", &parsed(), &master()));
  // The lists are written always and required on input.
  assert!(!reads(&parsed(), &without(master(), "assets")));
  // Fewer records than the counts are a cut, more are refused; a record's own rules hold inside the details.
  assert!(!gives(&parsed(), &with(master(), "presentations", json!([]))));
  round_trip(&codec_header(
    "dts",
    &truncated(),
    &with(
      with(
        master(),
        "presentations",
        json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
      ),
      "assets",
      json!([without(asset(), "stream_identifier")]),
    ),
  ));
  assert!(!gives(&parsed(), &with(master(), "assets", json!([asset(), asset()]))));
  assert!(!gives(
    &parsed(),
    &with(master(), "assets", json!([with(asset(), "coding_mode", json!(2))]))
  ));
  // A presentation activates assets only in the substreams that its mask names, up to the substream's own index.
  let stray = with(presentation(), "active_asset_masks", json!(257));
  assert!(!gives(&parsed(), &with(master(), "presentations", json!([stray]))));
  let wide = with(presentation(), "active_substream_mask", json!(3));
  assert!(!gives(&parsed(), &with(master(), "presentations", json!([wide]))));
  // Every presentation's `nuActiveExSSMask` comes before any `nuActiveAssetMask`, so a cut among them keeps masks of
  // the first kind alone.
  let two = with(
    without(master(), "mixing_metadata_enabled"),
    "presentation_count_minus_one",
    json!(1),
  );
  let masks = with(
    two.clone(),
    "presentations",
    json!([{"active_substream_mask": 1}, {"active_substream_mask": 1}]),
  );
  round_trip(&codec_header("dts", &truncated(), &with(masks, "assets", json!([]))));
  let interleaved = with(
    two,
    "presentations",
    json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
  );
  assert!(!gives(&truncated(), &with(interleaved, "assets", json!([]))));
  // An asset's size fits the width that `bHeaderSizeType` gives.
  let large = with(asset(), "data_size_minus_one", json!(65536));
  assert!(!gives(&parsed(), &with(master(), "assets", json!([large.clone()]))));
  // Its lossless component's size takes 20 bits too, which a descriptor of 13 bytes in a header of 31 holds with the
  // backward-compatible core's indices.
  let long = with(
    with(master(), "long_header_size", json!(true)),
    "assets",
    json!([with(large, "descriptor_size_minus_one", json!(12))]),
  );
  let long = with(long, "extension_substream_size_minus_one", json!(70000));
  let long = with(long, "extension_header_size_minus_one", json!(30));
  round_trip(&codec_header("dts", &parsed(), &long));
  assert!(!gives(
    &parsed(),
    &with(long, "extension_header_size_minus_one", json!(29))
  ));
  // A header too small for its fixed fields, or a substream smaller than its header, ends a malformed header there.
  let mut head = core();
  for (name, value) in [
    ("extension_substream_index", json!("0")),
    ("long_header_size", json!(false)),
    ("extension_header_size_minus_one", json!(27)),
    ("extension_substream_size_minus_one", json!(11)),
  ] {
    head = with(head, name, value);
  }
  round_trip(&codec_header("dts", &malformed(), &head));
  assert!(!gives(&truncated(), &head));
  let tiny = with(
    without(head, "extension_substream_size_minus_one"),
    "extension_header_size_minus_one",
    json!(9),
  );
  round_trip(&codec_header("dts", &malformed(), &tiny));
  // An asset whose size, with those before it, overruns the substream after its header ends a malformed header there.
  let overrun = with(master(), "assets", json!([{"data_size_minus_one": 259}]));
  let overrun = with(
    overrun,
    "presentations",
    json!([{"active_substream_mask": 1, "active_asset_masks": 1}]),
  );
  round_trip(&codec_header("dts", &malformed(), &overrun));
  assert!(!gives(&truncated(), &overrun));
}

#[test]
fn dts_details_hold_the_sizes_to_one_another() {
  // The review of plan Phase 4, task 5, part 5c. Presentations and assets come only after `bStaticFieldsPresent`.
  assert!(!gives(
    &parsed(),
    &with(core(), "presentations", json!([presentation()]))
  ));
  assert!(!gives(&parsed(), &with(core(), "assets", json!([asset()]))));
  let mut head = core();
  for (name, value) in [
    ("extension_substream_index", json!("0")),
    ("long_header_size", json!(false)),
    ("extension_header_size_minus_one", json!(27)),
  ] {
    head = with(head, name, value);
  }
  round_trip(&codec_header("dts", &truncated(), &head));
  let sizes = Value::Array(vec![json!({"data_size_minus_one": 3}); 9]);
  assert!(!gives(&truncated(), &with(head.clone(), "assets", sizes)));
  // A substream no larger than its header ends a malformed header at `nuExtSSFsize`.
  let equal = with(head.clone(), "extension_substream_size_minus_one", json!(27));
  round_trip(&codec_header("dts", &malformed(), &equal));
  assert!(!gives(&truncated(), &equal));
  let larger = with(head, "extension_substream_size_minus_one", json!(28));
  round_trip(&codec_header(
    "dts",
    &truncated(),
    &with(larger, "static_fields_present", json!(false)),
  ));
  // More assets than bytes after the header end it at `nuNumAssets`, and an asset that leaves the next none at its own
  // size.
  let crowded = with(
    without(master(), "mixing_metadata_enabled"),
    "asset_count_minus_one",
    json!(4),
  );
  let crowded = with(with(crowded, "presentations", json!([])), "assets", json!([]));
  round_trip(&codec_header("dts", &malformed(), &crowded));
  assert!(!gives(&truncated(), &crowded));
  let masks = json!([{"active_substream_mask": 1, "active_asset_masks": 1}]);
  let two = with(
    with(master(), "asset_count_minus_one", json!(1)),
    "presentations",
    masks.clone(),
  );
  let two = with(
    with(two, "extension_header_size_minus_one", json!(39)),
    "extension_substream_size_minus_one",
    json!(43),
  );
  let full = with(two.clone(), "assets", json!([{"data_size_minus_one": 3}]));
  round_trip(&codec_header("dts", &malformed(), &full));
  assert!(!gives(&truncated(), &full));
  round_trip(&codec_header(
    "dts",
    &truncated(),
    &with(two, "assets", json!([{"data_size_minus_one": 2}])),
  ));
  // A descriptor holds its fields and fits its header: one of a byte or of 512 refuses them all, and one of 6 bytes,
  // short of what every descriptor of the header has, or of 512, ends the header at its size.
  for declared in [0, 9, 511] {
    let wrong = with(asset(), "descriptor_size_minus_one", json!(declared));
    assert!(
      !gives(&parsed(), &with(master(), "assets", json!([wrong]))),
      "{declared}"
    );
  }
  for declared in [5, 511] {
    let stopped = with(
      with(master(), "presentations", masks.clone()),
      "assets",
      json!([{"data_size_minus_one": 3, "descriptor_size_minus_one": declared}]),
    );
    round_trip(&codec_header("dts", &malformed(), &stopped));
    assert!(!gives(&truncated(), &stopped), "{declared}");
  }
}

#[test]
fn dts_records_hold_their_widths_alone() {
  use cc_media_probe::details::{DtsAsset, DtsPresentation};

  for value in [
    asset(),
    json!({"data_size_minus_one": 3, "descriptor_size_minus_one": 11, "index": "0", "coding_mode": 1, "stream_identifier": "2"}),
  ] {
    let read: DtsAsset = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), value);
  }
  // What a record lacks or holds beside its branch is for the check of the details (the review of plan revision 361).
  for (value, reads) in [
    (with(asset(), "representation_type", json!(2)), true),
    (with(asset(), "representation_type", json!(8)), false),
    (without(asset(), "one_to_one"), true),
    (with(asset(), "speaker_activity_mask", json!(65536)), false),
    (json!({"descriptor_size_minus_one": 11}), true),
    (json!({"descriptor_size_minus_one": 512}), false),
  ] {
    let read = serde_json::from_value::<DtsAsset>(value.clone());
    assert_eq!(read.is_ok(), reads, "{value}");
  }
  let read: DtsPresentation = serde_json::from_value(presentation()).unwrap();
  assert_eq!(serde_json::to_value(read).unwrap(), presentation());
  for (value, reads) in [
    (without(presentation(), "backward_compatible_core"), true),
    (json!({"active_asset_masks": 1}), true),
    (with(presentation(), "active_substream_mask", json!(16)), false),
  ] {
    let read = serde_json::from_value::<DtsPresentation>(value.clone());
    assert_eq!(read.is_ok(), reads, "{value}");
  }
}

#[test]
fn dts_details_follow_the_specific_box() {
  round_trip(&codec_header("dts", &parsed(), &configuration()));
  assert!(!gives(&parsed(), &with(configuration(), "frame_type", json!(1))));
  assert!(!reads(
    &parsed(),
    &with(configuration(), "stream_construction", json!(32))
  ));
  // A cut keeps whole fields up to a byte: `pcmSampleDepth` ends the 13th byte.
  let mut cut = configuration();
  for name in [
    "frame_duration",
    "stream_construction",
    "core_low_frequency_effects",
    "core_layout",
    "core_size",
    "stereo_downmix",
    "representation_type",
    "channel_layout",
    "multiple_assets",
    "low_bit_rate_duration_modifier",
    "reserved_box_present",
    "reserved",
  ] {
    cut = without(cut, name);
  }
  round_trip(&codec_header("dts", &truncated(), &cut));
  assert!(!gives(&parsed(), &cut));
  assert!(!gives(&truncated(), &without(configuration(), "reserved")));
}
