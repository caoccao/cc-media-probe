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

//! Parser contract (plan section 7.4), direct fixture assertions and header-specific edge cases.

use cc_media_probe_testkit::fixture::Fixture;

use super::{
  alac::{AlacHeader, Format as Alac},
  opus::{Format as Opus, OpusHeader},
  pcm::{Format as Pcm, PcmHeader},
  record::{Fields, Mapped, Parser},
  vorbis::VorbisHeader,
};
use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::details::CodecDetails;
use crate::fuzzing_entry_points::{Target, encode, run};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::{ByteOrder, SampleEncoding, Speaker};
use crate::{Limits, Rational};

pub(super) fn fixture(name: &str) -> Vec<u8> {
  let fixture = Fixture::load(name).unwrap();
  let seed = fixture.seeds().into_iter().next().unwrap();
  let target = Target::from_name(&seed.route.target).unwrap();
  let form = seed.route.representation.as_deref();
  for end in 0..=seed.bytes.len() {
    let mut context = seed.route.context.clone();
    let length = context.len();
    context[length.checked_sub(4).unwrap()..].copy_from_slice(&u32::try_from(end).unwrap().to_be_bytes());
    let input = encode(target, form, &context, seed.file_name, &seed.bytes[..end]).unwrap();
    let reached = run(target, &input);
    assert_eq!(reached.parser(), Some(target.parser()));
    assert_ne!(reached.outcome(), "mismatch", "{name} at {end}");
    if end == seed.bytes.len() {
      assert_eq!(reached.outcome(), seed.route.outcome);
    }
  }
  seed.bytes.to_vec()
}

pub(super) fn read<Header: Fields>(format: Header::Format, bytes: &[u8]) -> (Assembled<Header, ()>, Mapped) {
  let input = (Framing::Packet, format);
  let context = Context {
    packet_length: Some(bytes.len()),
  };
  let result = Parser::<Header>::parse(input, context, bytes, Header::default(), true);
  assert!(result.examined <= bytes.len());
  let ending = match result.outcome {
    Outcome::Parsed(fields) => Assembled::Parsed(fields),
    Outcome::PartiallyParsedByDesign(()) => Assembled::PartiallyParsedByDesign(()),
    Outcome::NeedsMoreBytes { total } => {
      assert!(total.unwrap() > bytes.len());
      Assembled::Ended {
        reason: Reason::of_kind(ReasonKind::TruncatedInput),
        fields: result.established.has_fields(),
        attempted: !bytes.is_empty(),
      }
    }
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    Outcome::NoHeaderPresent => panic!("a record has a single header"),
  };
  let mapped = result
    .established
    .mapped(&ending, bytes, &mut Budget::new(&Limits::new()), 3)
    .unwrap();
  #[cfg(feature = "serde")]
  {
    let serialized = serde_json::to_string(&mapped.details).unwrap();
    let decoded: CodecDetails =
      serde_json::from_str(&serialized).unwrap_or_else(|error| panic!("{serialized}: {error}"));
    assert_eq!(decoded, mapped.details);
    assert!(decoded.fits_status(&ending.status()), "{serialized}");
  }
  (ending, mapped)
}

pub(super) fn deliver<Header: Fields + std::fmt::Debug>(
  format: Header::Format,
  framing: Framing,
  bytes: &[u8],
  pieces: &[&[u8]],
  limits: &Limits,
) -> Assembled<Header, ()> {
  assemble::<Header>(format, framing, bytes, pieces, limits).0
}

pub(super) fn assemble<Header: Fields>(
  format: Header::Format,
  framing: Framing,
  bytes: &[u8],
  pieces: &[&[u8]],
  limits: &Limits,
) -> (Assembled<Header, ()>, Header) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Parser<Header>>::new((framing, format));
  let length = (framing == Framing::Packet).then_some(bytes.len());
  if assembler.start_packet(&mut budget, length) {
    for (index, piece) in pieces.iter().enumerate() {
      let last = index.saturating_add(1) == pieces.len();
      if !assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last) {
        break;
      }
    }
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().unwrap().clone(), *assembler.established())
}

