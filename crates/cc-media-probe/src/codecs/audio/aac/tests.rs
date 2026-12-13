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

//! ISO/IEC 14496-3 description sections 2 to 4, RFC 6416 section 7.4.1,
//! ISO/IEC 13818-7 description section 2 and US 7,039,850 B2 columns 4 and 5.

use super::super::{
  record::{Fields, Mapped},
  tests::{assemble, fixture, read, verify},
};
use super::{
  AacHeader,
  Format::{Adts, AudioSpecificConfiguration},
};
use crate::codecs::{Assembled, Framing};
use crate::details::{AacDetails, CodecDetails};
use crate::model::Speaker;
use crate::{Codec, Limits, Rational};
use cc_media_probe_testkit::builder::BitWriter;

fn aac(mapped: &Mapped) -> &AacDetails {
  let CodecDetails::Aac(fields) = &mapped.details else {
    panic!()
  };
  fields
}

fn configuration(fill: impl FnOnce(&mut BitWriter)) -> Vec<u8> {
  let mut writer = BitWriter::most_significant_first();
  fill(&mut writer);
  writer.align_with_zeros();
  writer.into_bytes().unwrap()
}

#[test]
fn explicit_and_implicit_clocks_are_independent() {
  let plain = verify::<AacHeader>(AudioSpecificConfiguration, "aac/low-complexity");
  assert_eq!(plain.audio.sample_rate, Rational::new(44100, 1));
  assert_eq!(plain.audio.output_sample_rate, None);
  assert_eq!(plain.audio.channel_count, Some(2));
  assert_eq!(aac(&plain).implicit_extension_possible(), Some(true));
  assert_eq!(aac(&plain).spectral_band_replication(), None);
  assert_eq!(plain.audio.profile.as_ref().unwrap().name(), Some("AAC LC"));
  for (name, object, core, extension) in [
    ("replication", 5, 2, None),
    ("parametric-stereo", 29, 1, Some(true)),
    ("sync-extension", 2, 1, Some(true)),
  ] {
    let mapped = verify::<AacHeader>(AudioSpecificConfiguration, &format!("aac/{name}"));
    let fields = aac(&mapped);
    assert_eq!(fields.audio_object_type(), Some(object));
    assert_eq!(fields.core_audio_object_type(), (object != 2).then_some(2));
    assert_eq!(fields.extension_identifier(), (object == 2).then_some(0x2b7));
    assert_eq!(fields.extension_audio_object_type(), (object == 2).then_some(5));
    assert_eq!(fields.core_channel_count(), Some(core));
    assert_eq!(fields.spectral_band_replication(), Some(true));
    assert_eq!(fields.parametric_stereo(), extension);
    assert_eq!(fields.implicit_extension_possible(), Some(false));
    assert_eq!(fields.sampling_frequency_index(), Some(6));
    assert_eq!(fields.extension_sampling_frequency_index(), Some(3));
    assert_eq!(mapped.audio.sample_rate, Rational::new(24000, 1));
    assert_eq!(mapped.audio.output_sample_rate, Rational::new(48000, 1));
    assert_eq!(mapped.audio.channel_count, Some(2));
    assert_eq!(
      mapped.audio.profile.as_ref().unwrap().code(),
      Some(object.to_string().as_str())
    );
    assert_eq!(
      mapped.audio.channel_layout.unwrap().channels()[1].speaker(),
      Some(&Speaker::FrontRight)
    );
  }
  let explicit = verify::<AacHeader>(AudioSpecificConfiguration, "aac/explicit-rate");
  let fields = aac(&explicit);
  assert_eq!(fields.sampling_frequency_index(), Some(15));
  assert_eq!(fields.sampling_frequency(), Some(50000));
  assert_eq!(fields.frame_length_flag(), Some(true));
  assert_eq!(fields.depends_on_core_coder(), Some(true));
  assert_eq!(fields.core_coder_delay(), Some(123));
  assert_eq!(fields.extension_flag(), Some(true));
  assert_eq!(fields.extension_flag_3(), Some(false));
  assert_eq!(explicit.audio.sample_rate, Rational::new(50000, 1));
  assert_eq!(explicit.audio.channel_count, Some(6));
  let layout = explicit.audio.channel_layout.unwrap();
  assert_eq!(layout.channels()[0].speaker(), Some(&Speaker::FrontCenter));
  assert_eq!(layout.channels()[5].speaker(), Some(&Speaker::LowFrequency));
}

