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

//! ETSI TS 102 366 sections 4.3 and 4.4, annexes D, E and F: fixture assertions, the walk of an E-AC-3 access unit and
//! the codec that the bit stream decides.

use super::super::{Ac3Header, Format};
use super::support::{changed, codes, speakers};
use crate::codecs::reading::{deliver, fixture, read, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::CodecDetails;
use crate::model::Speaker::{
  BackLeft, BackRight, FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight,
};
use crate::{Codec, Limits, Rational};

#[test]
fn reads_ac3_syncframe_headers_and_the_specific_box() {
  let stereo = verify::<Ac3Header>(Format::Ac3Frames, "ac3/stereo");
  let CodecDetails::Ac3(fields) = &stereo.details else {
    panic!()
  };
  assert_eq!(fields.sample_rate_code(), Some(0));
  assert_eq!(fields.frame_size_code(), Some(8));
  assert_eq!(fields.frame_length(), Some(256));
  assert_eq!(fields.bit_stream_identification(), Some(8));
  assert_eq!(fields.bit_stream_mode(), Some(0));
  assert_eq!(fields.audio_coding_mode(), Some(2));
  assert_eq!(fields.low_frequency_effects(), Some(false));
  assert_eq!(fields.dialogue_normalization(), Some(31));
  assert_eq!(fields.second_dialogue_normalization(), None);
  assert_eq!(fields.bit_rate_code(), None);
  assert_eq!(stereo.audio.codec, Some(Codec::Ac3));
  assert_eq!(stereo.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(stereo.audio.bit_rate, None);
  assert_eq!(speakers(&stereo), [FrontLeft, FrontRight]);

  let surround = verify::<Ac3Header>(Format::Ac3Frames, "ac3/surround");
  let CodecDetails::Ac3(fields) = &surround.details else {
    panic!()
  };
  assert_eq!(fields.frame_length(), Some(698));
  assert_eq!(fields.bit_stream_identification(), Some(6));
  assert_eq!(fields.bit_stream_mode(), Some(1));
  assert_eq!(fields.dialogue_normalization(), Some(27));
  assert_eq!(surround.audio.sample_rate, Rational::new(44_100, 1));
  assert_eq!(surround.audio.channel_count, Some(6));
  assert_eq!(
    speakers(&surround),
    [FrontLeft, FrontCenter, FrontRight, SideLeft, SideRight, LowFrequency]
  );

  let half = verify::<Ac3Header>(Format::Ac3Frames, "ac3/half-rate");
  assert_eq!(half.audio.sample_rate, Rational::new(24_000, 1));
  assert_eq!(speakers(&half), [FrontCenter]);

  let configured = verify::<Ac3Header>(Format::Ac3Box, "ac3/specific-box");
  let CodecDetails::Ac3(fields) = &configured.details else {
    panic!()
  };
  assert_eq!(fields.bit_rate_code(), Some(15));
  assert_eq!(fields.frame_size_code(), None);
  assert_eq!(fields.frame_length(), None);
  assert_eq!(configured.audio.bit_rate, Some(448_000));
  assert_eq!(configured.audio.channel_count, Some(6));
}

#[test]
fn reads_an_access_unit_and_the_enhanced_specific_box() {
  let stereo = verify::<Ac3Header>(Format::EnhancedFrames, "enhanced-ac3/stereo");
  let CodecDetails::EnhancedAc3(fields) = &stereo.details else {
    panic!()
  };
  let substreams = fields.substreams();
  assert_eq!(substreams.len(), 1);
  assert_eq!(substreams[0].stream_type(), Some(0));
  assert_eq!(substreams[0].frame_size(), Some(15));
  assert_eq!(substreams[0].block_count_code(), Some(3));
  assert_eq!(substreams[0].bit_stream_identification(), Some(16));
  assert_eq!(substreams[0].bit_stream_mode(), Some(0));
  assert_eq!(substreams[0].dialogue_normalization(), Some(31));
  assert_eq!(stereo.audio.codec, Some(Codec::EnhancedAc3));
  assert_eq!(stereo.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(speakers(&stereo), [FrontLeft, FrontRight]);

  let seven = [
    FrontLeft,
    FrontCenter,
    FrontRight,
    SideLeft,
    SideRight,
    LowFrequency,
    BackLeft,
    BackRight,
  ];
  let dependent = verify::<Ac3Header>(Format::EnhancedFrames, "enhanced-ac3/dependent");
  let CodecDetails::EnhancedAc3(fields) = &dependent.details else {
    panic!()
  };
  let substreams = fields.substreams();
  assert_eq!(substreams.len(), 2);
  assert_eq!(substreams[1].stream_type(), Some(1));
  assert_eq!(substreams[1].channel_map(), Some(0x0200));
  assert_eq!(substreams[1].bit_stream_mode(), None);
  assert_eq!(dependent.audio.channel_count, Some(8));
  assert_eq!(speakers(&dependent), seven);

  let configured = verify::<Ac3Header>(Format::EnhancedBox, "enhanced-ac3/specific-box");
  let CodecDetails::EnhancedAc3(fields) = &configured.details else {
    panic!()
  };
  assert_eq!(fields.data_rate(), Some(768));
  assert_eq!(fields.independent_substreams(), Some(0));
  let entries = fields.substreams();
  assert_eq!(entries[0].dependent_substreams(), Some(1));
  assert_eq!(entries[0].channel_locations(), Some(2));
  assert_eq!(entries[0].associated_service(), Some(false));
  assert_eq!(configured.audio.bit_rate, None);
  assert_eq!(speakers(&configured), seven);
  // A box cut after its two leading fields has no entry: its list is empty, and written so, as the review of revision
  // 183 found it absent (`api.md` section 5.1).
  let (_, cut) = read::<Ac3Header>(Format::EnhancedBox, &[0x18, 0x00]);
  let CodecDetails::EnhancedAc3(fields) = &cut.details else {
    panic!()
  };
  assert_eq!(fields.substreams(), []);
  #[cfg(feature = "serde")]
  assert!(
    serde_json::to_string(&cut.details)
      .unwrap()
      .contains(r#""substreams":[]"#)
  );
}

#[test]
fn the_walk_ends_at_the_next_independent_syncframe_or_breaks_as_malformed() {
  let unit = fixture("enhanced-ac3/dependent");
  let (independent, dependent) = unit.split_at(32);
  // The next access unit's substream 0, in E-AC-3's syntax or AC-3's, ends program 0.
  for next in [independent, &fixture("ac3/stereo")[..]] {
    let bytes = [unit.as_slice(), next].concat();
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(mapped.audio.channel_count, Some(8));
  }
  // Lost sync, a reserved stream type, a dependent substream out of order, a frame past the packet, a cut header.
  let mut reserved = dependent.to_vec();
  reserved[2] = 0xc0;
  let mut skipped = dependent.to_vec();
  skipped[2] = 0x48;
  // The details keep every syncframe header read whole, the one whose audio runs past the packet among them.
  for (tail, kept) in [
    (&[0, 0][..], 1),
    (&reserved, 1),
    (&skipped, 1),
    (&dependent[..20], 2),
    (&dependent[..3], 1),
  ] {
    let bytes = [independent, tail].concat();
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{tail:02x?}");
    let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
      panic!()
    };
    assert_eq!(fields.substreams().len(), kept);
  }
  // Nine dependent substreams are more than an independent substream has.
  let mut many = independent.to_vec();
  for identifier in 0..9_u8 {
    let mut next = dependent.to_vec();
    next[2] = 0x40 | identifier.checked_shl(3).unwrap();
    many.extend(next);
  }
  assert_eq!(read::<Ac3Header>(Format::EnhancedFrames, &many).0, Assembled::Malformed);
  // A stream that ends inside a syncframe's audio overruns its record as a packet does.
  let limits = Limits::new();
  let cut = &unit[..50];
  let ending = deliver::<Ac3Header>(Format::EnhancedFrames, Framing::Stream, cut, &[cut], &limits);
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn a_stream_waits_at_each_syncframe_without_holding_the_audio_passed_over() {
  let unit = fixture("enhanced-ac3/dependent");
  let header = 16;
  let limits =
    Limits::new().with_header_bytes_per_stream(u64::try_from(super::super::constants::CHARGE + header).unwrap());
  let whole = deliver::<Ac3Header>(Format::EnhancedFrames, Framing::Stream, &unit, &[&unit], &Limits::new());
  for split in 0..=unit.len() {
    let pieces = [&unit[..split], &unit[split..]];
    assert_eq!(
      deliver::<Ac3Header>(Format::EnhancedFrames, Framing::Stream, &unit, &pieces, &limits),
      whole,
      "split at {split}"
    );
  }
}

#[test]
fn the_bit_stream_decides_the_codec() {
  // E-AC-3 syncframes in a track that names AC-3.
  let unit = fixture("enhanced-ac3/stereo");
  let (_, mapped) = read::<Ac3Header>(Format::Ac3Frames, &unit);
  assert_eq!(mapped.audio.codec, Some(Codec::EnhancedAc3));
  assert!(matches!(mapped.details, CodecDetails::EnhancedAc3(_)));
  // An AC-3 syncframe of bsid 8 serves as independent substream 0 of an E-AC-3 stream.
  let ac3 = fixture("ac3/stereo");
  let mut frame = ac3.clone();
  frame.resize(256, 0);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &frame);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.codec, Some(Codec::EnhancedAc3));
  assert_eq!(speakers(&mapped), [FrontLeft, FrontRight]);
  // Its bsid of 9 is not decoded there: a warning, and no rate or layout.
  let mut muted = changed("ac3/half-rate", &[]);
  muted.resize(128, 0);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &muted);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["enhanced_ac3.bit_stream_identification"]);
  assert_eq!((mapped.audio.sample_rate, mapped.audio.channel_count), (None, None));
  // A bsid above 16 is a version that this version does not read, in either carriage and in either box.
  for (format, name, at) in [
    (Format::Ac3Frames, "ac3/stereo", 5),
    (Format::EnhancedFrames, "enhanced-ac3/stereo", 5),
  ] {
    let bytes = changed(name, &[(at, 0x88)]);
    let (ending, mapped) = read::<Ac3Header>(format, &bytes);
    assert_eq!(ending, Assembled::UnsupportedVersion);
    assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
  }
  let (ending, _) = read::<Ac3Header>(Format::Ac3Box, &changed("ac3/specific-box", &[(0, 0x16)]));
  assert_eq!(ending, Assembled::UnsupportedVersion);
  let (ending, _) = read::<Ac3Header>(Format::EnhancedBox, &changed("enhanced-ac3/specific-box", &[(2, 0x22)]));
  assert_eq!(ending, Assembled::UnsupportedVersion);
}

