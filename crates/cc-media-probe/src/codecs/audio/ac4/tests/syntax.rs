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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.6 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to
//! E.4b: each branch of the syntax, and what the details keep of it.

use super::super::super::writer::Writer;
use super::support::{Group, Presentation, codes, details, dsi, part_one, speakers, version_one, whole, wrap};
use crate::Rational;
use crate::codecs::Assembled;
use crate::model::Speaker::{FrontCenter, FrontLeft, FrontRight, SideLeft, SideRight};

#[test]
fn reads_a_later_version_of_the_decoder_specific_information_as_unsupported() {
  // A decoder discontinues parsing at an `ac4_dsi_version` above 1 (TS 103 190-2 table E.6).
  let (ending, mapped) = whole(&[0b0100_0000, 0, 0, 0]);
  assert_eq!(ending, Assembled::UnsupportedVersion);
  let fields = details(&mapped);
  assert_eq!(fields.dsi_version(), Some(2));
  assert_eq!(fields.bitstream_version(), None);
  assert_eq!(fields.presentations(), []);
  assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
}

#[test]
fn reads_the_program_identifiers_of_a_bitstream_version_above_one() {
  let mut writer = Writer::default();
  writer.put(&[(3, 1), (7, 2), (1, 1), (4, 2), (9, 0), (1, 1), (16, 0xbeef), (1, 1)]);
  writer.put(&(0..16).map(|byte| (8, byte)).collect::<Vec<_>>());
  writer.put(&[(2, 0), (32, 0), (32, 0)]).align();
  let (ending, mapped) = whole(&writer.bytes());
  assert!(matches!(ending, Assembled::Parsed(_)));
  let fields = details(&mapped);
  assert_eq!(fields.program_identifier_present(), Some(true));
  assert_eq!(fields.short_program_identifier(), Some(0xbeef));
  assert_eq!(fields.program_unique_identifier_present(), Some(true));
  assert_eq!(
    fields.program_unique_identifier(),
    Some([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])
  );
  // Version 1 states no program identifier.
  let (_, mapped) = whole(&dsi(1, 1, 2, (0, 0), &[]));
  assert_eq!(details(&mapped).program_identifier_present(), None);
  assert_eq!(details(&mapped).bit_rate_mode(), Some(0));
}

