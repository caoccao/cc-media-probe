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

//! ETSI TS 103 190-2 V1.3.1 and ETSI TS 103 190-1 V1.4.1: the values that their tables reserve or do not define, each
//! of which warns and keeps the header, the value kept in the details.

use super::super::super::record::{Fields, Mapped, Parser};
use super::super::super::writer::Writer;
use super::super::{Ac4Header, Format};
use super::support::{Group, Presentation, Substream, codes, dsi, offered, part_one, version_one, whole, wrap};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limits, Rational};

#[test]
fn warns_of_a_bitstream_version_that_no_decoder_of_the_edition_decodes() {
  let (ending, mapped) = whole(&dsi(3, 1, 2, (0, 0), &[Presentation::default().wrapped()]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["ac4.bitstream_version"]);
  assert_eq!(mapped.audio.channel_count, Some(6));
}

#[test]
fn warns_of_a_frame_rate_index_that_the_base_sampling_frequency_reserves() {
  let presentations = [Presentation::default().wrapped()];
  for (base, index, warned) in [
    (1, 13, false),
    (1, 14, true),
    (1, 15, true),
    (0, 13, false),
    (0, 2, true),
  ] {
    let (_, mapped) = whole(&dsi(2, base, index, (0, 0), &presentations));
    let expected: &[&str] = if warned { &["ac4.frame_rate_index"] } else { &[] };
    assert_eq!(codes(&mapped), expected, "{base} {index}");
  }
}

#[test]
fn warns_of_a_multiplier_that_the_base_sampling_frequency_does_not_allow() {
  let presentation = Presentation {
    groups: vec![Group::channels(3, 0x47)],
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[presentation]));
  assert_eq!(codes(&mapped), ["ac4.sampling_frequency_multiplier"]);
  assert_eq!(mapped.audio.sample_rate, None);
  let presentation = Presentation {
    groups: vec![Group::channels(1, 0x47)],
    ..Presentation::default()
  };
  let (_, mapped) = whole(&dsi(2, 0, 13, (0, 0), &[presentation.wrapped()]));
  assert_eq!(codes(&mapped), ["ac4.sampling_frequency_multiplier"]);
  assert_eq!(mapped.audio.sample_rate, None);
}

#[test]
fn warns_of_a_reserved_configuration_whose_substream_groups_are_passed_over() {
  let presentation = Presentation {
    configuration: 7,
    groups: Vec::new(),
    ..Presentation::default()
  };
  let (ending, mapped) = whole(&version_one(&[presentation]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["ac4.presentation_configuration"]);
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(mapped.audio.channel_count, Some(6));
}

#[test]
fn warns_of_a_reserved_decoder_compatibility_of_each_presentation_version() {
  for (compatibility, warned) in [(3, false), (4, true), (6, true), (7, false)] {
    let presentation = Presentation {
      compatibility,
      ..Presentation::default()
    };
    let (_, mapped) = whole(&version_one(&[presentation]));
    let expected: &[&str] = if warned { &["ac4.decoder_compatibility"] } else { &[] };
    assert_eq!(codes(&mapped), expected, "{compatibility}");
  }
  // Table 86 of TS 103 190-1 defines 4 for a presentation of version 0 and reserves 5.
  let mut writer = Writer::default();
  writer.put(&[(3, 0), (7, 0), (1, 1), (4, 2), (9, 2)]);
  for compatibility in [4, 5] {
    writer.put(&[
      (1, 1),
      (5, 0),
      (5, 0),
      (3, compatibility),
      (1, 0),
      (2, 0),
      (5, 0),
      (10, 0),
    ]);
    writer.put(&[(5, 1), (2, 0), (1, 0), (1, 0), (1, 0), (1, 0)]).align();
  }
  let (_, mapped) = whole(&writer.bytes());
  assert_eq!(codes(&mapped), ["ac4.decoder_compatibility"]);
}

#[test]
fn warns_of_a_channel_mode_that_no_table_defines() {
  // A presentation's mode of 16 keeps the layout of its channel groups; a substream's of 11 in TS 103 190-1's
  // decoder specific information gives no channels.
  let presentation = Presentation {
    channels: Some((16, 0x47)),
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[presentation]));
  assert_eq!(codes(&mapped), ["ac4.channel_mode"]);
  assert_eq!(mapped.audio.channel_count, Some(6));
  let (_, mapped) = whole(&part_one(&[(true, 0, &[(11, 0)])]));
  assert_eq!(codes(&mapped), ["ac4.channel_mode"]);
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
}

