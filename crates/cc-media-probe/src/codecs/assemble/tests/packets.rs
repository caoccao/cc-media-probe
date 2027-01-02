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
//! What one packet leaves to the next (plan section 7.4, "Framing mode" and "A stream without a header"), with the
//! parser of each codec whose header lies in a stream's packets: a packet without a byte, a packet that damage breaks
//! off, whose end the walk does not tell, and a header that a packet began and no later one completes (the review of
//! plan revision 372, which read each of them go wrong with a codec of its own where the toy codec's were right).

use std::fmt::Debug;

use cc_media_probe_testkit::fixture::Fixture;

use super::super::{Assembled, Assembler, Framing, HeaderParser, SearchEnd};
use crate::Limits;
use crate::codecs::audio::aac::{AacHeader, Format as Aac};
use crate::codecs::audio::ac3::{Ac3Header, Format as Ac3};
use crate::codecs::audio::dts::{DtsHeader, Format as Dts};
use crate::codecs::audio::mpeg_audio::MpegAudioHeader;
use crate::codecs::audio::truehd::{Format as TrueHd, TrueHdHeader};
use crate::codecs::reading::{Fields, Parser};
use crate::codecs::subtitle::dvb_subtitle::{DvbSubtitleHeader, Format as DvbSubtitle, Framed};
use crate::codecs::subtitle::pgs::{Format as Pgs, PgsHeader};
use crate::codecs::video::av1::{Av1Header, Format as Av1};
use crate::codecs::video::dv::{DvHeader, Format as Dv};
use crate::codecs::video::ffv1::{Ffv1Header, Format as Ffv1};
use crate::codecs::video::h264::{Format as H264, H264Header};
use crate::codecs::video::h265::{Format as H265, H265Header};
use crate::codecs::video::motion_jpeg::{Format as MotionJpeg, MotionJpegHeader};
use crate::codecs::video::mpeg_video::{Format as MpegVideo, MpegVideoHeader, Named};
use crate::codecs::video::prores::{Format as ProRes, ProResHeader};
use crate::codecs::video::vp_header::{Format as Vp, VpHeader};
use crate::codecs::video::vp8::Vp8Frame;
use crate::codecs::video::vp9::Vp9Frame;
use crate::completeness::ReasonKind;
use crate::details::h264::Chroma;
use crate::input::{Budget, NoOptionalMemory};

/// The most places at which a test breaks one packet off.
const MOST_PLACES: usize = 160;

/// A packet of a test: its bytes, and whether its last one ends it, as no walk says of a packet that damage breaks off.
type Packet<'bytes> = (&'bytes [u8], bool);