#[test]
fn a_mono_core_does_not_decide_the_output_when_stereo_is_implicit() {
  for header in [&[0x13, 8][..], &[0x2b, 9, 0x88, 0]] {
    let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, header);
    assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
    assert_eq!(aac(&mapped).core_channel_count(), Some(1));
    assert_eq!(aac(&mapped).implicit_extension_possible(), Some(true));
    assert_eq!(mapped.audio.channel_count, None);
    assert_eq!(mapped.audio.channel_layout, None);
    assert_eq!(
      mapped.audio.output_sample_rate,
      if header.len() == 2 {
        None
      } else {
        Rational::new(48000, 1)
      }
    );
  }
  for present in [false, true] {
    let bytes = configuration(|writer| {
      writer.bits(0x1308, 16).bits(0x2b7, 11).bits(5, 5).flag(present);
      if present {
        writer.bits(15, 4).bits(48000, 24);
      }
      writer.bits(0x548, 11).flag(false);
    });
    let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(aac(&mapped).parametric_stereo(), Some(false));
    assert_eq!(aac(&mapped).spectral_band_replication(), Some(present));
    assert_eq!(aac(&mapped).extension_sampling_frequency(), present.then_some(48000));
    assert_eq!(mapped.audio.channel_count, Some(1));
  }
}

#[test]
fn an_end_after_the_last_required_field_needs_no_repeat_examination() {
  let extension = fixture("aac/sync-extension");
  for bytes in [&extension[..2], &extension[..5], &extension] {
    let (ending, _) = read::<AacHeader>(AudioSpecificConfiguration, bytes);
    let work = u64::try_from(bytes.len()).unwrap();
    let limits = Limits::new().with_work_units(work);
    for split in [2, 5].into_iter().filter(|&split| split <= bytes.len()) {
      let parts = [&bytes[..split], &bytes[split..]];
      let (actual, _) = assemble::<AacHeader>(AudioSpecificConfiguration, Framing::Stream, bytes, &parts, &limits);
      assert_eq!(actual, ending, "{split} of {work}");
    }
  }
}

#[test]
fn a_trailing_identifier_can_leave_fewer_than_five_bits() {
  let extension = configuration(|writer| {
    writer
      .bits(0x1309, 16)
      .flag(false)
      .bits(0x2b7, 11)
      .bits(5, 5)
      .flag(false);
  });
  // The marker fits, but the next type would straddle the end of the record.
  let short = &extension[..4];
  let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, short);
  assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
  assert_eq!(aac(&mapped).extension_identifier(), Some(0x2b7));
  assert_eq!(aac(&mapped).extension_audio_object_type(), None);
  assert_eq!(mapped.audio.channel_count, None);
  for bytes in [short, &extension] {
    let limits = Limits::new().with_work_units(u64::try_from(bytes.len()).unwrap());
    let pieces = [short, &bytes[4..]];
    let (actual, _) = assemble::<AacHeader>(AudioSpecificConfiguration, Framing::Stream, bytes, &pieces, &limits);
    assert_eq!(actual, read::<AacHeader>(AudioSpecificConfiguration, bytes).0);
  }
  let (complete, mapped) = read::<AacHeader>(AudioSpecificConfiguration, &extension);
  assert!(matches!(complete, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.channel_count, Some(1));

  let escape = configuration(|writer| {
    writer.bits(0x1308, 16).bits(0x2b7, 11).bits(31, 5);
  });
  assert!(matches!(
    read::<AacHeader>(AudioSpecificConfiguration, &escape).0,
    Assembled::Ended { fields: true, .. }
  ));
}

fn type_22_configurations(object: u64, channels: u64) -> (Vec<u8>, Vec<u8>) {
  let hierarchical = configuration(|writer| {
    writer
      .bits(object, 5)
      .bits(6, 4)
      .bits(channels, 4)
      .bits(3, 4)
      .bits(22, 5)
      .bits(6, 4);
  });
  let trailing = configuration(|writer| {
    writer
      .bits(0x1310, 16)
      .bits(0x2b7, 11)
      .bits(22, 5)
      .flag(true)
      .bits(3, 4)
      .bits(6, 4);
  });
  (hierarchical, trailing)
}

