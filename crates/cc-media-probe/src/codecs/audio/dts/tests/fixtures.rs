/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3, annex E section E.2.2.3: the fixtures, read whole and
//! through every split, delivery and cut.

use super::super::super::tests::verify;
use super::super::{DtsHeader, Format};
use super::support::{Core, Substream, details, frame, speakers};
use crate::Rational;
use crate::model::Speaker::{
  BackLeft, BackRight, FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight,
};

#[test]
fn reads_a_core_frame_alone() {
  let mapped = verify::<DtsHeader>(Format::Frames, "dts/core");
  let fields = details(&mapped);
  assert_eq!(fields.frame_type(), Some(1));
  assert_eq!(fields.deficit_sample_count(), Some(31));
  assert_eq!(fields.crc_present(), Some(false));
  assert_eq!(fields.sample_blocks(), Some(15));
  assert_eq!(fields.frame_size(), Some(95));
  assert_eq!(fields.channel_arrangement(), Some(9));
  assert_eq!(fields.sample_frequency(), Some(13));
  assert_eq!(fields.transmission_rate(), Some(29));
  assert_eq!(fields.fixed_bit(), Some(0));
  assert_eq!(fields.low_frequency_effects(), Some(2));
  assert_eq!(fields.predictor_history(), Some(true));
  assert_eq!(fields.header_crc(), None);
  assert_eq!(fields.encoder_software_revision(), Some(7));
  assert_eq!(fields.source_pcm_resolution(), Some(6));
  assert_eq!(fields.dialog_normalization(), Some(0));
  assert_eq!(fields.extension_substream_index(), None);
  assert!(fields.presentations().is_empty() && fields.assets().is_empty());
  assert_eq!(mapped.audio.codec, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(
    speakers(&mapped),
    [FrontCenter, FrontLeft, FrontRight, SideLeft, SideRight, LowFrequency]
  );
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("Core"), None));
  assert_eq!(mapped.audio.bit_depth, None);
  assert_eq!(mapped.audio.bit_rate, None);
  assert_eq!(
    super::super::super::tests::fixture("dts/core"),
    Core::surround().frame()
  );
}

#[test]
fn reads_a_core_and_its_extension_substream() {
  let mapped = verify::<DtsHeader>(Format::Frames, "dts/master");
  let fields = details(&mapped);
  assert_eq!(fields.frame_size(), Some(95));
  assert_eq!(fields.extension_substream_index(), Some(0));
  assert_eq!(fields.long_header_size(), Some(false));
  assert_eq!(fields.extension_header_size_minus_one(), Some(27));
  assert_eq!(fields.extension_substream_size_minus_one(), Some(31));
  assert_eq!(fields.static_fields_present(), Some(true));
  assert_eq!(fields.reference_clock_code(), Some(2));
  assert_eq!(fields.frame_duration_code(), Some(0));
  assert_eq!(fields.presentation_count_minus_one(), Some(0));
  assert_eq!(fields.asset_count_minus_one(), Some(0));
  assert_eq!(fields.mixing_metadata_enabled(), Some(false));
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(presentation.active_substream_mask(), Some(1));
  assert_eq!(presentation.active_asset_masks(), Some(1));
  assert_eq!(presentation.backward_compatible_core(), Some(true));
  assert_eq!(presentation.core_substream_index(), Some(0));
  assert_eq!(presentation.core_asset_index(), Some(0));
  let [asset] = fields.assets() else { panic!() };
  assert_eq!(asset.data_size_minus_one(), Some(3));
  assert_eq!(asset.descriptor_size_minus_one(), Some(11));
  assert_eq!(asset.index(), Some(0));
  assert_eq!(asset.type_descriptor(), None);
  assert_eq!(asset.language(), None);
  assert_eq!(asset.bit_resolution_minus_one(), Some(23));
  assert_eq!(asset.maximum_sample_rate(), Some(12));
  assert_eq!(asset.channel_count_minus_one(), Some(7));
  assert_eq!(asset.one_to_one(), Some(true));
  assert_eq!(asset.embedded_stereo(), Some(false));
  assert_eq!(asset.embedded_six_channels(), Some(true));
  assert_eq!(asset.speaker_mask_size_code(), Some(3));
  assert_eq!(asset.speaker_activity_mask(), Some(0x004f));
  assert_eq!(asset.representation_type(), None);
  assert_eq!(asset.coding_mode(), Some(0));
  assert_eq!(asset.core_extension_mask(), Some(0x201));
  assert_eq!(asset.stream_identifier(), Some(0));
  // The lossless extension may hold another rate than the core's, so the stream's comes from its container.
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(mapped.audio.channel_count, Some(8));
  assert_eq!(
    speakers(&mapped),
    [
      FrontCenter,
      FrontLeft,
      FrontRight,
      SideLeft,
      SideRight,
      LowFrequency,
      BackLeft,
      BackRight
    ]
  );
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("Core+XLL"), Some("513")));
  let built = frame(Some(&Core::surround()), &[Substream::master()]);
  assert_eq!(super::super::super::tests::fixture("dts/master"), built);
}

#[test]
fn reads_an_extension_substream_alone() {
  let mapped = verify::<DtsHeader>(Format::Frames, "dts/express");
  let fields = details(&mapped);
  assert_eq!(fields.frame_size(), None);
  assert_eq!(fields.extension_substream_size_minus_one(), Some(31));
  let [asset] = fields.assets() else { panic!() };
  assert_eq!(asset.language(), Some(0x0065_6e67));
  assert_eq!(asset.coding_mode(), Some(2));
  assert_eq!(asset.core_extension_mask(), None);
  assert_eq!(asset.stream_identifier(), None);
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(presentation.backward_compatible_core(), Some(false));
  assert_eq!(presentation.core_substream_index(), None);
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(speakers(&mapped), [FrontLeft, FrontRight]);
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("LBR"), Some("2")));
}

#[test]
fn reads_the_specific_box() {
  let mapped = verify::<DtsHeader>(Format::ConfigurationBox, "dts/specific-box");
  let fields = details(&mapped);
  assert_eq!(fields.sampling_frequency(), Some(48_000));
  assert_eq!(fields.maximum_bit_rate(), Some(0));
  assert_eq!(fields.average_bit_rate(), Some(3_000_000));
  assert_eq!(fields.pcm_sample_depth(), Some(24));
  assert_eq!(fields.frame_duration(), Some(0));
  assert_eq!(fields.stream_construction(), Some(14));
  assert_eq!(fields.core_low_frequency_effects(), Some(true));
  assert_eq!(fields.core_layout(), Some(9));
  assert_eq!(fields.core_size(), Some(1006));
  assert_eq!(fields.stereo_downmix(), Some(false));
  assert_eq!(fields.representation_type(), Some(0));
  assert_eq!(fields.channel_layout(), Some(0x004f));
  assert_eq!(fields.multiple_assets(), Some(false));
  assert_eq!(fields.low_bit_rate_duration_modifier(), Some(false));
  assert_eq!(fields.reserved_box_present(), Some(false));
  assert_eq!(fields.reserved(), Some(0));
  // `DTSSamplingFrequency` is a maximum, so the stream's rate comes from its container (field guide section 5.5).
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(mapped.audio.channel_count, Some(8));
  assert_eq!(mapped.audio.bit_depth, Some(24));
  assert_eq!(mapped.audio.bit_rate, Some(3_000_000));
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("Core+XLL"), Some("14")));
}