/// Every two- and three-piece split, all one-byte deliveries and every cut, with both enclosing boundaries.
pub(super) fn verify<Header: Fields + std::fmt::Debug>(format: Header::Format, name: &str) -> Mapped {
  let bytes = fixture(name);
  assert!(std::mem::size_of::<Header>() <= Header::CHARGE, "{name}");
  let (whole, mapped) = read::<Header>(format, &bytes);
  let parsed = matches!(whole, Assembled::Parsed(_));
  let partial = whole == Assembled::PartiallyParsedByDesign(());
  assert!(parsed || partial, "{name}");
  assert!(mapped.findings.is_empty(), "{name} {:?}", mapped.findings);
  let limits = Limits::new();
  for framing in [Framing::Packet, Framing::Stream] {
    let assembled = |pieces: &[&[u8]]| deliver::<Header>(format, framing, &bytes, pieces, &limits);
    let single_bytes = bytes.chunks(1).collect::<Vec<_>>();
    assert_eq!(assembled(&single_bytes), whole);
    let exact = limits
      .clone()
      .with_header_bytes_per_stream(u64::try_from(Header::CHARGE.checked_add(bytes.len()).unwrap()).unwrap());
    for deliveries in [&[bytes.as_slice()][..], single_bytes.as_slice()] {
      assert_eq!(
        deliver::<Header>(format, framing, &bytes, deliveries, &exact),
        whole,
        "{name}"
      );
    }
    for first in 0..=bytes.len() {
      assert_eq!(assembled(&[&bytes[..first], &bytes[first..]]), whole, "{name} {first}");
      for second in first..=bytes.len() {
        assert_eq!(
          assembled(&[&bytes[..first], &bytes[first..second], &bytes[second..]]),
          whole
        );
      }
      let cut = &bytes[..first];
      let (expected, _) = read::<Header>(format, cut);
      let pieces = cut.chunks(1).collect::<Vec<_>>();
      assert_eq!(
        deliver::<Header>(format, framing, cut, &pieces, &limits),
        expected,
        "{name} {first}"
      );
    }
    let small = limits
      .clone()
      .with_header_bytes_per_stream(u64::try_from(Header::CHARGE.saturating_add(1)).unwrap());
    assert!(matches!(
      deliver::<Header>(format, framing, &bytes, &[&bytes], &small),
      Assembled::Ended { .. }
    ));
    let refused = limits.clone().with_work_units(0);
    assert!(matches!(
      deliver::<Header>(format, framing, &bytes, &[&bytes], &refused),
      Assembled::Ended { .. }
    ));
  }
  mapped
}

#[test]
fn opus_headers_use_the_output_clock_and_distinguish_mapping_tables() {
  for (name, family, channels) in [
    ("stereo", 0, 2),
    ("surround", 1, 6),
    ("components", 2, 6),
    ("matrix", 3, 4),
    ("unassigned", 255, 2),
  ] {
    let mapped = verify::<OpusHeader>(Opus::Identification, &format!("opus/{name}"));
    let CodecDetails::Opus(details) = mapped.details else {
      panic!()
    };
    assert_eq!(details.version(), Some(1));
    assert_eq!(details.pre_skip(), Some(312));
    assert_eq!(details.input_sample_rate(), Some(44100));
    assert_eq!(details.output_gain(), Some(-256));
    assert_eq!(details.channel_mapping_family(), Some(family));
    assert_eq!(mapped.audio.sample_rate, Rational::new(48000, 1));
    assert_eq!(mapped.audio.encoder_delay, Some(312));
    assert_eq!(mapped.audio.channel_count, Some(channels));
    if family == 255 {
      assert!(mapped.audio.channel_layout.is_none());
      continue;
    }
    let layout = mapped.audio.channel_layout.unwrap();
    if family == 2 || family == 3 {
      let convention = layout.ambisonics().unwrap();
      assert_eq!(convention.order(), 1);
      assert_eq!(convention.normalization().as_str(), "sn3d");
      assert_eq!(convention.channel_ordering().as_str(), "acn");
      assert_eq!(layout.channels()[3].ambisonic_component(), Some(3));
    }
    match family {
      0 => assert_eq!(details.stream_count(), None),
      1 => assert_eq!(details.channel_mapping().unwrap(), [0, 4, 1, 2, 3, 5]),
      2 => assert_eq!(layout.channels()[4].speaker(), Some(&Speaker::FrontLeft)),
      3 => {
        assert_eq!(details.channel_mapping(), None);
        assert_eq!(details.demixing_matrix_rows(), Some(4));
        assert_eq!(details.demixing_matrix_columns(), Some(2));
      }
      _ => panic!(),
    }
  }
  let mapped = verify::<OpusHeader>(Opus::Configuration, "opus/configuration");
  let CodecDetails::Opus(details) = mapped.details else {
    panic!()
  };
  assert_eq!(details.configuration_version(), Some(0));
  assert_eq!(details.input_sample_rate(), Some(48000));
  assert_eq!(details.pre_skip(), Some(3840));
  assert_eq!(details.output_gain(), Some(-256));
  assert_eq!(mapped.audio.encoder_delay, None);
}

