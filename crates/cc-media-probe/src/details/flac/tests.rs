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

//! The FLAC codec's details in their form (`json-output.md` section 8): written and read back, refused where a field
//! exceeds its bits, and standing only beside their codec. What no FLAC header gives together is for the consistency
//! check (its section 8), which repository builds alone have, so the tests are compiled there with the `serde` feature.

#![cfg(all(feature = "serde", cc_media_probe_repository))]

use crate::details::{CodecDetails, FlacDetails, FlacValues};

/// The fields of the streaminfo of RFC 9639, Appendix D.1, in the FLAC-specific box, with a channel mask.
fn values() -> FlacValues {
  FlacValues {
    configuration_version: Some(0),
    configuration_flags: Some(0),
    minimum_block_size: Some(4096),
    maximum_block_size: Some(4096),
    minimum_frame_size: Some(15),
    maximum_frame_size: Some(15),
    sample_rate: Some(44_100),
    number_of_channels_minus_one: Some(1),
    bits_per_sample_minus_one: Some(15),
    total_interchannel_samples: Some(1),
    md5_checksum: Some([
      0x3e, 0x84, 0xb4, 0x18, 0x07, 0xdc, 0x69, 0x03, 0x07, 0x58, 0x6a, 0x3d, 0xad, 0x1a, 0x2e, 0x0f,
    ]),
    channel_mask: Some(3),
  }
}

/// The details of those fields.
fn details() -> CodecDetails {
  CodecDetails::Flac(FlacDetails::new(values()))
}

const WRITTEN: &str = concat!(
  r#"{"kind":"flac","conflicts":[],"observed_lower_bounds":[],"exact_values":[],"configuration_version":0,"#,
  r#""configuration_flags":0,"minimum_block_size":4096,"maximum_block_size":4096,"minimum_frame_size":15,"#,
  r#""maximum_frame_size":15,"sample_rate":44100,"number_of_channels_minus_one":1,"#,
  r#""bits_per_sample_minus_one":15,"total_interchannel_samples":"1","#,
  r#""md5_checksum":"3e84b41807dc690307586a3dad1a2e0f","channel_mask":3}"#,
);

#[test]
fn writes_each_field_read_in_the_form_of_its_type_and_reads_it_back() {
  let text = serde_json::to_string(&details()).unwrap();
  assert_eq!(text, WRITTEN);
  assert_eq!(serde_json::from_str::<CodecDetails>(&text).unwrap(), details());
  // A header cut short after its minimum block size writes that field alone.
  let cut = FlacValues {
    minimum_block_size: Some(16),
    ..FlacValues::default()
  };
  let text = serde_json::to_string(&CodecDetails::Flac(FlacDetails::new(cut))).unwrap();
  assert_eq!(
    text,
    r#"{"kind":"flac","conflicts":[],"observed_lower_bounds":[],"exact_values":[],"minimum_block_size":16}"#
  );
  assert_eq!(
    serde_json::from_str::<CodecDetails>(&text).unwrap(),
    CodecDetails::Flac(FlacDetails::new(cut))
  );
}

