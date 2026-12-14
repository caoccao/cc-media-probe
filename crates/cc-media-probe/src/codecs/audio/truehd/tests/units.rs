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

//! The Dolby TrueHD high-level bitstream description, sections 3.3 and 4.1 to 4.5, and `dolby-truehd-isobmff` section
//! 2.5: the fixtures, and the access unit that a packet or a stream must hold.

use super::super::super::record::Parser;
use super::super::super::tests::{deliver, fixture, read, verify};
use super::super::{Format, TrueHdHeader};
use super::support::{Unit, codes, details, malformed_at_once, speakers, with_length};
use crate::codecs::audio::record::Fields;
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::fuzzing_entry_points::{Target, run};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::ImmersiveKind;
use crate::model::Speaker::{
  BackLeft, BackRight, FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight,
};
use crate::{Limit, Limits, Rational};

#[test]
fn reads_the_major_synchronization_of_an_access_unit() {
  let stereo = verify::<TrueHdHeader>(Format::AccessUnits, "truehd/stereo");
  let fields = details(&stereo);
  assert_eq!(fields.sample_rate_code(), Some(0));
  assert_eq!(fields.six_channel_multichannel_type(), Some(0));
  assert_eq!(fields.eight_channel_multichannel_type(), Some(0));
  assert_eq!(fields.two_channel_presentation_modifier(), Some(0));
  assert_eq!(fields.six_channel_presentation_modifier(), Some(0));
  assert_eq!(fields.six_channel_presentation_assignment(), Some(1));
  assert_eq!(fields.eight_channel_presentation_modifier(), Some(0));
  assert_eq!(fields.eight_channel_presentation_assignment(), Some(1));
  assert_eq!(fields.flags(), Some(0));
  assert_eq!(fields.variable_rate(), Some(false));
  assert_eq!(fields.peak_data_rate(), Some(1024));
  assert_eq!(fields.substream_count(), Some(1));
  assert_eq!(fields.extended_substream_information(), Some(0));
  assert_eq!(fields.substream_information(), Some(0x14));
  assert_eq!(fields.sixteen_channel_count_minus_one(), None);
  assert_eq!(stereo.audio.codec, None);
  assert_eq!(stereo.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(speakers(&stereo), [FrontLeft, FrontRight]);
  // A constant rate of 1024 sixteenths of a bit per sample period at 48 kHz.
  assert_eq!(stereo.audio.bit_rate, Some(3_072_000));
  assert_eq!(stereo.audio.immersive, None);

  let surround = verify::<TrueHdHeader>(Format::AccessUnits, "truehd/surround");
  assert_eq!(surround.audio.sample_rate, Rational::new(96_000, 1));
  assert_eq!(surround.audio.channel_count, Some(8));
  assert_eq!(
    speakers(&surround),
    [
      FrontLeft,
      FrontRight,
      FrontCenter,
      LowFrequency,
      SideLeft,
      SideRight,
      BackLeft,
      BackRight
    ]
  );
  assert_eq!(details(&surround).variable_rate(), Some(true));
  assert_eq!(surround.audio.bit_rate, None);
}

#[test]
fn reads_a_sixteen_channel_presentation_of_feeds_and_objects() {
  let objects = verify::<TrueHdHeader>(Format::AccessUnits, "truehd/objects");
  let fields = details(&objects);
  assert_eq!(fields.substream_count(), Some(4));
  assert_eq!(fields.substream_information(), Some(0xfc));
  assert_eq!(fields.sixteen_channel_count_minus_one(), Some(15));
  assert_eq!(fields.dynamic_objects_only(), Some(false));
  assert_eq!(fields.low_frequency_effects_present(), None);
  assert_eq!(fields.sixteen_channel_content_description(), Some(5));
  assert_eq!(fields.low_frequency_effects_only(), Some(false));
  assert_eq!(fields.sixteen_channel_assignment(), Some(0x3f));
  assert_eq!(fields.sixteen_channel_intermediate_spatial_format(), None);
  assert_eq!(fields.sixteen_channel_dynamic_object_count_minus_one(), Some(5));
  // The 8-channel presentation gives the channels, and the 16-channel one its immersive signaling.
  assert_eq!(objects.audio.channel_count, Some(8));
  assert_eq!(
    objects.audio.immersive.as_ref().unwrap().kinds(),
    [ImmersiveKind::HeightChannels, ImmersiveKind::Objects]
  );
}

#[test]
fn reads_the_mlp_specific_box() {
  let configured = verify::<TrueHdHeader>(Format::ConfigurationBox, "truehd/specific-box");
  let fields = details(&configured);
  assert_eq!(fields.six_channel_presentation_assignment(), Some(0xf));
  assert_eq!(fields.eight_channel_presentation_assignment(), Some(0xf));
  assert_eq!(fields.peak_data_rate(), Some(3199));
  assert_eq!(fields.flags(), None);
  assert_eq!(fields.variable_rate(), None);
  assert_eq!(configured.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(
    speakers(&configured),
    [FrontLeft, FrontRight, FrontCenter, LowFrequency, SideLeft, SideRight]
  );
  // The box has no `variable_rate`, so its peak gives no bit rate.
  assert_eq!(configured.audio.bit_rate, None);
  let bytes = fixture("truehd/specific-box");
  assert_eq!(
    read::<TrueHdHeader>(Format::ConfigurationBox, &[&bytes[..], &[0]].concat()).0,
    Assembled::Malformed
  );
}

#[test]
fn a_first_access_unit_without_its_major_synchronization_is_malformed() {
  // A minor sync's substream directory follows its first four bytes, where a major sync has `format_sync`.
  let bytes = fixture("truehd/stereo");
  let minor = [&bytes[..4], &bytes[32..]].concat();
  assert_eq!(
    read::<TrueHdHeader>(Format::AccessUnits, &minor).0,
    Assembled::Malformed
  );
  // The DVD-Audio form's `format_sync` ends in 0xBB (field guide F27), which this syntax does not read.
  let mut other = bytes.clone();
  other[7] = 0xbb;
  let (ending, mapped) = read::<TrueHdHeader>(Format::AccessUnits, &other);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).sample_rate_code(), None);
}