#[test]
fn forbidden_values_warn_and_broken_structure_is_malformed() {
  // A reserved fscod and an undefined frmsizecod, each on its own, as the review of revision 180 asked, in an AC-3
  // stream and as substream 0 of an E-AC-3 one.
  for (byte, expected) in [
    (0xc8, &["sample_rate_code"][..]),
    (0x3f, &["frame_size_code"]),
    (0xff, &["sample_rate_code", "frame_size_code"]),
  ] {
    let mut frame = changed("ac3/stereo", &[(4, byte)]);
    let (_, mapped) = read::<Ac3Header>(Format::Ac3Frames, &frame);
    let named = |prefix: &str| {
      expected
        .iter()
        .map(|code| format!("{prefix}.{code}"))
        .collect::<Vec<_>>()
    };
    assert_eq!(codes(&mapped), named("ac3"), "{byte:02x}");
    assert_eq!(mapped.audio.sample_rate.is_some(), byte == 0x3f);
    frame.resize(256, 0);
    let (_, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &frame);
    assert_eq!(codes(&mapped), named("enhanced_ac3"), "{byte:02x}");
  }
  // Reserved bits of either specific box that are not 0 (sections F.4.2.8, F.6.2.6 and F.6.2.11); the reserved byte
  // that may end the E-AC-3 one is passed over.
  let (ending, mapped) = read::<Ac3Header>(Format::Ac3Box, &changed("ac3/specific-box", &[(2, 0xe1)]));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["ac3.reserved"]);
  let CodecDetails::Ac3(fields) = &mapped.details else {
    panic!()
  };
  assert_eq!(fields.reserved(), Some(1));
  for (at, value, first, second) in [(2, 0x21, 1, 0), (4, 0x22, 0, 1), (4, 0xe2, 0, 7)] {
    let bytes = changed("enhanced-ac3/specific-box", &[(at, value)]);
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), ["enhanced_ac3.reserved"], "{at} {value:02x}");
    let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
      panic!()
    };
    let entry = &fields.substreams()[0];
    assert_eq!(
      (entry.first_reserved(), entry.second_reserved()),
      (Some(first), Some(second))
    );
  }
  let (_, mapped) = read::<Ac3Header>(Format::EnhancedBox, &changed("enhanced-ac3/specific-box", &[(6, 0xff)]));
  assert_eq!(codes(&mapped), [""; 0]);
  // An undefined bit_rate_code, and a surplus byte after the AC-3 specific box.
  let (_, mapped) = read::<Ac3Header>(Format::Ac3Box, &changed("ac3/specific-box", &[(1, 0xfe), (2, 0x60)]));
  assert_eq!(codes(&mapped), ["ac3.bit_rate_code"]);
  let mut surplus = fixture("ac3/specific-box");
  surplus.push(0);
  assert_eq!(read::<Ac3Header>(Format::Ac3Box, &surplus).0, Assembled::Malformed);
  // A first syncframe that is a dependent substream, and one whose sync fails.
  let dependent = fixture("enhanced-ac3/dependent")[32..].to_vec();
  assert_eq!(
    read::<Ac3Header>(Format::EnhancedFrames, &dependent).0,
    Assembled::Malformed
  );
  assert_eq!(
    read::<Ac3Header>(Format::Ac3Frames, &[0x0b, 0x76]).0,
    Assembled::Malformed
  );
  // A channel map that does not number its substream's channels withholds the program's layout.
  let unit = changed("enhanced-ac3/dependent", &[(32 + 8, 0x30)]);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &unit);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["enhanced_ac3.channel_map"]);
  assert_eq!(mapped.audio.channel_count, None);
}