#[test]
fn vorbis_keeps_signed_hints_separate_and_assigns_every_standard_order() {
  let mapped = verify::<VorbisHeader>((), "vorbis/identification");
  let CodecDetails::Vorbis(details) = mapped.details else {
    panic!()
  };
  assert_eq!(details.audio_channels(), Some(6));
  assert_eq!(details.audio_sample_rate(), Some(48000));
  assert_eq!(details.bit_rate_minimum(), Some(0));
  assert_eq!(details.bit_rate_maximum(), Some(-1));
  assert_eq!(details.bit_rate_nominal(), Some(128_000));
  assert_eq!(details.block_size_zero(), Some(8));
  assert_eq!(details.block_size_one(), Some(11));
  assert_eq!(details.framing_flag(), Some(true));
  assert_eq!(mapped.audio.bit_rate, None);
  let mut bytes = fixture("vorbis/identification");
  for channels in 1..=9 {
    bytes[11] = channels;
    let audio = read::<VorbisHeader>((), &bytes).1.audio;
    assert_eq!(audio.channel_count, Some(u64::from(channels)));
    assert_eq!(
      audio.channel_layout.as_ref().map(|layout| layout.channels().len()),
      (channels <= 8).then_some(usize::from(channels))
    );
  }
  bytes[11..16].fill(0);
  bytes[28..].copy_from_slice(&[0x5e, 0]);
  let bad = read::<VorbisHeader>((), &bytes).1;
  assert_eq!(bad.findings.len(), 4);
  assert_eq!(bad.audio.sample_rate, None);
  assert_eq!(bad.audio.channel_count, None);
  assert_eq!(read::<VorbisHeader>((), b"\x03").0, Assembled::Malformed);
  bytes[7] = 1;
  assert_eq!(read::<VorbisHeader>((), &bytes).0, Assembled::UnsupportedVersion);
  let mut huge = fixture("vorbis/identification");
  huge.resize(100_000, 0);
  let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(VorbisHeader::CHARGE + 30).unwrap());
  assert!(matches!(
    deliver::<VorbisHeader>((), Framing::Packet, &huge, &[&huge], &limits),
    Assembled::Parsed(_)
  ));
}

