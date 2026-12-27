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

//! Codec targets of the video records (test kit sections 6.2 and 6.3): a packet that starts with a VP8 or VP9 frame,
//! or the `vpcC` box of its ISO sample entry, and AV1's temporal units of OBUs, in packets or a stream, or its
//! configuration record, through the record check that every codec target shares, with the video mapping's own rules
//! and the form of the codecs string. Every carriage of plan section 4.3 delivers a VP frame in a packet; a stream of
//! frames, which states no boundary between them, is read too, and is malformed where its first frame holds no header.

use super::constants::{
  AV1_CODEC_STRING_ELEMENTS, AV1_CODEC_STRING_ENTRY, AV1_CONFIGURATION_RECORD, AV1_ROUTES, CODE_SEPARATOR,
  H264_BIT_DEPTHS, H264_CODEC_STRING_DIGITS, H264_LINKED_TRACK, H264_RECORD_WITH_SAMPLE, H264_ROUTES, H265_BIT_DEPTHS,
  H265_RECORD_WITH_SAMPLE, H265_ROUTES, H266_BIT_DEPTHS, H266_ROUTES, MPEG_VIDEO_ROUTES, SAMPLE_LENGTH_SIZE,
  VIDEO_BIT_DEPTHS, VP_CODEC_CONFIGURATION_BOX, VP_CODEC_STRING_LENGTH, VP_CODEC_STRING_SEPARATORS, VP_ROUTES,
};
use super::encoding::decode_context;
use super::record_with_sample::{Joined, joined_or_routed};
use super::records::{routed, with_codec_string};
use super::{Parser, Reached};
use crate::Codec;
use crate::codecs::reading::{Mapped, Parser as RecordParser};
use crate::codecs::video::av1::{self, Av1Header};
use crate::codecs::video::h264::{self, CODEC_STRING_ENTRIES, H264Header, codec_string as h264_codec_string};
use crate::codecs::video::h265::{self, H265Header};
use crate::codecs::video::h266::H266Header;
use crate::codecs::video::mpeg_video::MpegVideoHeader;
use crate::codecs::video::vp_header::{Format, VpFrame, VpHeader, codec_string};
use crate::codecs::video::vp8::Vp8Frame;
use crate::codecs::video::vp9::Vp9Frame;
use crate::codecs::{Assembled, AudioHeader, HeaderParser, Outcome};
use crate::details::CodecDetails;

/// Runs a packet that starts with a VP8 frame, or the `vpcC` box of a `vp08` sample entry.
#[must_use]
pub fn vp8(input: &[u8]) -> Reached {
  family::<Vp8Frame>(input, Parser::Vp8)
}

/// Runs a packet that starts with a VP9 frame, or the `vpcC` box of a `vp09` sample entry.
#[must_use]
pub fn vp9(input: &[u8]) -> Reached {
  family::<Vp9Frame>(input, Parser::Vp9)
}

/// Runs a packet or a stream of AV1 temporal units, or an AV1 codec configuration record.
#[must_use]
pub fn av1_codec(input: &[u8]) -> Reached {
  let reached = routed::<Av1Header>(input, Parser::Av1Codec, AV1_ROUTES, av1_holds);
  with_codec_string(reached, Parser::Av1Codec, || av1_codec_string_holds(input))
}

/// Runs MPEG-1 or MPEG-2 video, a video sequence's bytes or a configuration, under a container that names a codec.
#[must_use]
pub fn mpeg_video_codec(input: &[u8]) -> Reached {
  routed::<MpegVideoHeader>(input, Parser::MpegVideoCodec, MPEG_VIDEO_ROUTES, mpeg_video_holds)
}

/// Runs H.264, a configuration record, a sample's length-prefixed NAL units or a start-code byte stream.
#[must_use]
pub fn h264_codec(input: &[u8]) -> Reached {
  joined_or_routed(input, Parser::H264Codec, &h264_joined(), H264_ROUTES)
}

