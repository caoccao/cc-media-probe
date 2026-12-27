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

//! The fuzz targets by name, the parser that a seed of each is written for, and `run`, which hands an input in a
//! target's encoding to its entry point (`docs/design/test-kit.md` section 6.3). Plan Phase 3, task 20, adds them, so
//! that the seed check and the binaries of `fuzz/` run each target through one function.

use super::constants::{
  AAC_CODEC, AC3_CODEC, AC4_CODEC, ALAC, AV1_CODEC, DETECTION, DTS_CODEC, DV_CODEC, DVB_SUBTITLE, EBML, FFV1,
  FLAC_CODEC, H264_CODEC, H265_CODEC, H266_CODEC, ID3V2_SKIP, IMAGE_HEADER, MOTION_JPEG, MPEG_AUDIO_CODEC,
  MPEG_VIDEO_CODEC, OPUS, PCM, PGS_CODEC, PROBE, PRORES, READERS, TARGETS, THREE_GPP_TIMED_TEXT, TOY, TOY_CODEC,
  TRUEHD_CODEC, VALUES, VOBSUB_CODEC, VORBIS, VP8, VP9, WEBVTT_CODEC,
};
use super::ebml::ebml;
use super::flac_codec::flac_codec;
use super::id3v2_skip::id3v2_skip;
use super::public::{detection, probe};
use super::reached::{Parser, Reached};
use super::readers::readers;
use super::targets::{toy, toy_codec};
use super::values::values;

/// A fuzz target. Its name is the one that fixtures route a seed to, the folder of its corpus in `fuzz/corpus/` and
/// its binary in `fuzz/` (section 6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
  /// The toy container: a whole file.
  Toy,
  /// The toy codec: a representation, a context and the bytes.
  ToyCodec,
  /// The FLAC codec: a representation, a context and the bytes.
  FlacCodec,
  /// The Opus header parser.
  Opus,
  /// The Vorbis header parser.
  Vorbis,
  /// The ALAC header parser.
  Alac,
  /// The PCM header parser.
  Pcm,
  /// The AAC configurations and ADTS header parser.
  AacCodec,
  /// The MPEG audio frame header parser.
  MpegAudioCodec,
  /// The AC-3 and E-AC-3 header parser.
  Ac3Codec,
  /// The TrueHD major sync and MLP specific box parser.
  TrueHdCodec,
  /// The DTS frame and DTS specific box parser.
  DtsCodec,
  /// The AC-4 specific box parser.
  Ac4Codec,
  /// The VP8 key frame and VP codec configuration box parser.
  Vp8,
  /// The VP9 uncompressed header and VP codec configuration box parser.
  Vp9,
  /// The AV1 OBU and configuration record parser.
  Av1Codec,
  /// The ProRes frame header parser.
  ProRes,
  /// The Motion JPEG frame header parser.
  MotionJpeg,
  /// The MPEG-1 and MPEG-2 video sequence header parser.
  MpegVideoCodec,
  /// The DV DIF header and auxiliary pack parser.
  DvCodec,
  /// The FFV1 parameters parser.
  Ffv1,
  /// The H.264 configuration record and parameter set parser.
  H264Codec,
  /// The H.265 configuration record and parameter set parser.
  H265Codec,
  /// The H.266 parameter set parser.
  H266Codec,
  /// The 3GPP timed text sample description parser.
  ThreeGppTimedText,
  /// The WebVTT header text parser.
  WebVttCodec,
  /// The VobSub index text parser.
  VobSubCodec,
  /// The PGS presentation composition segment parser.
  PgsCodec,
  /// The DVB subtitle segment header parser.
  DvbSubtitle,
  /// The image header parser of attached pictures.
  ImageHeader,
  /// Detection: a file-name hint and the bytes.
  Detection,
  /// The full public probe: a file-name hint and the bytes. Every fixture with a target is its seed.
  Probe,
  /// The readers and the CRC-32 checksums: a reader, a script of reads and the bytes.
  Readers,
  /// The conversions of the shared types: a conversion and its input.
  Values,
  /// The skip over a leading ID3v2 tag: the bytes at an input's start.
  Id3v2Skip,
  /// The EBML layer and the schema of Matroska: the bytes of a file.
  Ebml,
}