/// A stream of the codec of `Header` to which each of `packets` was offered, as a compressed packet is, whose length
/// only its end tells.
fn offered<Header: Fields>(format: Header::Format, packets: &[Packet<'_>]) -> (Assembler<Parser<Header>>, Budget) {
  let mut budget = Budget::new(&Limits::new());
  let mut stream = Assembler::<Parser<Header>>::new((Framing::Packet, format));
  for (bytes, ends) in packets {
    if stream.start_packet(&mut budget, None) {
      stream.offer(&mut budget, &mut NoOptionalMemory, bytes, *ends);
    }
  }
  (stream, budget)
}

/// How such a stream ends where the walk's end is `end`, and what was established of it.
fn ended<Header: Fields>(
  format: Header::Format,
  packets: &[Packet<'_>],
  end: &SearchEnd,
) -> (Assembled<Header, ()>, Header) {
  let (mut stream, mut budget) = offered::<Header>(format, packets);
  stream.finish_at(&mut budget, end);
  (stream.ending().cloned().unwrap(), stream.into_established())
}

/// A check of one codec, by its name, its format and two packets that each hold a header, another one where the codec
/// has two fixtures or a field of one can be changed.
trait Check {
  fn holds<Header: Fields + Debug>(&self, name: &str, format: Header::Format, first: &[u8], second: &[u8]);
}

/// The bytes of the fixture `name` with one bit of the byte at `place` flipped, which gives a field another value.
fn flipped(name: &str, place: usize) -> Vec<u8> {
  let mut bytes = bytes(name);
  bytes[place] ^= 0x10;
  bytes
}

/// The bytes of the fixture `name`.
fn bytes(name: &str) -> Vec<u8> {
  Fixture::load(name).unwrap().seeds()[0].bytes.to_vec()
}

/// Runs `check` on every codec whose header lies in the packets of a stream.
fn each_codec(check: &impl Check) {
  let segments = DvbSubtitle {
    framed: Framed::Segments,
    pages: None,
  };
  let sample = H264::LengthPrefixed {
    length_size: 4,
    record: Chroma::unknown(),
  };
  check.holds::<AacHeader>("aac", Aac::Adts, &bytes("aac/protected"), &bytes("aac/adts"));
  check.holds::<Ac3Header>("ac3", Ac3::Ac3Frames, &bytes("ac3/surround"), &bytes("ac3/stereo"));
  let (dependent, stereo) = (bytes("enhanced-ac3/dependent"), bytes("enhanced-ac3/stereo"));
  check.holds::<Ac3Header>("enhanced ac3", Ac3::EnhancedFrames, &dependent, &stereo);
  check.holds::<DtsHeader>("dts", Dts::Frames, &bytes("dts/master"), &bytes("dts/express"));
  let layer_two = bytes("mpeg-audio/layer-two");
  check.holds::<MpegAudioHeader>("mpeg audio", (), &layer_two, &flipped("mpeg-audio/layer-two", 2));
  let (objects, channels) = (bytes("truehd/objects"), bytes("truehd/stereo"));
  check.holds::<TrueHdHeader>("truehd", TrueHd::AccessUnits, &objects, &channels);
  let (professional, still) = (bytes("av1/professional"), bytes("av1/still-picture"));
  check.holds::<Av1Header>("av1", Av1::TemporalUnits, &professional, &still);
  check.holds::<DvHeader>("dv", Dv::Frame, &bytes("dv/consumer-frame"), &bytes("dv/smpte-frame"));
  check.holds::<Ffv1Header>("ffv1", Ffv1::Frame, &bytes("ffv1/frame"), &bytes("ffv1/frame"));
  let (sample_one, sample_two) = (bytes("h264/access-unit"), bytes("h264/sample"));
  check.holds::<H264Header>("h264", sample, &sample_one, &sample_two);
  let units = H265::LengthPrefixed { length_size: 4 };
  check.holds::<H265Header>("h265", units, &bytes("h265/sample"), &bytes("h265/sample"));
  let (interchange, field) = (bytes("motion-jpeg/jfif"), bytes("motion-jpeg/avi-frame"));
  check.holds::<MotionJpegHeader>("motion jpeg", MotionJpeg::Image, &interchange, &field);
  // the vertical size of the second sequence is another
  let (sequence, other) = (
    bytes("mpeg-video/mpeg2-sequence"),
    flipped("mpeg-video/mpeg2-sequence", 6),
  );
  check.holds::<MpegVideoHeader>("mpeg video", MpegVideo::Sequence(Named::Mpeg2), &sequence, &other);
  check.holds::<ProResHeader>("prores", ProRes::Frame, &bytes("prores/frame"), &bytes("prores/frame"));
  check.holds::<VpHeader<Vp8Frame>>("vp8", Vp::Frame, &bytes("vp8/key-frame"), &bytes("vp8/scaled"));
  check.holds::<VpHeader<Vp9Frame>>("vp9", Vp::Frame, &bytes("vp9/high-depth"), &bytes("vp9/key-frame"));
  check.holds::<PgsHeader>(
    "pgs",
    Pgs::Segments,
    &bytes("pgs/segments"),
    &flipped("pgs/segments", 4),
  );
  let (pages, display) = (bytes("dvb-subtitle/other-page"), bytes("dvb-subtitle/segments"));
  check.holds::<DvbSubtitleHeader>("dvb subtitle", segments, &pages, &display);
}

#[test]
fn a_packet_without_a_byte_holds_no_header_whatever_the_codec() {
  // Each of these parsers needs more bytes of such a packet, which says nothing of a header that began, so a stream of
  // such packets alone has none, and the header of a packet after them is read.
  struct Empty;
  impl Check for Empty {
    fn holds<Header: Fields + Debug>(&self, name: &str, format: Header::Format, first: &[u8], _: &[u8]) {
      let none = Assembled::Absent { packets: true };
      for count in 1..3 {
        let packets = vec![(&[][..], true); count];
        assert_eq!(
          ended::<Header>(format, &packets, &SearchEnd::Examined).0,
          none,
          "{name}"
        );
      }
      let alone = ended::<Header>(format, &[(first, true)], &SearchEnd::Examined);
      assert_eq!(
        ended::<Header>(format, &[(&[], true), (first, true)], &SearchEnd::Examined),
        alone,
        "{name}"
      );
    }
  }
  each_codec(&Empty);
}

#[test]
fn a_packet_that_damage_breaks_off_is_judged_by_its_bytes_alone_and_leaves_the_next_its_own() {
  // The walk tells no end, which no byte showed, so the bytes before the damage either give the header that the whole
  // packet does or leave it waiting, never malformed, and never another header, as a first MPEG-2 sequence header
  // without its extension is. The next packet is then read as if it had come alone, from its first byte.
  struct Broken;
  impl Check for Broken {
    fn holds<Header: Fields + Debug>(&self, name: &str, format: Header::Format, first: &[u8], second: &[u8]) {
      let whole = ended::<Header>(format, &[(first, true)], &SearchEnd::Examined);
      let alone = ended::<Header>(format, &[(second, true)], &SearchEnd::Examined);
      for (ending, _) in [&whole, &alone] {
        assert!(
          matches!(ending, Assembled::Parsed(_) | Assembled::PartiallyParsedByDesign(())),
          "{name}: {ending:?}"
        );
      }
      let step = first.len().div_ceil(MOST_PLACES);
      for place in (0..first.len()).step_by(step) {
        let broken = (&first[..place], false);
        if offered::<Header>(format, &[broken]).0.ending().is_some() {
          assert_eq!(
            ended::<Header>(format, &[broken], &SearchEnd::Damaged),
            whole,
            "{name} {place}"
          );
          continue;
        }
        let (ending, established) = ended::<Header>(format, &[broken], &SearchEnd::Damaged);
        match &ending {
          Assembled::Unreachable => assert!(!established.has_fields(), "{name} {place}"),
          Assembled::Ended {
            reason, fields: true, ..
          } => assert_eq!(reason.kind(), &ReasonKind::TruncatedInput, "{name} {place}"),
          other => panic!("{name} {place}: {other:?}"),
        }
        let after = ended::<Header>(format, &[broken, (second, true)], &SearchEnd::Damaged);
        assert_eq!(after, alone, "{name} {place}");
      }
    }
  }
  each_codec(&Broken);
}

#[test]
fn a_header_that_a_packet_began_was_cut_short_whatever_the_packets_after_it_hold() {
  // A VP9 key frame whose packet ends after its first five bytes, and an interframe that holds no header: the stream
  // has a header that the file cut short, so that neither the interframe nor a packet without a byte makes it a stream
  // without one. The fields of a packet do not outlast it, since the next starts afresh.
  let key_frame = bytes("vp9/key-frame");
  let (begun, whole) = ((&key_frame[..5], true), (&key_frame[..], true));
  let (interframe, empty) = ((&[0x86][..], true), (&[][..], true));
  let ending = |packets: &[Packet<'_>]| ended::<VpHeader<Vp9Frame>>(Vp::Frame, packets, &SearchEnd::Examined).0;
  let none = Assembled::Absent { packets: true };
  assert_eq!(ending(&[interframe]), none);
  assert_eq!(ending(&[empty, interframe, empty]), none);
  for (packets, fields) in [
    (&[begun][..], true),
    (&[interframe, begun], true),
    (&[begun, interframe], false),
    (&[begun, empty], false),
    (&[begun, interframe, empty, interframe], false),
  ] {
    let Assembled::Ended {
      reason, fields: read, ..
    } = ending(packets)
    else {
      panic!("{packets:02x?}");
    };
    assert_eq!(
      (reason.kind(), read),
      (&ReasonKind::TruncatedInput, fields),
      "{packets:02x?}"
    );
  }
  assert_eq!(ending(&[begun, interframe, whole]), ending(&[whole]));
  // Where damage breaks the key frame's packet off, it kept the header from the walk: with its profile read where that
  // packet is the last, and with no field where an interframe follows.
  let broken = (&key_frame[..5], false);
  let damaged = |packets: &[Packet<'_>]| ended::<VpHeader<Vp9Frame>>(Vp::Frame, packets, &SearchEnd::Damaged);
  let (ending, established) = damaged(&[interframe, broken]);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(established.frame.values.profile, Some(0));
  assert_eq!(damaged(&[broken, interframe]).0, Assembled::Unreachable);
}

#[test]
fn a_parser_that_says_nothing_of_the_next_packet_starts_it_afresh() {
  let input = (Framing::Packet, Aac::Adts);
  let (stream, _) = offered::<AacHeader>(Aac::Adts, &[(&bytes("aac/adts")[..4], false)]);
  let fresh = Parser::<AacHeader>::initial(input);
  assert_ne!(stream.established(), &fresh);
  assert_eq!(Parser::<AacHeader>::next_packet(input, stream.established()), fresh);
}