/// What the route of a record beside its first sample takes of H.264.
fn h264_joined() -> Joined<H264Header> {
  Joined(H264_RECORD_WITH_SAMPLE, h264_record, h264_sample, h264_holds)
}

/// What the route of a record beside its first sample takes of H.265.
fn h265_joined() -> Joined<H265Header> {
  Joined(H265_RECORD_WITH_SAMPLE, h265_record, h265_sample, h265_holds)
}

/// The representation of an H.264 record whose binding is `binding` in that route's payload.
fn h264_record(binding: u8) -> h264::Format {
  h264::Format::ConfigurationRecord(match binding {
    0 => h264::Binding::RecordOnly,
    H264_LINKED_TRACK => h264::Binding::LinkedTrack,
    _ => h264::Binding::SamplesToo,
  })
}

/// The representation of an H.264 sample beside `record`.
fn h264_sample(record: &H264Header) -> h264::Format {
  let length_size = length_size(record.record.length_size_minus_one);
  let record = record.sets.chroma;
  h264::Format::LengthPrefixed { length_size, record }
}

/// The representation of an H.265 record whose binding is `binding` in that route's payload.
fn h265_record(binding: u8) -> h265::Format {
  let binding = if binding == 0 {
    h265::Binding::RecordOnly
  } else {
    h265::Binding::SamplesToo
  };
  h265::Format::ConfigurationRecord(binding)
}

/// The representation of an H.265 sample beside `record`.
fn h265_sample(record: &H265Header) -> h265::Format {
  let length_size = length_size(record.record.length_size_minus_one);
  h265::Format::LengthPrefixed { length_size }
}

/// The bytes of each NAL unit's length in a sample beside a record whose `lengthSizeMinusOne` is `stated`.
fn length_size(stated: Option<u8>) -> u8 {
  stated.map_or(SAMPLE_LENGTH_SIZE, |size| size.saturating_add(1))
}

/// Runs H.265, a configuration record, a sample's length-prefixed NAL units or a start-code byte stream.
#[must_use]
pub fn h265_codec(input: &[u8]) -> Reached {
  joined_or_routed(input, Parser::H265Codec, &h265_joined(), H265_ROUTES)
}

/// Runs H.266, a start-code byte stream.
#[must_use]
pub fn h266_codec(input: &[u8]) -> Reached {
  routed::<H266Header>(input, Parser::H266Codec, H266_ROUTES, h266_holds)
}

/// Runs `input` through the reader of `Frame`'s codec, a frame in a packet or a box, and checks its codecs string.
fn family<Frame: VpFrame>(input: &[u8], parser: Parser) -> Reached {
  let reached = routed::<VpHeader<Frame>>(input, parser, VP_ROUTES, video_holds::<Frame>);
  with_codec_string(reached, parser, || codec_string_holds::<Frame>(input))
}

/// What the mapping of a record of the VP family holds: the details fit the header's status and are its codec's, no
/// audio field is given, the coded and visible sizes agree and have no dimension of 0, and a bit depth is 8, 10 or 12.
fn video_holds<Frame: VpFrame>(mapped: &Mapped, ending: &Assembled<VpHeader<Frame>, ()>, parser: Parser) -> bool {
  let status = ending.status();
  let fits = match (&mapped.details, parser) {
    (CodecDetails::Vp8(value), Parser::Vp8) => value.fits_status(&status),
    (CodecDetails::Vp9(value), Parser::Vp9) => value.fits_status(&status),
    _ => false,
  };
  let video = &mapped.video;
  fits
    && mapped.audio == AudioHeader::default()
    && video.coded_size == video.visible_size
    && video
      .coded_size
      .is_none_or(|size| size.width() > 0 && size.height() > 0)
    && video.bit_depth.is_none_or(|depth| VIDEO_BIT_DEPTHS.contains(&depth))
}