impl Target {
  /// Every target, in the order of section 6.2.
  #[must_use]
  pub fn all() -> &'static [Target] {
    &TARGETS
  }

  /// The target that a fixture names, or `None` for one that this build does not have.
  #[must_use]
  pub fn from_name(name: &str) -> Option<Target> {
    TARGETS.into_iter().find(|target| target.name() == name)
  }

  /// The target's name, which is also its folder in `fuzz/corpus/` and its binary in `fuzz/`.
  #[must_use]
  pub fn name(self) -> &'static str {
    self.route().0
  }

  /// The parser that a seed of the target is written for.
  #[must_use]
  pub fn parser(self) -> Parser {
    self.route().1
  }

  fn route(self) -> (&'static str, Parser) {
    match self {
      Target::Toy => (TOY, Parser::ToyContainer),
      Target::ToyCodec => (TOY_CODEC, Parser::ToyCodec),
      Target::FlacCodec => (FLAC_CODEC, Parser::FlacCodec),
      Target::Opus => (OPUS, Parser::Opus),
      Target::Vorbis => (VORBIS, Parser::Vorbis),
      Target::Alac => (ALAC, Parser::Alac),
      Target::Pcm => (PCM, Parser::Pcm),
      Target::AacCodec => (AAC_CODEC, Parser::AacCodec),
      Target::MpegAudioCodec => (MPEG_AUDIO_CODEC, Parser::MpegAudioCodec),
      Target::Ac3Codec => (AC3_CODEC, Parser::Ac3Codec),
      Target::TrueHdCodec => (TRUEHD_CODEC, Parser::TrueHdCodec),
      Target::DtsCodec => (DTS_CODEC, Parser::DtsCodec),
      Target::Ac4Codec => (AC4_CODEC, Parser::Ac4Codec),
      Target::Vp8 => (VP8, Parser::Vp8),
      Target::Vp9 => (VP9, Parser::Vp9),
      Target::Av1Codec => (AV1_CODEC, Parser::Av1Codec),
      Target::ProRes => (PRORES, Parser::ProRes),
      Target::MotionJpeg => (MOTION_JPEG, Parser::MotionJpeg),
      Target::MpegVideoCodec => (MPEG_VIDEO_CODEC, Parser::MpegVideoCodec),
      Target::DvCodec => (DV_CODEC, Parser::DvCodec),
      Target::Ffv1 => (FFV1, Parser::Ffv1),
      Target::H264Codec => (H264_CODEC, Parser::H264Codec),
      Target::H265Codec => (H265_CODEC, Parser::H265Codec),
      Target::H266Codec => (H266_CODEC, Parser::H266Codec),
      Target::ThreeGppTimedText => (THREE_GPP_TIMED_TEXT, Parser::ThreeGppTimedText),
      Target::WebVttCodec => (WEBVTT_CODEC, Parser::WebVttCodec),
      Target::VobSubCodec => (VOBSUB_CODEC, Parser::VobSubCodec),
      Target::PgsCodec => (PGS_CODEC, Parser::PgsCodec),
      Target::DvbSubtitle => (DVB_SUBTITLE, Parser::DvbSubtitle),
      Target::ImageHeader => (IMAGE_HEADER, Parser::ImageHeader),
      Target::Detection => (DETECTION, Parser::Detection),
      Target::Probe => (PROBE, Parser::PublicProbe),
      Target::Readers => (READERS, Parser::Readers),
      Target::Values => (VALUES, Parser::Values),
      Target::Id3v2Skip => (ID3V2_SKIP, Parser::Id3v2Skip),
      Target::Ebml => (EBML, Parser::Ebml),
    }
  }
}

/// Runs `input`, in `target`'s input encoding, through the target's entry point.
#[must_use]
pub fn run(target: Target, input: &[u8]) -> Reached {
  match target {
    Target::Toy => toy(input),
    Target::ToyCodec => toy_codec(input),
    Target::FlacCodec => flac_codec(input),
    Target::Opus => super::audio::opus(input),
    Target::Vorbis => super::audio::vorbis(input),
    Target::Alac => super::audio::alac(input),
    Target::Pcm => super::audio::pcm(input),
    Target::AacCodec => super::audio::aac_codec(input),
    Target::MpegAudioCodec => super::audio::mpeg_audio_codec(input),
    Target::Ac3Codec => super::audio::ac3_codec(input),
    Target::TrueHdCodec => super::audio::truehd_codec(input),
    Target::DtsCodec => super::audio::dts_codec(input),
    Target::Ac4Codec => super::audio::ac4_codec(input),
    Target::Vp8 => super::video::vp8(input),
    Target::Vp9 => super::video::vp9(input),
    Target::Av1Codec => super::video::av1_codec(input),
    Target::ProRes => super::intra_video::prores(input),
    Target::MotionJpeg => super::intra_video::motion_jpeg(input),
    Target::MpegVideoCodec => super::video::mpeg_video_codec(input),
    Target::DvCodec => super::intra_video::dv_codec(input),
    Target::Ffv1 => super::intra_video::ffv1(input),
    Target::H264Codec => super::video::h264_codec(input),
    Target::H265Codec => super::video::h265_codec(input),
    Target::H266Codec => super::video::h266_codec(input),
    Target::ThreeGppTimedText => super::subtitle::three_gpp_timed_text(input),
    Target::WebVttCodec => super::subtitle::webvtt_codec(input),
    Target::VobSubCodec => super::subtitle::vobsub_codec(input),
    Target::PgsCodec => super::subtitle::pgs_codec(input),
    Target::DvbSubtitle => super::subtitle::dvb_subtitle(input),
    Target::ImageHeader => super::image::image_header(input),
    Target::Detection => detection(input),
    Target::Probe => probe(input),
    Target::Readers => readers(input),
    Target::Values => values(input),
    Target::Id3v2Skip => id3v2_skip(input),
    Target::Ebml => ebml(input),
  }
}