#[test]
fn refuses_a_value_that_its_field_does_not_hold() {
  let lists = r#""conflicts":[],"observed_lower_bounds":[],"exact_values":[]"#;
  let refused = [
    // A field beyond its bits, or not in the form of its type.
    r#""sample_rate":1048576"#.to_owned(),
    r#""number_of_channels_minus_one":8"#.to_owned(),
    r#""total_interchannel_samples":"68719476736""#.to_owned(),
    r#""total_interchannel_samples":1"#.to_owned(),
    r#""configuration_flags":16777216,"configuration_version":0"#.to_owned(),
    r#""md5_checksum":"3e84""#.to_owned(),
    // Beside another version too, whose fields keep their forms.
    r#""configuration_version":1,"sample_rate":1048576"#.to_owned(),
    r#""configuration_version":1,"configuration_flags":16777216"#.to_owned(),
    // A field named twice.
    r#""minimum_block_size":16,"minimum_block_size":16"#.to_owned(),
  ];
  for members in refused {
    let text = format!(r#"{{"kind":"flac",{lists},{members}}}"#);
    assert!(serde_json::from_str::<CodecDetails>(&text).is_err(), "{text}");
  }
  // A field without the one before it, flags without a version, a streaminfo field of version 0 without the flags
  // before it, a mask beside a streaminfo not read whole, and a sample rate without the number of channels, which ends
  // in the same byte: the reader takes them, and the parser of this version gives none.
  for members in [
    r#""maximum_block_size":16"#,
    r#""configuration_flags":0"#,
    r#""configuration_version":0,"minimum_block_size":4096"#,
    r#""minimum_block_size":16,"channel_mask":3"#,
    concat!(
      r#""minimum_block_size":16,"maximum_block_size":16,"minimum_frame_size":0,"maximum_frame_size":0,"#,
      r#""sample_rate":44100"#
    ),
  ] {
    let text = format!(r#"{{"kind":"flac",{lists},{members}}}"#);
    let read = serde_json::from_str::<CodecDetails>(&text).unwrap();
    assert!(read.check_alone().is_err(), "{text}");
  }
  let without_lists = r#"{"kind":"flac","minimum_block_size":16}"#;
  assert!(serde_json::from_str::<CodecDetails>(without_lists).is_err());
  // Version 0 alone, of a box cut after it, and with its flags alone, read.
  for members in [
    r#""configuration_version":0"#,
    r#""configuration_version":0,"configuration_flags":0"#,
  ] {
    let text = format!(r#"{{"kind":"flac",{lists},{members}}}"#);
    assert!(serde_json::from_str::<CodecDetails>(&text).is_ok(), "{text}");
  }
  // Another version alone, and a newer kind, read.
  let version = format!(r#"{{"kind":"flac",{lists},"configuration_version":1}}"#);
  let CodecDetails::Flac(flac) = serde_json::from_str::<CodecDetails>(&version).unwrap() else {
    panic!()
  };
  assert_eq!(
    (flac.configuration_version(), flac.configuration_flags()),
    (Some(1), None)
  );
  // Beside another version, which the binding keeps for incompatible changes, a newer writer that reads it reports
  // fields in any order that its layout gives, as the maintainer chose at the review of revision 163 of plan Phase 4,
  // task 1: no rule of version 0's layout applies.
  for members in [
    r#""configuration_version":1,"configuration_flags":0,"minimum_block_size":16"#,
    r#""configuration_version":1,"minimum_block_size":16"#,
    r#""configuration_version":2,"md5_checksum":"3e84b41807dc690307586a3dad1a2e0f""#,
    r#""configuration_version":1,"sample_rate":44100,"channel_mask":3"#,
  ] {
    let text = format!(r#"{{"kind":"flac",{lists},{members}}}"#);
    let read = serde_json::from_str::<CodecDetails>(&text).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), text);
  }
}

#[test]
fn the_layout_asks_for_the_width_of_each_field_as_the_reader_does() {
  let largest = FlacValues {
    configuration_flags: Some(0xff_ffff),
    minimum_frame_size: Some(0xff_ffff),
    maximum_frame_size: Some(0xff_ffff),
    sample_rate: Some(0xf_ffff),
    number_of_channels_minus_one: Some(7),
    bits_per_sample_minus_one: Some(31),
    total_interchannel_samples: Some(0xf_ffff_ffff),
    ..values()
  };
  let check = |values: FlacValues| CodecDetails::Flac(FlacDetails::new(values)).check_alone();
  assert!(check(largest).is_ok());
  // One more than the field's bits hold, each alone.
  let widen: [fn(&mut FlacValues); 7] = [
    |values| values.configuration_flags = Some(0x100_0000),
    |values| values.minimum_frame_size = Some(0x100_0000),
    |values| values.maximum_frame_size = Some(0x100_0000),
    |values| values.sample_rate = Some(0x10_0000),
    |values| values.number_of_channels_minus_one = Some(8),
    |values| values.bits_per_sample_minus_one = Some(32),
    |values| values.total_interchannel_samples = Some(0x10_0000_0000),
  ];
  for (field, widen) in widen.iter().enumerate() {
    let mut beyond = largest;
    widen(&mut beyond);
    assert!(check(beyond).is_err(), "{field}");
  }
}

#[test]
fn stands_only_beside_the_flac_codec_or_a_codec_of_a_newer_version() {
  use crate::Codec;
  use crate::model::UnrecognizedValue;
  let details = details();
  assert!(details.fits(Some(&Codec::Flac)));
  assert!(details.fits(Some(&Codec::Unrecognized(UnrecognizedValue::sample("future")))));
  assert!(!details.fits(Some(&Codec::Opus)));
  assert!(!details.fits(None));
  assert_eq!(details.as_str(), "flac");
  assert_eq!((details.conflicts(), details.exact_values()), (&[][..], &[][..]));
  assert_eq!(details.observed_lower_bounds(), []);
}
