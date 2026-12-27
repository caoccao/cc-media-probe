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

//! Codec targets of the intra-frame and production video records of plan Phase 4, task 7 (test kit sections 6.2 and
//! 6.3): a ProRes frame, as an ISO sample or a Matroska block holds it, through the record check that every codec
//! target shares, with the video mapping's own rules.

use super::constants::{DV_ROUTES, FFV1_ROUTES, MOTION_JPEG_ROUTES, PRORES_ROUTES};
use super::records::routed;
use super::{Parser, Reached};
use crate::codecs::reading::Mapped;
use crate::codecs::video::dv::DvHeader;
use crate::codecs::video::ffv1::Ffv1Header;
use crate::codecs::video::motion_jpeg::MotionJpegHeader;
use crate::codecs::video::prores::ProResHeader;
use crate::codecs::{Assembled, AudioHeader, VideoHeader};
use crate::details::CodecDetails;

/// Runs a ProRes frame, from `frame_size` or from `frame_header_size`.
#[must_use]
pub fn prores(input: &[u8]) -> Reached {
  routed::<ProResHeader>(input, Parser::ProRes, PRORES_ROUTES, picture_holds)
}

/// Runs a JPEG image from its SOI marker.
#[must_use]
pub fn motion_jpeg(input: &[u8]) -> Reached {
  routed::<MotionJpegHeader>(input, Parser::MotionJpeg, MOTION_JPEG_ROUTES, picture_holds)
}

/// Runs a DV frame from its first DIF block.
#[must_use]
pub fn dv_codec(input: &[u8]) -> Reached {
  routed::<DvHeader>(input, Parser::DvCodec, DV_ROUTES, dv_holds)
}

/// Runs an FFV1 frame of version 0 or 1, or a version 3 configuration record.
#[must_use]
pub fn ffv1(input: &[u8]) -> Reached {
  routed::<Ffv1Header>(input, Parser::Ffv1, FFV1_ROUTES, ffv1_holds)
}

/// What the mapping of a ProRes frame's header or a Motion JPEG image's frame header holds: the details fit the
/// header's status and are those of `parser`'s codec, and its video fields hold `video_holds`.
fn picture_holds<Header>(mapped: &Mapped, ending: &Assembled<Header, ()>, parser: Parser) -> bool {
  let status = ending.status();
  let fits = match (&mapped.details, parser) {
    (CodecDetails::ProRes(details), Parser::ProRes) => details.fits_status(&status),
    (CodecDetails::MotionJpeg(details), Parser::MotionJpeg) => details.fits_status(&status),
    _ => false,
  };
  fits && video_holds(mapped)
}

/// What the mapping of a DV frame holds: the details fit the header's status and are DV's, a coded size is the
/// visible size, and the embedded audio gives no field but those of its source pack.
fn dv_holds(mapped: &Mapped, ending: &Assembled<DvHeader, ()>, _parser: Parser) -> bool {
  let CodecDetails::Dv(details) = &mapped.details else {
    return false;
  };
  let video = &mapped.video;
  let audio = &mapped.audio;
  let embedded = AudioHeader {
    sample_rate: audio.sample_rate,
    channel_count: audio.channel_count,
    bit_depth: audio.bit_depth,
    ..AudioHeader::default()
  };
  details.fits_status(&ending.status())
    && *audio == embedded
    && video.coded_size.is_none_or(|size| Some(size) == video.visible_size)
}

/// What the mapping of FFV1's parameters holds: the details fit the header's status and are FFV1's, and its video
/// fields hold `video_holds`, a bit depth above 0 among them.
fn ffv1_holds(mapped: &Mapped, ending: &Assembled<Ffv1Header, ()>, _parser: Parser) -> bool {
  let CodecDetails::Ffv1(details) = &mapped.details else {
    return false;
  };
  details.fits_status(&ending.status()) && video_holds(mapped) && mapped.video.bit_depth != Some(0)
}

/// What the video fields of a header of plan Phase 4, task 7, hold: no audio field is given, a coded size is the
/// visible size and has no dimension of 0, and a frame rate and the aspect ratios are above 0.
fn video_holds(mapped: &Mapped) -> bool {
  let video: &VideoHeader = &mapped.video;
  mapped.audio == AudioHeader::default()
    && video.coded_size.is_none_or(|size| Some(size) == video.visible_size)
    && video
      .visible_size
      .is_none_or(|size| size.width() > 0 && size.height() > 0)
    && [video.frame_rate, video.pixel_aspect_ratio, video.display_aspect_ratio]
      .iter()
      .flatten()
      .all(|ratio| ratio.numerator() > 0)
}