#[test]
fn a_wrong_signature_or_check_nibble_is_malformed() {
  let bytes = fixture("truehd/stereo");
  let mut signed = bytes.clone();
  signed[13] = 0x53;
  let (ending, mapped) = read::<TrueHdHeader>(Format::AccessUnits, &signed);
  assert_eq!(ending, Assembled::Malformed);
  // The fields before it stay.
  assert_eq!(details(&mapped).eight_channel_presentation_assignment(), Some(1));
  assert_eq!(details(&mapped).flags(), None);
  let mut checked = bytes.clone();
  checked[0] ^= 0x10;
  assert_eq!(
    read::<TrueHdHeader>(Format::AccessUnits, &checked).0,
    Assembled::Malformed
  );
  // The check covers the substream directory too (section 4.1), whose entry's reserved bit is set here.
  let mut directory = bytes.clone();
  directory[32] ^= 0x10;
  assert_eq!(
    read::<TrueHdHeader>(Format::AccessUnits, &directory).0,
    Assembled::Malformed
  );
  // The CRC is passed over unverified (the maintainer's choice at plan Phase 4, task 5, part 5b).
  let mut crc = bytes;
  crc[30] = 0xff;
  assert!(matches!(
    read::<TrueHdHeader>(Format::AccessUnits, &crc).0,
    Assembled::Parsed(_)
  ));
}