#[test]
fn the_extension_channel_code_occurs_only_on_the_specified_branch() {
  let (hierarchical, trailing) = type_22_configurations(5, 2);
  for (header, core, extension) in [(&hierarchical, Some(22), None), (&trailing, None, Some(22))] {
    let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, header);
    assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
    assert_eq!(aac(&mapped).core_audio_object_type(), core);
    assert_eq!(aac(&mapped).extension_audio_object_type(), extension);
    assert_eq!(aac(&mapped).extension_channel_configuration(), Some(6));
    assert_eq!(aac(&mapped).core_channel_count(), Some(2));
    assert_eq!(mapped.audio.channel_count, None);
    assert_eq!(mapped.audio.channel_layout, None);
    assert_eq!(mapped.audio.output_sample_rate, Rational::new(48000, 1));
    for end in 0..=header.len() {
      let bytes = &header[..end];
      let expected = read::<AacHeader>(AudioSpecificConfiguration, bytes).0;
      let pieces = bytes.chunks(1).collect::<Vec<_>>();
      let actual = assemble::<AacHeader>(
        AudioSpecificConfiguration,
        Framing::Stream,
        bytes,
        &pieces,
        &Limits::new(),
      );
      assert_eq!(actual.0, expected);
    }
  }
}

#[test]
fn extension_storage_is_independent_of_delivery_boundaries() {
  let ordinary = fixture("aac/sync-extension");
  let unaligned = configuration(|writer| {
    writer
      .bits(0x1309, 16)
      .flag(false)
      .bits(0x2b7, 11)
      .bits(5, 5)
      .flag(true)
      .bits(15, 4)
      .bits(48000, 24)
      .bits(0x548, 11)
      .flag(true);
  });
  for (bytes, minimum) in [(&ordinary, 2), (&unaligned, 4)] {
    let (ending, _) = read::<AacHeader>(AudioSpecificConfiguration, bytes);
    for capacity in 1..=bytes.len() {
      let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(AacHeader::CHARGE + capacity).unwrap());
      let run =
        |parts: &[&[u8]]| assemble::<AacHeader>(AudioSpecificConfiguration, Framing::Stream, bytes, parts, &limits);
      let whole = run(&[bytes]);
      if capacity >= minimum {
        assert_eq!(whole.0, ending, "capacity {capacity}");
      }
      for first in 0..=bytes.len() {
        for second in first..=bytes.len() {
          assert_eq!(
            run(&[&bytes[..first], &bytes[first..second], &bytes[second..]]),
            whole,
            "capacity {capacity}, split {first}/{second}"
          );
        }
      }
      assert_eq!(run(&bytes.chunks(1).collect::<Vec<_>>()), whole);
    }
  }
}

#[test]
fn type_22_overrides_stereo_and_withholds_layout_even_before_its_channel_code() {
  let (hierarchical, trailing) = type_22_configurations(29, 1);
  for bytes in [
    &hierarchical[..],
    &hierarchical[..3],
    &trailing[..4],
    &trailing[..5],
    &trailing,
  ] {
    let (_, mapped) = read::<AacHeader>(AudioSpecificConfiguration, bytes);
    let fields = aac(&mapped);
    assert_eq!(
      fields.core_audio_object_type().or(fields.extension_audio_object_type()),
      Some(22)
    );
    assert_eq!(mapped.audio.channel_count, None);
    assert_eq!(mapped.audio.channel_layout, None);
  }
  let (conflict, _) = type_22_configurations(29, 2);
  let (_, mapped) = read::<AacHeader>(AudioSpecificConfiguration, &conflict);
  assert_eq!(mapped.findings.len(), 1);
  assert_eq!(mapped.audio.channel_count, None);
}