#[test]
fn extends_the_presentation_bytes_and_passes_over_the_skip_area() {
  let presentation = Presentation {
    skipped: 300,
    ..Presentation::default()
  };
  let (ending, mapped) = whole(&version_one(&[presentation]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let [presentation] = details(&mapped).presentations() else {
    panic!()
  };
  assert_eq!(presentation.size(), Some(313));
  assert_eq!(mapped.audio.channel_count, Some(6));
}

#[test]
fn skips_a_presentation_of_a_later_version_whose_fields_are_unknown() {
  let later = wrap(2, &[0xff; 4]);
  let bytes = dsi(2, 1, 2, (0, 0), &[Presentation::default().wrapped(), later]);
  let (ending, mapped) = whole(&bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let [_, later] = details(&mapped).presentations() else {
    panic!()
  };
  assert_eq!(
    (later.version(), later.size(), later.configuration()),
    (Some(2), Some(4), None)
  );
  // Its fields are unknown, so the stream's are too (the maintainer's choice at plan Phase 4, task 5, part 5d).
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(mapped.audio.channel_count, None);
}

#[test]
fn reads_every_count_of_substream_groups() {
  for (configuration, count) in [(0, 2), (2, 2), (3, 3), (4, 3), (5, 4)] {
    let presentation = Presentation {
      configuration,
      groups: vec![Group::channels(0, 0x47); count],
      ..Presentation::default()
    };
    let (ending, mapped) = whole(&version_one(&[presentation]));
    assert!(matches!(ending, Assembled::Parsed(_)), "{configuration}");
    let fields = details(&mapped);
    assert_eq!(fields.substream_groups().len(), count, "{configuration}");
    let [presentation] = fields.presentations() else {
      panic!()
    };
    assert_eq!(presentation.multiple_streams(), Some(false));
    let minus_two = (configuration == 5).then(|| u8::try_from(count).unwrap().checked_sub(2).unwrap());
    assert_eq!(presentation.substream_group_count_minus_two(), minus_two);
    assert_eq!(codes(&mapped), Vec::<&str>::new());
  }
}

#[test]
fn reads_a_presentation_of_emdf_substreams_alone_and_leaves_it_out_of_the_stream() {
  let emdf = Presentation {
    configuration: 6,
    emdf: Some(2),
    ..Presentation::default()
  };
  let (ending, mapped) = whole(&version_one(&[Presentation::default(), emdf]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let [_, emdf] = details(&mapped).presentations() else {
    panic!()
  };
  assert_eq!(emdf.configuration(), Some(6));
  assert_eq!(emdf.decoder_compatibility(), None);
  assert_eq!(emdf.bit_rate_present(), Some(false));
  // Its EMDF substreams hold no audio for a decoder to render (the maintainer's choice at plan Phase 4, task 5, part
  // 5d), so the other presentation alone gives the stream's fields.
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
}

#[test]
fn reads_the_alternative_name_and_targets_and_the_extended_identifier() {
  let presentation = Presentation {
    identifier: Some(3),
    emdf: Some(1),
    bit_rate: Some((2, 96_000, 1000)),
    alternative: Some((b"Kids".to_vec(), vec![(1, 7), (3, 2)])),
    indicators: Some((false, false, Some(300))),
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[presentation]));
  let fields = details(&mapped);
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(presentation.identifier_present(), Some(true));
  assert_eq!(presentation.identifier(), Some(3));
  assert_eq!(presentation.bit_rate_present(), Some(true));
  assert_eq!(presentation.bit_rate_mode(), Some(2));
  assert_eq!(presentation.bit_rate(), Some(96_000));
  assert_eq!(presentation.bit_rate_precision(), Some(1000));
  assert_eq!(presentation.alternative(), Some(true));
  assert_eq!(presentation.name(), Some("Kids"));
  assert_eq!(presentation.undecoded_name(), None);
  assert_eq!(presentation.target_count(), Some(2));
  assert_eq!(presentation.dialogue_enhancement(), Some(false));
  assert_eq!(presentation.extended_identifier_present(), Some(true));
  assert_eq!(presentation.extended_identifier(), Some(300));
  let targets: Vec<_> = fields
    .targets()
    .iter()
    .map(|target| (target.decoder_compatibility(), target.device_category()))
    .collect();
  assert_eq!(targets, [(Some(1), Some(7)), (Some(3), Some(2))]);
}

#[test]
fn keeps_a_name_and_a_language_tag_that_are_not_utf_8_as_bytes() {
  let mut group = Group::channels(0, 0x47);
  group.content = Some((1, Some(vec![0xff, 0x65])));
  let presentation = Presentation {
    groups: vec![group],
    alternative: Some((vec![0xc3, 0x28], Vec::new())),
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[presentation]));
  let fields = details(&mapped);
  assert_eq!(fields.presentations()[0].name(), None);
  assert_eq!(fields.presentations()[0].undecoded_name(), Some(&[0xc3, 0x28][..]));
  let [group] = fields.substream_groups() else { panic!() };
  assert_eq!(group.content_classifier(), Some(1));
  assert_eq!(group.language_tag(), None);
  assert_eq!(group.undecoded_language_tag(), Some(&[0xff, 0x65][..]));
}

#[test]
fn reads_a_presentation_of_version_zero_in_the_decoder_specific_information_of_version_one() {
  // `ac4_presentation_v0_dsi()` of a single substream in `ac4_dsi_v1()`: its configuration is 31 and its channel
  // groups give its channels (TS 103 190-2 section E.8).
  let mut writer = Writer::default();
  writer.put(&[(5, 31), (3, 1), (1, 0), (2, 0), (5, 0), (10, 0), (6, 0), (18, 0x7)]);
  writer
    .put(&[(5, 3), (2, 0), (1, 0), (1, 1), (3, 4), (1, 0), (1, 0), (1, 0)])
    .align();
  let bytes = dsi(1, 1, 2, (0, 0), &[wrap(0, &writer.bytes())]);
  let (ending, mapped) = whole(&bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let fields = details(&mapped);
  let [presentation] = fields.presentations() else {
    panic!()
  };
  assert_eq!(
    (presentation.version(), presentation.configuration()),
    (Some(0), Some(31))
  );
  assert_eq!(presentation.channel_groups(), Some(0x7));
  assert_eq!(presentation.high_sampling_frequency(), None);
  let [substream] = fields.substreams() else { panic!() };
  assert_eq!(substream.channel_mode(), Some(3));
  assert_eq!(substream.content_classifier(), Some(4));
  assert_eq!(
    speakers(&mapped),
    [FrontLeft, FrontRight, FrontCenter, SideLeft, SideRight]
  );
}

#[test]
fn gives_a_presentation_of_part_one_channels_only_from_its_one_substream() {
  // One substream of 5.0, a main substream alone (presentation_config 5), and a music and effects substream with a
  // dialogue substream, which withholds the channels (the maintainer's choice at plan Phase 4, task 5, part 5d).
  let (_, mapped) = whole(&part_one(&[(true, 0, &[(3, 0)])]));
  assert_eq!(mapped.audio.channel_count, Some(5));
  let (_, mapped) = whole(&part_one(&[(false, 5, &[(4, 0)])]));
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(
    details(&mapped).presentations()[0].high_sampling_frequency(),
    Some(false)
  );
  let (ending, mapped) = whole(&part_one(&[(false, 0, &[(4, 0), (2, 0)])]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(details(&mapped).substreams().len(), 2);
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  // A presentation of EMDF substreams alone, and one whose substreams are passed over, holds none.
  let (ending, mapped) = whole(&part_one(&[(false, 6, &[]), (true, 0, &[(1, 0)])]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.channel_count, Some(2));
  let (_, mapped) = whole(&part_one(&[(false, 9, &[])]));
  assert_eq!(details(&mapped).substreams(), []);
  assert_eq!(codes(&mapped), ["ac4.presentation_configuration"]);
}