#[test]
fn warns_of_a_language_tag_of_a_reserved_length() {
  for (length, warned) in [(0, true), (1, true), (2, false), (42, false), (43, true)] {
    let mut group = Group::channels(0, 0x47);
    group.content = Some((0, Some(vec![b'a'; length])));
    let presentation = Presentation {
      groups: vec![group],
      ..Presentation::default()
    };
    let (_, mapped) = whole(&version_one(&[presentation]));
    let expected: &[&str] = if warned { &["ac4.language_tag"] } else { &[] };
    assert_eq!(codes(&mapped), expected, "{length}");
  }
}

#[test]
fn warns_of_reserved_bits_that_are_not_zero() {
  let presentation = Presentation {
    reserved: 1,
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[presentation]));
  assert_eq!(codes(&mapped), ["ac4.reserved"]);
  let group = Group {
    coded: true,
    substreams: vec![Substream::Coded {
      multiplier: 0,
      reserved: 0x20,
      groups: 0x47,
    }],
    content: None,
  };
  let presentation = Presentation {
    groups: vec![group],
    ..Presentation::default()
  };
  let (_, mapped) = whole(&version_one(&[presentation]));
  assert_eq!(codes(&mapped), ["ac4.reserved"]);
  assert_eq!(mapped.audio.channel_count, Some(6));
}

/// The ending and the mapping of the first `cut` bytes of the box `bytes`, a packet of their length that ends there.
fn cut(bytes: &[u8], cut: usize) -> (Assembled<Ac4Header, ()>, Mapped) {
  let limits = Limits::new();
  let mut budget = Budget::new(&limits);
  let mut assembler = Assembler::<Parser<Ac4Header>>::new((Framing::Packet, Format::ConfigurationBox));
  assert!(assembler.start_packet(&mut budget, Some(bytes.len())));
  assembler.offer(&mut budget, &mut NoOptionalMemory, &bytes[..cut], false);
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  let ending = assembler.ending().unwrap().clone();
  let mapped = assembler
    .established()
    .mapped(&ending, bytes, &mut Budget::new(&limits), 0)
    .unwrap();
  (ending, mapped)
}

#[test]
fn warns_of_a_reserved_value_of_a_record_read_in_part() {
  // A reserved value warns once read, whatever ends the reading after it: a cut after the byte of a presentation's
  // `md_compat` of 4, after a substream's multiplier that 48 kHz does not allow, or after a substream's channel mode of
  // 11 in TS 103 190-1's decoder specific information, and a stream that a later field shows malformed (the review of
  // plan Phase 4, task 5, part 5d).
  let presentation = Presentation {
    compatibility: 4,
    ..Presentation::default()
  };
  let (ending, mapped) = cut(&version_one(&[presentation]), 15);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(codes(&mapped), ["ac4.decoder_compatibility"]);
  let presentation = Presentation {
    groups: vec![Group::channels(3, 0x47)],
    ..Presentation::default()
  };
  let (ending, mapped) = cut(&version_one(&[presentation]), 24);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(codes(&mapped), ["ac4.sampling_frequency_multiplier"]);
  let (ending, mapped) = cut(&part_one(&[(true, 0, &[(11, 0)])]), 8);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(codes(&mapped), ["ac4.channel_mode"]);
  // `b_presentation_id` makes 5 bits due that 6 bytes cannot hold, after `md_compat` 4.
  let presentation = Presentation {
    compatibility: 4,
    identifier: Some(3),
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..6])]);
  let (ending, _, established) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
  let ending = ending.unwrap();
  assert_eq!(ending, Assembled::Malformed);
  let mapped = established
    .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  assert_eq!(codes(&mapped), ["ac4.decoder_compatibility"]);
}

#[test]
fn warns_of_a_language_tag_of_a_reserved_length_that_its_presentation_cannot_hold() {
  // `n_language_tag_bytes` warns once read, before it makes the tag's bytes due: a presentation whose size cannot hold
  // them is malformed there, and a stream keeps the warning with the fields before it (the second review of plan Phase
  // 4, task 5, part 5d).
  for (length, warned) in [(1, true), (2, false), (43, true)] {
    let mut group = Group::channels(0, 0x47);
    group.content = Some((5, Some(vec![b'a'; length])));
    let presentation = Presentation {
      groups: vec![group],
      ..Presentation::default()
    };
    let body = presentation.body();
    let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..body.len() - length])]);
    let (ending, _, established) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
    let ending = ending.unwrap();
    assert_eq!(ending, Assembled::Malformed, "{length}");
    let mapped = established
      .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
      .unwrap();
    let expected: &[&str] = if warned { &["ac4.language_tag"] } else { &[] };
    assert_eq!(codes(&mapped), expected, "{length}");
    let [group] = super::support::details(&mapped).substream_groups() else {
      panic!()
    };
    assert_eq!((group.content_classifier(), group.language_tag()), (Some(5), None));
  }
}