#[test]
fn missing_object_types_are_unknown_while_adts_stays_aac() {
  for bytes in [&[][..], &[0xf8], &[0xff]] {
    let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, bytes);
    assert!(matches!(ending, Assembled::Ended { fields: false, .. }));
    assert_eq!(mapped.audio.codec, Some(Codec::Unknown));
    let CodecDetails::AudioSpecificConfiguration(details) = mapped.details else {
      panic!()
    };
    assert_eq!(details.audio_object_type(), None);
  }
  for format in [Adts, AudioSpecificConfiguration] {
    let (ending, fields) = assemble::<AacHeader>(format, Framing::Stream, &[], &[], &Limits::new());
    assert!(matches!(
      ending,
      Assembled::Ended {
        fields: false,
        attempted: false,
        ..
      }
    ));
    assert_eq!(
      fields.identity(),
      if format == Adts { Codec::Aac } else { Codec::Unknown }
    );
  }
  for bytes in [&[][..], &[0xff]] {
    let (ending, mapped) = read::<AacHeader>(Adts, bytes);
    assert!(matches!(ending, Assembled::Ended { fields: false, .. }));
    assert_eq!(mapped.audio.codec, Some(Codec::Aac));
    assert_eq!(aac(&mapped).mpeg_version(), None);
  }
}

#[test]
fn a_marker_is_only_read_at_the_known_boundary() {
  let extension = fixture("aac/sync-extension");
  for header in [&[0x13, 0][..], &[0x13, 0x09, 0x80], &[0x13, 8, 0]] {
    let bytes = [header, &extension[2..]].concat();
    let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, &bytes);
    assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
    assert_eq!(aac(&mapped).extension_identifier(), None);
    assert_eq!(aac(&mapped).parametric_stereo(), None);
    assert_eq!(mapped.audio.channel_count, None);
  }
  let (ending, cut) = read::<AacHeader>(AudioSpecificConfiguration, &extension[..4]);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }));
  assert_eq!(aac(&cut).extension_audio_object_type(), Some(5));
  assert_eq!(aac(&cut).spectral_band_replication(), None);
  let length = u64::try_from(AacHeader::CHARGE + extension.len()).unwrap();
  for framing in [Framing::Stream, Framing::Packet] {
    let run = |parts: &[&[u8]]| {
      assemble::<AacHeader>(
        AudioSpecificConfiguration,
        framing,
        &extension,
        parts,
        &Limits::new().with_header_bytes_per_stream(length),
      )
    };
    let expected = run(&[&extension]);
    for split in 0..=extension.len() {
      assert_eq!(run(&[&extension[..split], &extension[split..]]), expected);
    }
  }
}

#[test]
fn an_escaped_object_decides_the_codec_and_the_detail_kind() {
  let layer = verify::<AacHeader>(AudioSpecificConfiguration, "aac/layer");
  assert_eq!(layer.audio.codec, Some(Codec::MpegAudio));
  let CodecDetails::MpegAudio(fields) = layer.details else {
    panic!()
  };
  assert_eq!(fields.audio_object_type(), Some(34));
  assert_eq!(fields.channel_configuration(), Some(2));
  assert_eq!(fields.layer(), None);
  let unknown = verify::<AacHeader>(AudioSpecificConfiguration, "aac/unknown");
  assert_eq!(unknown.audio.codec, Some(Codec::Unknown));
  let CodecDetails::AudioSpecificConfiguration(fields) = unknown.details else {
    panic!()
  };
  assert_eq!(fields.audio_object_type(), Some(95));
  assert_eq!(fields.sampling_frequency_index(), Some(4));
  for object in 0..=95_u64 {
    if object == 31 {
      continue;
    }
    let bytes = configuration(|writer| {
      if object < 31 {
        writer.bits(object, 5);
      } else {
        writer.bits(31, 5).bits(object - 32, 6);
      }
      writer.bits(4, 4).bits(2, 4).bits(0, 3);
    });
    let (ending, mapped) = read::<AacHeader>(AudioSpecificConfiguration, &bytes);
    let codec = match object {
      1..=6 | 17 | 19 | 20 | 23 | 29 | 39 => Codec::Aac,
      32..=34 => Codec::MpegAudio,
      _ => Codec::Unknown,
    };
    assert_eq!(mapped.audio.codec, Some(codec), "{object}");
    if !matches!(object, 1..=5 | 29) {
      assert_eq!(ending, Assembled::PartiallyParsedByDesign(()));
    }
  }
}