#[test]
fn a_header_ends_within_the_size_that_its_syncframe_states() {
  // A syncframe of 6 bytes holds the fields through `bsid` but not `dialnorm`, and one of 2 or 4 bytes not even
  // those: the header is malformed there, with the bytes of that size and with more, as the review of revision 180
  // found, where it read the bytes after them or ended for lack of them.
  for size in [0, 1, 2] {
    let bytes = changed("enhanced-ac3/stereo", &[(3, size)]);
    for cut in [6, bytes.len()] {
      let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &bytes[..cut]);
      assert_eq!(ending, Assembled::Malformed, "{size} {cut}");
      let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
        panic!()
      };
      let first = &fields.substreams()[0];
      assert_eq!(first.frame_size(), Some(u16::from(size)));
      assert_eq!(first.dialogue_normalization(), None);
      let pieces = bytes[..cut].chunks(1).collect::<Vec<_>>();
      let stream = deliver::<Ac3Header>(
        Format::EnhancedFrames,
        Framing::Stream,
        &bytes[..cut],
        &pieces,
        &Limits::new(),
      );
      assert_eq!(stream, Assembled::Malformed, "{size} {cut}");
    }
  }
  // A record that ends inside the header of a syncframe that it cannot hold, which the review of revision 181 read as
  // cut in both framing modes: malformed once `bsid` shows that the walk passes over it, an AC-3 syncframe in an E-AC-3
  // track among them, while an AC-3 track's syncframe, which no walk passes over, is cut.
  let ac3 = fixture("ac3/stereo");
  for (bytes, format, broken) in [
    (&[0x0b, 0x77, 0x00, 0x0f, 0x34, 0x87][..], Format::EnhancedFrames, true),
    (&ac3[..6], Format::EnhancedFrames, true),
    (&ac3[..6], Format::Ac3Frames, false),
  ] {
    let (ending, _) = read::<Ac3Header>(format, bytes);
    assert_eq!(ending == Assembled::Malformed, broken, "{format:?} {bytes:02x?}");
    let pieces = bytes.chunks(1).collect::<Vec<_>>();
    let stream = deliver::<Ac3Header>(format, Framing::Stream, bytes, &pieces, &Limits::new());
    assert_eq!(stream, ending, "{format:?} {bytes:02x?}");
  }
  // A dependent substream of 8 bytes, too short for its channel map, keeps the fields before it.
  let unit = changed("enhanced-ac3/dependent", &[(35, 3)]);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &unit);
  assert_eq!(ending, Assembled::Malformed);
  let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
    panic!()
  };
  let dependent = &fields.substreams()[1];
  assert_eq!(
    (dependent.dialogue_normalization(), dependent.channel_map()),
    (Some(24), None)
  );
}