/// What the mapping of an AV1 header holds: the details fit the header's status and are AV1's, no audio field is
/// given, a coded size is the visible size, a bit depth is 8, 10 or 12, and a frame rate is above 0.
fn av1_holds(mapped: &Mapped, ending: &Assembled<Av1Header, ()>, _parser: Parser) -> bool {
  let CodecDetails::Av1(details) = &mapped.details else {
    return false;
  };
  let video = &mapped.video;
  details.fits_status(&ending.status())
    && mapped.audio == AudioHeader::default()
    && video.coded_size.is_none_or(|size| Some(size) == video.visible_size)
    && video.bit_depth.is_none_or(|depth| VIDEO_BIT_DEPTHS.contains(&depth))
    && video.frame_rate.is_none_or(|rate| rate.numerator() > 0)
}

/// What the mapping of an MPEG video sequence header holds: the details fit the header's status and are MPEG video's,
/// beside the codec that they show, no audio field is given, the visible size fits the coded size, and a bit
/// depth is 8.
fn mpeg_video_holds(mapped: &Mapped, ending: &Assembled<MpegVideoHeader, ()>, _parser: Parser) -> bool {
  let CodecDetails::MpegVideo(details) = &mapped.details else {
    return false;
  };
  let video = &mapped.video;
  // The sequence extension's fields show MPEG-2, which the mapping gives whatever the container named, malformed or not
  // (the review of revision 207 of plan Phase 4, task 7).
  let codec_fits = video.codec == Some(Codec::Mpeg2Video) || details.profile_and_level_indication().is_none();
  details.fits_status(&ending.status())
    && codec_fits
    && mapped.audio == AudioHeader::default()
    && video
      .coded_size
      .zip(video.visible_size)
      .is_none_or(|(coded, visible)| coded.width() >= visible.width() && coded.height() >= visible.height())
    && video
      .bit_depth
      .is_none_or(|depth| VIDEO_BIT_DEPTHS.first() == Some(&depth))
}

/// Whether the normalized fields of a header mapped from parameter sets hold: no audio field is given, the visible size
/// fits the coded size, a bit depth lies in `depths`, and a frame rate is above 0.
fn picture_holds(mapped: &Mapped, depths: &std::ops::RangeInclusive<u64>) -> bool {
  let video = &mapped.video;
  mapped.audio == AudioHeader::default()
    && video
      .coded_size
      .zip(video.visible_size)
      .is_none_or(|(coded, visible)| coded.width() >= visible.width() && coded.height() >= visible.height())
    && video.bit_depth.is_none_or(|depth| depths.contains(&depth))
    && video.frame_rate.is_none_or(|rate| rate.numerator() > 0)
}

/// What the mapping of an H.265 header holds: the details fit the header's status and are H.265's, and the fields hold
/// as `picture_holds` says, beside a bit depth of 8 to 16.
fn h265_holds(mapped: &Mapped, ending: &Assembled<H265Header, ()>, _parser: Parser) -> bool {
  let CodecDetails::H265(details) = &mapped.details else {
    return false;
  };
  details.fits_status(&ending.status()) && picture_holds(mapped, &H265_BIT_DEPTHS)
}

/// What the mapping of an H.266 header holds, as an H.265 one's does.
fn h266_holds(mapped: &Mapped, ending: &Assembled<H266Header, ()>, _parser: Parser) -> bool {
  matches!(&mapped.details, CodecDetails::H266(details) if details.fits_status(&ending.status()))
    && picture_holds(mapped, &H266_BIT_DEPTHS)
}

/// What the mapping of an H.264 header holds: the details fit the header's status and are H.264's, no audio field is
/// given, the visible size fits the coded size, a bit depth lies in 8 to 14, a frame rate is above 0, and the codecs
/// parameter of each sequence parameter set read whole has its form, an entry code and three bytes in hexadecimal.
fn h264_holds(mapped: &Mapped, ending: &Assembled<H264Header, ()>, _parser: Parser) -> bool {
  let CodecDetails::H264(details) = &mapped.details else {
    return false;
  };
  let strings = details.sequence_parameter_sets().iter().all(|set| {
    CODEC_STRING_ENTRIES.iter().all(|entry| {
      h264_codec_string(entry, set.fields()).is_none_or(|string| {
        string.len() == entry.len().saturating_add(H264_CODEC_STRING_DIGITS) && string.starts_with(entry)
      })
    })
  });
  details.fits_status(&ending.status()) && picture_holds(mapped, &H264_BIT_DEPTHS) && strings
}