#[test]
fn a_packet_holds_exactly_one_access_unit() {
  let bytes = fixture("truehd/stereo");
  let longer = [&bytes[..], &[0]].concat();
  assert_eq!(
    read::<TrueHdHeader>(Format::AccessUnits, &longer).0,
    Assembled::Malformed
  );
  // A packet's known length decides at `access_unit_length`, before any field.
  let (ending, mapped) = read::<TrueHdHeader>(Format::AccessUnits, &bytes[..40]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).sample_rate_code(), None);
  // A packet of unknown length waits for its end, which must come with the unit's, also where the end comes only after
  // the MLP sync's 34 bytes were read.
  let doubled = [&bytes[..], &bytes[..]].concat();
  for (pieces, parsed) in [
    (vec![&bytes[..]], true),
    (vec![&bytes[..20], &bytes[20..]], true),
    (vec![&bytes[..34], &bytes[34..]], true),
    (vec![&longer[..]], false),
    (vec![&bytes[..34], &bytes[34..40]], false),
    (vec![&longer[..34], &longer[34..]], false),
    (vec![&doubled[..34], &doubled[34..]], false),
    (vec![&doubled[..34], &doubled[34..60], &doubled[60..]], false),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let mut assembler = Assembler::<Parser<TrueHdHeader>>::new((Framing::Packet, Format::AccessUnits));
    assert!(assembler.start_packet(&mut budget, None));
    for (index, piece) in pieces.iter().enumerate() {
      assembler.offer(
        &mut budget,
        &mut NoOptionalMemory,
        piece,
        index.saturating_add(1) == pieces.len(),
      );
    }
    assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
    let ending = assembler.ending().unwrap();
    assert_eq!(matches!(ending, Assembled::Parsed(_)), parsed, "{ending:?}");
    assert_eq!(matches!(ending, Assembled::Malformed), !parsed, "{ending:?}");
  }
}

#[test]
fn a_stream_holds_the_first_access_unit_before_its_end() {
  let bytes = fixture("truehd/stereo");
  let limits = Limits::new();
  let stream = |input: &[u8]| {
    let pieces = input.chunks(1).collect::<Vec<_>>();
    deliver::<TrueHdHeader>(Format::AccessUnits, Framing::Stream, input, &pieces, &limits)
  };
  // The next access unit may follow.
  let next = [&bytes[..], &bytes[..]].concat();
  assert!(matches!(stream(&next), Assembled::Parsed(_)));
  // A stream that ends inside the unit's segments, or inside its sync once its length is read, overruns it.
  assert_eq!(stream(&bytes[..40]), Assembled::Malformed);
  assert_eq!(stream(&bytes[..20]), Assembled::Malformed);
  // One that ends before the length gives no unit.
  assert!(matches!(stream(&bytes[..1]), Assembled::Ended { fields: false, .. }));
}

#[test]
fn the_substream_directory_stays_in_order_and_inside_the_unit() {
  let mut backward = Unit::surround(3, 0x7c);
  backward.directory = vec![0x2012, 0x2009, 0x201b];
  assert_eq!(backward.read().0, Assembled::Malformed);
  let mut beyond = Unit::stereo();
  beyond.directory = vec![0x200a];
  assert_eq!(beyond.read().0, Assembled::Malformed);
  let mut exact = Unit::stereo();
  exact.directory = vec![0x2009];
  assert!(matches!(exact.read().0, Assembled::Parsed(_)));
  // A directory entry with its `extra_substream_word` has a word more, covered by the check.
  let mut extended = Unit::stereo();
  extended.directory = vec![0xa009, 0x0123];
  extended.segments = 18;
  let (ending, mapped) = extended.read();
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), [] as [&str; 0]);
}

#[test]
fn a_unit_or_an_extra_channel_meaning_too_short_for_its_fields_is_malformed() {
  let bytes = fixture("truehd/stereo");
  // A unit of 10 words cannot hold its major sync.
  let mut short = bytes[..20].to_vec();
  short[1] = 0x0a;
  assert_eq!(
    read::<TrueHdHeader>(Format::AccessUnits, &short).0,
    Assembled::Malformed
  );
  // One word of extra channel meaning holds 12 bits after its length, short of the 16-channel fields.
  let unit = Unit::surround(4, 0xfc).with_extra(&[0x0f, 0xff]);
  assert_eq!(unit.read().0, Assembled::Malformed);
}

