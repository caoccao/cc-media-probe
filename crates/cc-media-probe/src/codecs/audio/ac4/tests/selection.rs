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

//! ETSI TS 103 190-2 V1.3.1, section 4.8.2 and annex E sections E.6 to E.11: the stream's sampling frequency, channels,
//! codecs parameter, bit rate and immersive signaling, which the presentations that a decoder may select give where
//! they agree (the maintainer's choices at plan Phase 4, task 5, part 5d).

use super::super::super::record::Fields;
use super::super::super::tests::{assemble, read};
use super::super::{Ac4Header, Format, codec_string};
use super::support::{Group, Presentation, dsi, speakers, version_one, whole};
use crate::Limits;
use crate::Rational;
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;
use crate::model::ImmersiveKind;
use crate::model::Speaker::{FrontLeft, FrontRight, TopSideLeft, TopSideRight};

/// The codecs parameter of `bytes`, read whole.
fn parameter(bytes: &[u8]) -> Option<String> {
  let (Assembled::Parsed(header), _) = read::<Ac4Header>(Format::ConfigurationBox, bytes) else {
    panic!()
  };
  codec_string(&header)
}

#[test]
fn leaves_out_a_presentation_that_its_filter_disables() {
  let disabled = Presentation {
    compatibility: 3,
    enabled: Some(false),
    channels: Some((1, 0x1)),
    groups: vec![Group::channels(1, 0x1)],
    ..Presentation::default()
  };
  let enabled = Presentation {
    enabled: Some(true),
    ..Presentation::default()
  };
  let bytes = version_one(&[disabled, enabled]);
  let (_, mapped) = whole(&bytes);
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(parameter(&bytes).as_deref(), Some("ac-4.02.01.01"));
}

#[test]
fn gives_each_value_only_where_the_presentations_agree() {
  let stereo = Presentation {
    channels: Some((1, 0x1)),
    groups: vec![Group::channels(0, 0x1)],
    ..Presentation::default()
  };
  let bytes = version_one(&[Presentation::default(), stereo]);
  let (_, mapped) = whole(&bytes);
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(parameter(&bytes).as_deref(), Some("ac-4.02.01.01"));
  let compatible = Presentation {
    compatibility: 2,
    ..Presentation::default()
  };
  let bytes = version_one(&[Presentation::default(), compatible]);
  assert_eq!(parameter(&bytes), None);
  assert_eq!(whole(&bytes).1.audio.channel_count, Some(6));
  // Objects alone have no fixed speaker count.
  let objects = Presentation {
    channels: None,
    groups: vec![Group::objects(0, true, false)],
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[objects]));
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  // No presentation that a decoder may select: no value.
  let disabled = Presentation {
    enabled: Some(false),
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[disabled]));
  assert_eq!((mapped.audio.sample_rate, mapped.audio.channel_count), (None, None));
}

#[test]
fn raises_a_base_of_48_kilohertz_by_the_multiplier_on_which_the_substreams_agree() {
  for (multiplier, hertz) in [(0, 48_000), (1, 96_000), (2, 192_000)] {
    let presentation = Presentation {
      groups: vec![Group::channels(multiplier, 0x47)],
      ..Presentation::default()
    };
    let (_, mapped) = whole(&version_one(&[presentation]));
    assert_eq!(mapped.audio.sample_rate, Rational::new(hertz, 1), "{multiplier}");
  }
  let mixed = Presentation {
    configuration: 1,
    groups: vec![Group::channels(1, 0x47), Group::channels(0, 0x2)],
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[mixed]));
  assert_eq!(mapped.audio.sample_rate, None);
  let (_, mapped) = whole(&dsi(2, 0, 13, (0, 0), &[Presentation::default().wrapped()]));
  assert_eq!(mapped.audio.sample_rate, Rational::new(44_100, 1));
}

#[test]
fn signals_immersive_audio_with_the_kinds_that_the_fields_show() {
  let immersive = |channels: Option<(u64, u64)>, group: Group| Presentation {
    channels,
    groups: vec![group],
    indicators: Some((false, true, None)),
    ..Presentation::default()
  };
  // Intermediate spatial format objects, without dynamic objects.
  let (_, mapped) = whole(&version_one(&[immersive(None, Group::objects(0, false, true))]));
  let signaling = mapped.audio.immersive.unwrap();
  assert_eq!(signaling.kinds(), [ImmersiveKind::IntermediateSpatialFormat]);
  // A stereo presentation shows no kind, and the indicator still signals immersive audio.
  let (_, mapped) = whole(&version_one(&[immersive(Some((1, 0x1)), Group::channels(0, 0x1))]));
  assert_eq!(mapped.audio.immersive.unwrap().kinds(), []);
  // Channel group 8, reserved, is read as group 7, the top side pair (table A.27, note 3).
  let top = immersive(Some((1, 0x101)), Group::channels(0, 0x101));
  let (_, mapped) = whole(&version_one(&[top]));
  assert_eq!(speakers(&mapped), [FrontLeft, FrontRight, TopSideLeft, TopSideRight]);
  assert_eq!(mapped.audio.immersive.unwrap().kinds(), [ImmersiveKind::HeightChannels]);
  // A disabled immersive presentation signals nothing, and neither does one without the indicator.
  let mut disabled = immersive(None, Group::objects(0, true, false));
  disabled.enabled = Some(false);
  let (_, mapped) = whole(&version_one(&[disabled, Presentation::default()]));
  assert_eq!(mapped.audio.immersive, None);
}

#[test]
fn gives_the_bit_rate_of_a_constant_rate_alone() {
  let presentations = [Presentation::default().wrapped()];
  let (_, mapped) = whole(&dsi(2, 1, 2, (1, 192_000), &presentations));
  assert_eq!(mapped.audio.bit_rate, Some(192_000));
  for rate in [(1, 0), (2, 192_000), (3, 192_000), (0, 192_000)] {
    let (_, mapped) = whole(&dsi(2, 1, 2, rate, &presentations));
    assert_eq!(mapped.audio.bit_rate, None, "{rate:?}");
  }
}

#[test]
fn gives_no_value_of_the_presentations_before_the_header_is_read_whole() {
  // The work units cut the reading in the second presentation, after the first was read whole.
  let bytes = version_one(&[Presentation::default(), Presentation::default()]);
  let limits = Limits::new().with_work_units(40);
  let (ending, header) = assemble::<Ac4Header>(Format::ConfigurationBox, Framing::Packet, &bytes, &[&bytes], &limits);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }));
  let mapped = header
    .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  assert_eq!(super::support::details(&mapped).presentations().len(), 2);
  assert_eq!((mapped.audio.sample_rate, mapped.audio.channel_count), (None, None));
}