#[test]
fn apple_cookies_preserve_layout_order_and_unknown_rates() {
  for (format, name, count) in [
    (Alac::Cookie, "alac/stereo", 2),
    (Alac::Cookie, "alac/layout", 6),
    (Alac::Legacy, "alac/legacy", 1),
  ] {
    let mapped = verify::<AlacHeader>(format, name);
    let CodecDetails::Alac(details) = mapped.details else {
      panic!()
    };
    assert_eq!(details.frame_length(), Some(4096));
    assert_eq!(details.maximum_frame_bytes(), Some(8192));
    assert_eq!(details.maximum_run(), Some(255));
    assert_eq!(details.bit_depth(), Some(24));
    assert_eq!(mapped.audio.bit_rate, Some(1_000_000));
    assert_eq!(mapped.audio.sample_rate, Rational::new(44100, 1));
    assert_eq!(mapped.audio.channel_count, Some(count));
    let layout = mapped.audio.channel_layout.unwrap();
    if count == 6 {
      assert_eq!(layout.channels()[0].speaker(), Some(&Speaker::FrontCenter));
      assert_eq!(layout.channels()[3].speaker(), Some(&Speaker::BackLeft));
    }
  }
  let mut bytes = fixture("alac/layout");
  bytes[5] = 33;
  bytes[16..20].fill(0);
  bytes[39] = 4;
  bytes[40] = 1;
  let invalid = read::<AlacHeader>(Alac::Cookie, &bytes).1;
  assert_eq!(invalid.audio.bit_rate, None);
  assert_eq!(invalid.audio.bit_depth, None);
  assert_eq!(invalid.audio.channel_layout, None);
  assert_eq!(invalid.findings.len(), 3);
  assert_eq!(
    read::<AlacHeader>(Alac::Cookie, &bytes[..24]).1.audio.channel_layout,
    None
  );
  bytes[27] = 8;
  assert_eq!(read::<AlacHeader>(Alac::Cookie, &bytes).0, Assembled::Malformed);
  bytes[4] = 1;
  assert_eq!(
    read::<AlacHeader>(Alac::Cookie, &bytes).0,
    Assembled::UnsupportedVersion
  );
  let mut legacy = fixture("alac/legacy");
  legacy[20] = 1;
  assert_eq!(
    read::<AlacHeader>(Alac::Legacy, &legacy).0,
    Assembled::UnsupportedVersion
  );
}

#[test]
fn wave_uses_valid_precision_for_linear_formats_and_keeps_exact_extension_bytes() {
  for (name, encoding, depth) in [
    ("wave", SampleEncoding::Integer, Some(16)),
    ("float", SampleEncoding::FloatingPoint, Some(32)),
    ("a-law", SampleEncoding::ALaw, None),
    ("mu-law", SampleEncoding::MuLaw, None),
    ("extensible", SampleEncoding::Integer, Some(20)),
  ] {
    let mapped = verify::<PcmHeader>(Pcm::Wave, &format!("pcm/{name}"));
    let CodecDetails::Pcm(details) = mapped.details else {
      panic!()
    };
    assert_eq!(details.channels(), Some(2));
    assert_eq!(details.samples_per_second(), Some(48000));
    assert_eq!(mapped.audio.sample_rate, Rational::new(48000, 1));
    assert_eq!(mapped.audio.bit_depth, depth);
    let format = mapped.audio.sample_format.unwrap();
    assert_eq!(format.encoding(), &encoding);
    if depth.is_none() {
      assert_eq!((format.byte_order(), format.is_signed()), (None, None));
    }
    if name == "extensible" {
      assert_eq!(details.extra_format_bytes().unwrap(), &fixture("pcm/extensible")[18..]);
      assert_eq!(details.subformat().unwrap()[0], 1);
      assert_eq!(
        mapped.audio.channel_layout.unwrap().channels()[1].speaker(),
        Some(&Speaker::FrontRight)
      );
    }
  }
}

#[test]
fn sound_descriptions_and_configuration_boxes_supply_exact_clocks_and_formats() {
  for (name, format, depth, encoding, order) in [
    (
      "twos",
      Pcm::Sound(*b"twos"),
      16,
      SampleEncoding::Integer,
      Some(ByteOrder::BigEndian),
    ),
    ("in24", Pcm::Sound(*b"in24"), 24, SampleEncoding::Integer, None),
    (
      "linear",
      Pcm::Sound(*b"lpcm"),
      24,
      SampleEncoding::Integer,
      Some(ByteOrder::BigEndian),
    ),
    (
      "integer",
      Pcm::Configuration(*b"ipcm"),
      24,
      SampleEncoding::Integer,
      Some(ByteOrder::LittleEndian),
    ),
    (
      "floating",
      Pcm::Configuration(*b"fpcm"),
      64,
      SampleEncoding::FloatingPoint,
      Some(ByteOrder::BigEndian),
    ),
  ] {
    let mapped = verify::<PcmHeader>(format, &format!("pcm/{name}"));
    let CodecDetails::Pcm(details) = mapped.details else {
      panic!()
    };
    let sample = mapped.audio.sample_format.unwrap();
    assert_eq!(mapped.audio.bit_depth, Some(depth));
    assert_eq!(sample.encoding(), &encoding);
    assert_eq!(sample.byte_order(), order.as_ref());
    if let Pcm::Sound(code) = format {
      assert_eq!(details.data_format(), Some(code));
      assert_eq!(
        mapped.audio.sample_rate,
        Rational::new(if name == "linear" { 48000 } else { 44100 }, 1)
      );
      assert_eq!(mapped.audio.channel_count, Some(2));
    } else {
      assert_eq!(details.pcm_sample_size().map(u64::from), Some(depth));
      assert_eq!(mapped.audio.sample_rate, None);
    }
  }
}