#[test]
fn a_broken_walk_ends_with_the_same_fields_whatever_the_deliveries() {
  // Found by the fuzz target: a stream that ends inside the audio of its first syncframe, delivered whole and a byte
  // at a time, kept other counts of the bytes still to pass over.
  let unit = fixture("enhanced-ac3/dependent");
  for cut in [22, 40, 50] {
    let bytes = &unit[..cut];
    let input = crate::fuzzing_entry_points::encode(
      crate::fuzzing_entry_points::Target::Ac3Codec,
      Some("ac3_frames"),
      &[1, 0, 0, 0, 0],
      "",
      bytes,
    )
    .unwrap();
    let reached = crate::fuzzing_entry_points::ac3_codec(&input);
    assert_eq!(reached.outcome(), "malformed", "cut at {cut}");
  }
}

#[test]
fn every_entry_and_every_field_warns_on_its_own() {
  // The review of revision 181 found the entries after the first unchecked: a reserved `fscod`, and one that differs
  // from the first entry's (section E.1.3.1.2), each warn once, and the first entry's rate stands.
  for (bytes, expected, rate) in [
    (
      &[0x18, 0x01, 0x20, 0x0f, 0x00, 0xe0, 0x0f, 0x00][..],
      &[
        "enhanced_ac3.sample_rate_code",
        "enhanced_ac3.independent_sample_rate_code",
      ][..],
      Rational::new(48_000, 1),
    ),
    (
      &[0x18, 0x01, 0x20, 0x0f, 0x00, 0x60, 0x0f, 0x00],
      &["enhanced_ac3.independent_sample_rate_code"],
      Rational::new(48_000, 1),
    ),
    (
      &[0x18, 0x01, 0xe0, 0x0f, 0x00, 0xe0, 0x0f, 0x00],
      &["enhanced_ac3.sample_rate_code"],
      None,
    ),
  ] {
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), expected, "{bytes:02x?}");
    assert_eq!(mapped.audio.sample_rate, rate);
    assert_eq!(mapped.audio.channel_count, Some(6));
  }
  // More dependent substreams than the 8 of an independent substream (section E.1.3.1.2): 15 in the first entry, which
  // the review found with 8 channels, withhold program 0's channels and stay in the details; in a later entry they warn
  // alone, and 8 are allowed.
  for (bytes, warns, channels) in [
    (&[0x18, 0x00, 0x20, 0x0f, 0x1e, 0x02][..], true, None),
    (&[0x18, 0x01, 0x20, 0x0f, 0x00, 0x20, 0x0f, 0x1e, 0x02], true, Some(6)),
    (&[0x18, 0x00, 0x20, 0x0f, 0x10, 0x02], false, Some(8)),
  ] {
    let (ending, mapped) = read::<Ac3Header>(Format::EnhancedBox, bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    let expected: &[&str] = if warns {
      &["enhanced_ac3.dependent_substreams"]
    } else {
      &[]
    };
    assert_eq!(codes(&mapped), expected, "{bytes:02x?}");
    assert_eq!(mapped.audio.channel_count, channels, "{bytes:02x?}");
    let CodecDetails::EnhancedAc3(fields) = &mapped.details else {
      panic!()
    };
    let counts = fields
      .substreams()
      .iter()
      .map(crate::details::EnhancedAc3Substream::dependent_substreams);
    assert!(counts.clone().any(|count| count == Some(if warns { 15 } else { 8 })));
  }
  // An AC-3 syncframe of `bsid` 9 in an E-AC-3 stream, with the reserved `fscod` and an undefined `frmsizecod`: each
  // field warns on its own, where the review found only the first warning.
  let mut frame = changed("ac3/stereo", &[(4, 0xff), (5, 0x48)]);
  frame.resize(256, 0);
  let (ending, mapped) = read::<Ac3Header>(Format::EnhancedFrames, &frame);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(
    codes(&mapped),
    [
      "enhanced_ac3.bit_stream_identification",
      "enhanced_ac3.sample_rate_code",
      "enhanced_ac3.frame_size_code"
    ]
  );
}