#[cfg(test)]
mod tests {
  use super::{Target, run};

  #[test]
  fn each_target_is_found_by_its_name_and_names_its_parser() {
    assert_eq!(Target::all().len(), 36);
    for &target in Target::all() {
      assert_eq!(Target::from_name(target.name()), Some(target));
    }
    assert_eq!(Target::from_name("flac"), None);
    assert_eq!(Target::from_name("toy_codex"), None);
  }

  #[test]
  fn each_target_reaches_its_parser_or_rejects_its_input_before_any() {
    let inputs: [(Target, &[u8]); 22] = [
      (Target::Toy, b"CCToy\0\x01\0\0\0\0\x0cTITL\0"),
      (Target::ToyCodec, b"\x00\x01\x00\x00\x00\x00\x00\x02\x05\x05"),
      (Target::FlacCodec, b"\x00\x01\x00\x00\x00\x00\x80"),
      (Target::Opus, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::Vorbis, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::Alac, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::Pcm, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::AacCodec, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::MpegAudioCodec, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::Ac3Codec, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::TrueHdCodec, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::DtsCodec, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::Ac4Codec, b"\x00\x01\x00\x00\x00\x00\x01"),
      (Target::Vp8, b"\x01\x01\x00\x00\x00\x00\x01"),
      (Target::Vp9, b"\x01\x01\x00\x00\x00\x00\x01"),
      (Target::Av1Codec, b"\x01\x01\x00\x00\x00\x00\x81"),
      (Target::Detection, b"\x00RIFF"),
      (Target::Probe, b"\x00RIFF"),
      (Target::Readers, b"\x00\x02\x00\x08\x01"),
      (Target::Values, b"\x0a\x41\x42\x43\x44"),
      (Target::Id3v2Skip, b"ID3"),
      (Target::Ebml, b"\x1a\x45\xdf\xa3\x80"),
    ];
    for (target, input) in inputs {
      let reached = run(target, input);
      assert_eq!(reached.parser(), Some(target.parser()), "{target:?}: {reached:?}");
    }
    for target in [
      Target::ToyCodec,
      Target::FlacCodec,
      Target::Opus,
      Target::Vorbis,
      Target::Alac,
      Target::Pcm,
      Target::AacCodec,
      Target::MpegAudioCodec,
      Target::Ac3Codec,
      Target::TrueHdCodec,
      Target::DtsCodec,
      Target::Ac4Codec,
      Target::Vp8,
      Target::Vp9,
      Target::Av1Codec,
      Target::Detection,
      Target::Probe,
      Target::Readers,
      Target::Values,
    ] {
      assert_eq!(run(target, b"").parser(), None, "{target:?}");
    }
  }

  /// A record without a byte and one of each single byte, in every representation and both framings: the fuzz runs of
  /// plan Phase 4, task 10, found the walk of PGS and DVB subtitles to begin before the first byte of a stream.
  #[test]
  fn no_target_disagrees_on_a_record_of_one_byte_or_none() {
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    let records: Vec<&[u8]> = std::iter::once(&[][..]).chain(bytes.chunks(1)).collect();
    for &target in Target::all() {
      for code in 0..=8 {
        for record in &records {
          let length = u8::try_from(record.len()).unwrap();
          for context in [[code, 0, 0, 0, 0, length], [code, 1, 0, 0, 0, 0]] {
            let reached = run(target, &[&context[..], record].concat());
            assert!(!reached.is_mismatch(), "{target:?} {context:?} {record:?}");
          }
        }
      }
    }
  }
}