/// Whether the AV1 codecs parameter of `input`'s header has its form, the sample entry code with four or ten elements,
/// where a configuration record is parsed, and is absent for temporal units and wherever the record is not parsed,
/// malformed after its fields among them (the review of revision 202 of plan Phase 4, task 6, part 6b).
fn av1_codec_string_holds(input: &[u8]) -> bool {
  let Some((&code, rest)) = input.split_first() else {
    return true;
  };
  let Some((framing, context, bytes)) = decode_context(rest) else {
    return true;
  };
  let format = if code == AV1_CONFIGURATION_RECORD {
    av1::Format::ConfigurationRecord
  } else {
    av1::Format::TemporalUnits
  };
  let result = RecordParser::<Av1Header>::parse((framing, format), context, bytes, Av1Header::default(), true);
  match result.outcome {
    Outcome::Parsed(header) => av1::codec_string(&header).is_none_or(|string| {
      let elements: Vec<&str> = string.split(CODE_SEPARATOR).collect();
      format == av1::Format::ConfigurationRecord
        && elements.first() == Some(&AV1_CODEC_STRING_ENTRY)
        && AV1_CODEC_STRING_ELEMENTS.contains(&elements.len())
    }),
    _ => av1::codec_string(&result.established).is_none(),
  }
}

/// Whether the codecs parameter of `input`'s header has its form where a box is parsed, which alone a container asks it
/// of, and is absent for a frame and where a cut or another version stops the box before its end; a box that its end
/// shows malformed after its fields gives whatever it would.
fn codec_string_holds<Frame: VpFrame>(input: &[u8]) -> bool {
  let Some((&code, rest)) = input.split_first() else {
    return true;
  };
  let Some((framing, context, bytes)) = decode_context(rest) else {
    return true;
  };
  let format = if code == VP_CODEC_CONFIGURATION_BOX {
    Format::ConfigurationBox
  } else {
    Format::Frame
  };
  let result = RecordParser::<VpHeader<Frame>>::parse((framing, format), context, bytes, VpHeader::default(), true);
  match result.outcome {
    Outcome::Parsed(header) => codec_string(&header).is_none_or(|string| {
      format == Format::ConfigurationBox
        && string.len() == VP_CODEC_STRING_LENGTH
        && string.matches(CODE_SEPARATOR).count() == VP_CODEC_STRING_SEPARATORS
    }),
    Outcome::Malformed => true,
    _ => codec_string(&result.established).is_none(),
  }
}

#[cfg(test)]
mod tests {
  use super::{av1_codec, vp8, vp9};

  #[test]
  fn a_stream_of_a_box_that_claims_more_than_it_holds_agrees_however_delivered() {
    // The fuzz targets' first findings: a box in stream framing whose initialization data runs past its end.
    let first = [
      0x01, 0x01, 0, 0, 0, 0, 0x01, 0x01, 0x00, 0xfe, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ];
    assert_eq!(vp8(&first).outcome(), "malformed");
    let second = [
      0x01, 0x01, 0, 0, 0, 0, 0x01, 0x00, 0x01, 0x01, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0xa3, 0x09,
    ];
    assert_eq!(vp9(&second).outcome(), "malformed");
    // Their next: a shown frame other than a key frame, in a packet that ends before `error_resilient_mode`.
    assert_eq!(vp9(&[0, 0, 0, 0, 0, 1, 0xb3]).outcome(), "no_header_present");
  }

  #[test]
  fn rejects_unknown_representations_and_incomplete_contexts_before_parsing() {
    for target in [vp8, vp9, av1_codec] {
      for input in [&[][..], &[255], &[0, 0], &[2, 0, 0, 0, 0, 0]] {
        assert_eq!(target(input).parser(), None);
      }
    }
  }
}