#[test]
fn opus_validates_mapping_indexes_families_versions_and_exact_extents() {
  let mut bytes = fixture("opus/configuration");
  bytes[10] = 3;
  let mapped = read::<OpusHeader>(Opus::Configuration, &bytes).1;
  let CodecDetails::Opus(details) = mapped.details else {
    panic!()
  };
  assert_eq!(details.demixing_matrix_rows(), None);
  assert_eq!(details.channel_mapping().unwrap(), [0, 1]);
  assert_eq!(mapped.audio.channel_layout, None);
  bytes[10] = 1;
  bytes[14] = 2;
  bytes[2] = 0;
  let mapped = read::<OpusHeader>(Opus::Configuration, &bytes).1;
  assert_eq!(mapped.findings.len(), 2);
  assert_eq!(mapped.audio.channel_layout, None);
  bytes[0] = 1;
  assert_eq!(
    read::<OpusHeader>(Opus::Configuration, &bytes).0,
    Assembled::UnsupportedVersion
  );
  let mut identification = fixture("opus/stereo");
  identification[9] = 3;
  let bad = read::<OpusHeader>(Opus::Identification, &identification).1;
  assert_eq!(bad.audio.channel_count, None);
  assert_eq!(bad.findings.len(), 1);
  identification.push(0);
  assert_eq!(
    read::<OpusHeader>(Opus::Identification, &identification).0,
    Assembled::Malformed
  );
  identification[8] = 15;
  assert!(matches!(
    read::<OpusHeader>(Opus::Identification, &identification).0,
    Assembled::Parsed(_)
  ));
  identification[8] = 16;
  assert_eq!(
    read::<OpusHeader>(Opus::Identification, &identification).0,
    Assembled::UnsupportedVersion
  );
  let mut unmapped = fixture("opus/unassigned");
  for (streams, coupled) in [(0, 0), (1, 2), (255, 1)] {
    unmapped[19] = streams;
    unmapped[20] = coupled;
    assert_eq!(read::<OpusHeader>(Opus::Identification, &unmapped).1.findings.len(), 1);
  }
  let mut matrix = fixture("opus/matrix");
  matrix[9] = 2;
  matrix.truncate(29);
  assert_eq!(
    read::<OpusHeader>(Opus::Identification, &matrix).1.audio.channel_layout,
    None
  );
  matrix.truncate(28);
  assert!(matches!(
    read::<OpusHeader>(Opus::Identification, &matrix).0,
    Assembled::Ended { .. }
  ));
}

#[test]
fn a_matrix_only_needs_room_and_work_for_the_header_in_stream_mode() {
  let mut bytes = fixture("opus/matrix");
  bytes[9] = 100;
  bytes.resize(21 + 100 * 2 * 2, 0);
  let input = (Framing::Stream, Opus::Identification);
  let whole = Parser::<OpusHeader>::parse(input, Context::default(), &bytes, OpusHeader::default(), true);
  assert_eq!(whole.examined, 21);
  let limits = Limits::new()
    .with_work_units(21)
    .with_header_bytes_per_stream(u64::try_from(OpusHeader::CHARGE + 21).unwrap());
  let deliver_matrix = |data: &[u8]| deliver::<OpusHeader>(input.1, input.0, data, &[data], &limits);
  assert_eq!(deliver_matrix(&bytes), Assembled::Parsed(whole.established));
  bytes.pop();
  assert!(matches!(deliver_matrix(&bytes), Assembled::Ended { fields: true, .. }));
}