#[test]
fn a_length_too_short_for_what_the_fields_show_is_malformed_at_once() {
  // Plan section 7.4: as soon as the bytes read establish it, before the fields that the length cannot hold.
  let bytes = fixture("truehd/stereo");
  // Ten words cannot hold a major sync, which its first word shows.
  let short = with_length(&bytes, 10);
  assert!(malformed_at_once(&short[..2]));
  assert!(!malformed_at_once(&bytes[..2]));
  for framing in [Framing::Packet, Framing::Stream] {
    let limits = Limits::new().with_work_units(2);
    let pieces = [&short[..]];
    assert_eq!(
      deliver::<TrueHdHeader>(Format::AccessUnits, framing, &short, &pieces, &limits),
      Assembled::Malformed,
      "{framing:?}"
    );
  }
  // The later fields' lengths have their own test.
}

#[test]
fn a_layout_or_an_immersive_signaling_beyond_the_retained_data_charges_nothing() {
  // The layout's eight positions are charged first, then the immersive kinds: every limit below the whole charge
  // fails with the retained data named and leaves nothing charged.
  let bytes = fixture("truehd/objects");
  let (ending, _) = read::<TrueHdHeader>(Format::AccessUnits, &bytes);
  let Assembled::Parsed(fields) = ending.clone() else {
    panic!()
  };
  let mut whole = Budget::new(&Limits::new());
  fields.mapped(&ending, &bytes, &mut whole, 0).unwrap();
  let charge = whole.usage().retained_data();
  assert!(charge > 0);
  for limit in 0..charge {
    let mut budget = Budget::new(&Limits::new().with_retained_data(limit));
    let mapped = fields.mapped(&ending, &bytes, &mut budget, 0);
    assert_eq!(mapped.err(), Some(Limit::RetainedData), "{limit}");
    assert_eq!(budget.usage().retained_data(), 0, "{limit}");
  }
  let mut exact = Budget::new(&Limits::new().with_retained_data(charge));
  assert!(fields.mapped(&ending, &bytes, &mut exact, 0).is_ok());
}

#[test]
fn one_call_and_single_bytes_agree_on_every_cut_in_both_framing_modes() {
  // The fuzz target's check: one call on the bytes and one-byte deliveries end the same, with the same header, which
  // also holds for an empty stream, which gives no field, for a unit whose length falls short of its directory, which
  // `substreams` shows in the byte that `extended_substream_info` shares, for a 16-channel meaning too short for its
  // fields, which its length shows in the middle of a byte, and for a directory entry with every flag set.
  let target = Target::from_name("truehd_codec").unwrap();
  let stereo = fixture("truehd/stereo");
  let mut flagged = Unit::stereo();
  flagged.directory = vec![0xf009, 0x0123];
  flagged.segments = 18;
  for (form, bytes) in [
    (0, stereo.clone()),
    (0, fixture("truehd/surround")),
    (0, fixture("truehd/objects")),
    (1, fixture("truehd/specific-box")),
    (0, with_length(&stereo, 16)),
    (0, Unit::surround(4, 0xfc).bytes()),
    (0, Unit::surround(4, 0xfc).with_extra(&[0x0f, 0xff]).bytes()),
    (0, flagged.bytes()),
  ] {
    for end in 0..=bytes.len() {
      for framing in [0_u8, 1] {
        let length = if framing == 0 { end } else { 0 };
        let mut input = vec![form, framing];
        input.extend_from_slice(&u32::try_from(length).unwrap().to_be_bytes());
        input.extend_from_slice(&bytes[..end]);
        assert_ne!(run(target, &input).outcome(), "mismatch", "{form} {framing} {end}");
      }
    }
  }
}
