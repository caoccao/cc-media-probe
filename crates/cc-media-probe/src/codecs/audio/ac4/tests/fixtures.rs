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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.5 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to
//! E.4b: the fixtures, read whole and through every split, delivery and cut.

use super::super::super::tests::verify;
use super::super::{Ac4Header, Format, codec_string};
use super::support::{details, speakers};
use crate::Rational;
use crate::model::ImmersiveKind;
use crate::model::Speaker::{FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight};

#[test]
fn reads_one_presentation_of_five_point_one() {
  let mapped = verify::<Ac4Header>(Format::ConfigurationBox, "ac4/specific-box");
  let fields = details(&mapped);
  assert_eq!(fields.dsi_version(), Some(1));
  assert_eq!(fields.bitstream_version(), Some(2));
  assert_eq!(fields.sampling_frequency_index(), Some(1));
  assert_eq!(fields.frame_rate_index(), Some(2));
  assert_eq!(fields.presentation_count(), Some(1));
  assert_eq!(fields.program_identifier_present(), Some(false));
  assert_eq!(fields.bit_rate_mode(), Some(1));
  assert_eq!(fields.bit_rate(), Some(256_000));
  assert_eq!(fields.bit_rate_precision(), Some(0));
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(presentation.version(), Some(1));
  assert_eq!(presentation.size(), Some(18));
  assert_eq!(presentation.configuration(), Some(31));
  assert_eq!(presentation.decoder_compatibility(), Some(1));
  assert_eq!(presentation.channel_coded(), Some(true));
  assert_eq!(presentation.channel_mode(), Some(4));
  assert_eq!(presentation.channel_groups(), Some(0x47));
  assert_eq!(presentation.core_differs(), Some(false));
  assert_eq!(presentation.filtered(), Some(false));
  assert_eq!(presentation.enabled(), None);
  assert_eq!(presentation.pre_virtualized(), Some(false));
  assert_eq!(presentation.bit_rate_present(), Some(false));
  assert_eq!(presentation.alternative(), Some(false));
  assert_eq!(presentation.dialogue_enhancement(), Some(true));
  assert_eq!(presentation.immersive(), Some(false));
  assert_eq!(presentation.extended_identifier_present(), Some(false));
  let [group] = fields.substream_groups() else { panic!() };
  assert_eq!(group.substreams_present(), Some(true));
  assert_eq!(group.channel_coded(), Some(true));
  assert_eq!(group.substream_count(), Some(1));
  assert_eq!(group.content_classifier(), Some(0));
  assert_eq!(group.language_tag(), Some("en"));
  let [substream] = fields.substreams() else { panic!() };
  assert_eq!(substream.sampling_frequency_multiplier(), Some(0));
  assert_eq!(substream.channel_groups(), Some(0x47));
  assert_eq!(fields.targets(), []);
  assert_eq!(mapped.audio.codec, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(
    speakers(&mapped),
    [FrontLeft, FrontRight, FrontCenter, SideLeft, SideRight, LowFrequency]
  );
  assert_eq!(mapped.audio.bit_rate, Some(256_000));
  assert_eq!(mapped.audio.immersive, None);
}

#[test]
fn reads_the_decoder_specific_information_of_version_zero() {
  let mapped = verify::<Ac4Header>(Format::ConfigurationBox, "ac4/version-zero");
  let fields = details(&mapped);
  assert_eq!(fields.dsi_version(), Some(0));
  assert_eq!(fields.bitstream_version(), Some(0));
  assert_eq!(fields.frame_rate_index(), Some(1));
  assert_eq!(fields.bit_rate_mode(), None);
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(presentation.single_substream(), Some(true));
  assert_eq!(presentation.configuration(), Some(0));
  assert_eq!(presentation.version(), Some(0));
  assert_eq!(presentation.size(), None);
  assert_eq!(presentation.decoder_compatibility(), Some(0));
  assert_eq!(presentation.channel_groups(), None);
  assert_eq!(presentation.pre_virtualized(), Some(false));
  assert_eq!(fields.substream_groups(), []);
  let [substream] = fields.substreams() else { panic!() };
  assert_eq!(substream.channel_mode(), Some(1));
  assert_eq!(substream.content_classifier(), Some(0));
  assert_eq!(substream.language_tag(), Some("de"));
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(mapped.audio.channel_count, Some(2));
  assert_eq!(speakers(&mapped), [FrontLeft, FrontRight]);
  assert_eq!(mapped.audio.bit_rate, None);
}

#[test]
fn reads_two_immersive_presentations_that_agree_on_their_rate_alone() {
  let mapped = verify::<Ac4Header>(Format::ConfigurationBox, "ac4/immersive");
  let fields = details(&mapped);
  assert_eq!(fields.program_identifier_present(), Some(true));
  assert_eq!(fields.short_program_identifier(), Some(0x1234));
  assert_eq!(fields.program_unique_identifier_present(), Some(false));
  assert_eq!(fields.bit_rate_mode(), Some(3));
  let [first, second] = fields.presentations() else {
    panic!()
  };
  assert_eq!(first.identifier(), Some(1));
  assert_eq!(first.channel_mode(), Some(12));
  assert_eq!(first.four_back_channels(), Some(true));
  assert_eq!(first.top_channel_pairs(), Some(2));
  assert_eq!(first.channel_groups(), Some(0x7f));
  assert_eq!(first.core_channel_mode(), Some(1));
  assert_eq!(first.enabled(), Some(true));
  assert_eq!(first.name(), Some("Cinema"));
  assert_eq!(first.target_count(), Some(1));
  assert_eq!(second.identifier(), Some(2));
  assert_eq!(second.channel_coded(), Some(false));
  assert_eq!(second.channel_groups(), None);
  let [target] = fields.targets() else { panic!() };
  assert_eq!(
    (target.decoder_compatibility(), target.device_category()),
    (Some(2), Some(1))
  );
  let [_, objects] = fields.substream_groups() else {
    panic!()
  };
  assert_eq!(objects.channel_coded(), Some(false));
  let [_, substream] = fields.substreams() else { panic!() };
  assert_eq!(substream.advanced_joint_object_coding(), Some(true));
  assert_eq!(substream.bed_objects(), Some(true));
  assert_eq!(substream.dynamic_objects(), Some(true));
  assert_eq!(substream.intermediate_spatial_format_objects(), Some(false));
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.channel_layout, None);
  assert_eq!(mapped.audio.bit_rate, None);
  let immersive = mapped.audio.immersive.as_ref().unwrap();
  assert_eq!(
    immersive.kinds(),
    [ImmersiveKind::HeightChannels, ImmersiveKind::Objects]
  );
}

#[test]
fn gives_the_codecs_parameter_on_which_the_presentations_agree() {
  let bytes = super::super::super::tests::fixture("ac4/specific-box");
  let header = parsed(&bytes);
  assert_eq!(codec_string(&header).as_deref(), Some("ac-4.02.01.01"));
  let bytes = super::super::super::tests::fixture("ac4/version-zero");
  assert_eq!(codec_string(&parsed(&bytes)).as_deref(), Some("ac-4.00.00.00"));
  let bytes = super::super::super::tests::fixture("ac4/immersive");
  assert_eq!(codec_string(&parsed(&bytes)), None);
}

/// The header of `bytes`, read whole.
fn parsed(bytes: &[u8]) -> Ac4Header {
  let (ending, _) = super::super::super::tests::read::<Ac4Header>(Format::ConfigurationBox, bytes);
  let crate::codecs::Assembled::Parsed(header) = ending else {
    panic!()
  };
  header
}