#[test]
fn transport_protection_ends_before_the_first_raw_block() {
  for (name, protected) in [("adts", false), ("protected", true)] {
    let mapped = verify::<AacHeader>(Adts, &format!("aac/{name}"));
    let fields = aac(&mapped);
    assert_eq!(fields.mpeg_version(), Some(0));
    assert_eq!(fields.layer(), Some(0));
    assert_eq!(fields.protection_absent(), Some(!protected));
    assert_eq!(fields.profile_object_type(), Some(1));
    assert_eq!(fields.channel_configuration(), Some(2));
    assert_eq!(fields.buffer_fullness(), Some(2047));
    assert_eq!(fields.frame_length(), Some(if protected { 43 } else { 35 }));
    assert_eq!(fields.raw_data_blocks_minus_one(), Some(if protected { 2 } else { 0 }));
    assert_eq!(fields.second_block_position(), protected.then_some(10));
    assert_eq!(fields.third_block_position(), protected.then_some(20));
    assert_eq!(fields.fourth_block_position(), None);
    assert_eq!(fields.crc_check(), protected.then_some(0xabcd));
    assert_eq!(mapped.audio.sample_rate, Rational::new(44100, 1));
    assert_eq!(mapped.audio.channel_count, Some(2));
    assert_eq!(mapped.audio.profile.as_ref().unwrap().code(), Some("2"));
  }
  let mut bytes = fixture("aac/protected");
  bytes[6] = 0xfc;
  assert_eq!(aac(&read::<AacHeader>(Adts, &bytes).1).crc_check(), Some(10));
  bytes[6] = 0xff;
  bytes.extend([0x12, 0x34]);
  bytes[11..13].copy_from_slice(&30_u16.to_be_bytes());
  let mapped = read::<AacHeader>(Adts, &bytes).1;
  assert_eq!(aac(&mapped).fourth_block_position(), Some(30));
  assert_eq!(aac(&mapped).crc_check(), Some(0x1234));
  assert_eq!(mapped.findings.len(), 1);
}

#[test]
fn an_impossible_frame_size_is_malformed_at_the_decisive_field() {
  let mut bytes = fixture("aac/protected");
  for (length, end) in [(8, 6), (18, 7)] {
    bytes[4] = length >> 3;
    bytes[5] = length << 5;
    let (ending, mapped) = read::<AacHeader>(Adts, &bytes[..end]);
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(aac(&mapped).frame_length(), Some(length.into()));
    assert_eq!(aac(&mapped).raw_data_blocks_minus_one(), (end == 7).then_some(2));
    assert_eq!(aac(&mapped).second_block_position(), None);
    assert_eq!(mapped.audio, crate::codecs::AudioHeader::default());
  }
  bytes[4] = 19 >> 3;
  bytes[5] = 3 << 5;
  assert!(matches!(
    read::<AacHeader>(Adts, &bytes[..12]).0,
    Assembled::Ended { fields: true, .. }
  ));
  assert_eq!(
    read::<AacHeader>(Adts, &bytes).0,
    Assembled::PartiallyParsedByDesign(())
  );
  bytes[1] = 0;
  assert_eq!(read::<AacHeader>(Adts, &bytes).0, Assembled::Malformed);
}

#[test]
fn forbidden_codes_do_not_supply_clocks_or_guessed_speaker_positions() {
  for index in [12, 13, 14, 15] {
    let mapped = read::<AacHeader>(Adts, &[0xff, 0xff, 0xc0 | (index << 2), 0x80, 1, 0, 0]).1;
    assert_eq!(mapped.findings.len(), 3);
    assert_eq!(mapped.audio.sample_rate, None);
    assert_eq!(mapped.audio.profile, None);
  }
  let reserved = read::<AacHeader>(AudioSpecificConfiguration, &[0x0e, 0x40]).1;
  assert_eq!(reserved.audio.channel_count, None);
  assert_eq!(reserved.findings.len(), 1);
  let conflict = read::<AacHeader>(AudioSpecificConfiguration, &[0x13, 0x40, 0x56, 0xe5, 0x54, 0x88]).1;
  assert_eq!(
    conflict.findings,
    [super::constants::CHANNELS, super::constants::STEREO_CONFLICT]
  );
  assert_eq!(conflict.audio.channel_count, None);
  assert_eq!(conflict.audio.channel_layout, None);
  let invalid = read::<AacHeader>(AudioSpecificConfiguration, &[0xeb, 0x11, 0x88, 0]).1;
  assert_eq!(invalid.audio.channel_count, None);
  assert_eq!(invalid.findings.len(), 1);
}
