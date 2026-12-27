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

//! `encode`, which writes a seed in its target's input encoding (`docs/design/test-kit.md` section 6.2), so that the
//! targets decode and the seed check encodes with the encodings written once, here, and no table is copied between
//! crates (R36). Plan Phase 3, task 20, adds it, and its review added the routes of the readers and the values, each
//! naming its reader or conversion, so that fixtures seed them with bytes that files hold. Its second review found
//! that such a seed could pass without reading those bytes, with a script that held no read or a context that held
//! the value, so a route of the readers holds whole reads, at least one, and a route of the values holds its
//! conversion's parameters alone, with bytes that the conversion reads to the last, as the maintainer chose on
//! 2026-12-08. Its third review found a script of the readers whose reads took no byte or no bit, which gave `read`
//! too, so such a script moves past the first bit where every read gives a value, as the maintainer chose the same
//! day.

use super::constants::{
  AAC_FORMS, AC3_FORMS, AC4_FORMS, ALAC_FORMS, AV1_FORMS, CODEC_CONTEXT_LENGTH, DTS_FORMS, DV_FORMS,
  DVB_SUBTITLE_FORMS, FFV1_FORMS, FLAC_CODEC_REPRESENTATIONS, H264_FORMS, H265_FORMS, H266_FORMS, IMAGE_FORMS,
  MAXIMUM_INPUT_LENGTH, MOTION_JPEG_FORMS, MPEG_AUDIO_FORMS, MPEG_VIDEO_FORMS, OPUS_FORMS, PCM_FORMS, PGS_FORMS,
  PRORES_FORMS, TIMED_TEXT_FORMS, TOY_CODEC_REPRESENTATIONS, TRUEHD_FORMS, VOBSUB_FORMS, VORBIS_FORMS, VP8_FORMS,
  VP9_FORMS, WAVE, WEBVTT_FORMS,
};
use super::readers::{READER_REPRESENTATIONS, has_whole_reads, reads_bytes};
use super::target::Target;
use super::values::{VALUE_REPRESENTATIONS, fixed_length, holds_value, takes_parameters};

/// Why a seed's route cannot be encoded for its target.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncodingError {
  /// A route without a representation for a target that names one: the toy codec, the readers or the values.
  MissingRepresentation,
  /// A representation that the target does not have, by the name that the route gives.
  UnknownRepresentation(String),
  /// A representation or a context for a target that takes neither.
  UnexpectedRoute,
  /// A context of another length than the target's, with its length: the toy codec's is 5 bytes, and a readers'
  /// script at most 255.
  ContextLength(usize),
  /// A readers' script that holds no whole read, or whose last read lacks its parameter, with its length: a reader's
  /// script is reads of two bytes, at least one, and the checksums' the lengths of their pieces, at least one, so that
  /// the seed reads its bytes.
  IncompleteScript(usize),
  /// A readers' script whose every read gives a value without moving past the first bit of the bytes, such as a take
  /// of no bytes or a field of no bits, so that the seed would read none of them.
  NothingRead,
  /// An invalid ISO PCM data format or a context that a conversion of the values does not take.
  /// For values, a text's mode, and in the
  /// byte-order-mark mode its mask, an instant's epoch and unit, and a codec code's namespace and kind of stream, both
  /// required, are the only parameters, each a value that the conversion names; every other conversion reads its whole
  /// value from the bytes.
  UnacceptedContext(Vec<u8>),
  /// Bytes of a reader's or a conversion's seed of another length than it reads, with their length: none, for a
  /// conversion of a fixed layout any other than the rest of it after the parameters, and for a codec code any other
  /// than a code of the namespace that its context names, so that the seed's every byte is read.
  BytesLength(usize),
  /// A file name longer than its length byte can give, with its length.
  FileNameLength(usize),
  /// An encoded input beyond the fuzz run's input length, with its length.
  TooLong(usize),
}

/// Encodes a seed for `target` from its route's representation and context, its fixture's file name and its bytes:
/// - for the toy container, the ID3v2 skip and the EBML target, the bytes as they are, the whole input;
/// - for a codec, the representation's code, the context and the bytes. The five bytes of framing and length
///   follow the four-byte sample entry code for PCM in QuickTime and ISO descriptions;
/// - for the readers, the reader's code, the script's length, the script, which is the context and holds whole
///   reads, at least one, which move past the first bit where every read gives a value, and the bytes, at least
///   one;
/// - for the values, the conversion's code, the context, which holds the conversion's parameters alone, such as a
///   text's mode or a codec code's namespace and kind of stream, and the bytes, which a conversion of a fixed layout
///   reads to the last, a codec code exactly as a code of the namespace that its context names, and any other reads
///   whole;
/// - for detection and the full public probe, the file name's length, the file name and the bytes.
///
/// # Errors
///
/// Returns why the route does not fit the target, or why the input would be beyond the fuzz run's input length.
pub fn encode(
  target: Target,
  representation: Option<&str>,
  context: &[u8],
  file_name: &str,
  bytes: &[u8],
) -> Result<Vec<u8>, EncodingError> {
  let input = match target {
    Target::ToyCodec
    | Target::FlacCodec
    | Target::Opus
    | Target::Vorbis
    | Target::Alac
    | Target::Pcm
    | Target::AacCodec
    | Target::MpegAudioCodec
    | Target::Ac3Codec
    | Target::TrueHdCodec
    | Target::DtsCodec
    | Target::Ac4Codec
    | Target::Vp8
    | Target::Vp9
    | Target::Av1Codec
    | Target::ProRes
    | Target::MotionJpeg
    | Target::MpegVideoCodec
    | Target::DvCodec
    | Target::Ffv1
    | Target::H264Codec
    | Target::H265Codec
    | Target::H266Codec
    | Target::ThreeGppTimedText
    | Target::WebVttCodec
    | Target::VobSubCodec
    | Target::PgsCodec
    | Target::DvbSubtitle
    | Target::ImageHeader => {
      let code = code_of(codec_forms(target), representation)?;
      let entry = if target == Target::Pcm && code != WAVE {
        crate::utilities::FOUR_CHARACTER_CODE_LENGTH
      } else {
        0
      };
      if context.len() != CODEC_CONTEXT_LENGTH.saturating_add(entry) {
        return Err(EncodingError::ContextLength(context.len()));
      }
      if target == Target::Pcm && code == super::constants::PCM_BOX {
        use crate::details::pcm::constants::{FLOAT_ENTRY, INTEGER_ENTRY};
        if !context.starts_with(&INTEGER_ENTRY) && !context.starts_with(&FLOAT_ENTRY) {
          return Err(EncodingError::UnacceptedContext(context.to_vec()));
        }
      }
      [&[code][..], context, bytes].concat()
    }
    Target::Readers => {
      let code = code_of(&READER_REPRESENTATIONS, representation)?;
      let length = u8::try_from(context.len()).map_err(|_| EncodingError::ContextLength(context.len()))?;
      if !has_whole_reads(code, context) {
        return Err(EncodingError::IncompleteScript(context.len()));
      }
      read_whole(bytes, None)?;
      if !reads_bytes(code, context, bytes) {
        return Err(EncodingError::NothingRead);
      }
      [&[code, length][..], context, bytes].concat()
    }
    Target::Values => {
      let code = code_of(&VALUE_REPRESENTATIONS, representation)?;
      if !takes_parameters(code, context) {
        return Err(EncodingError::UnacceptedContext(context.to_vec()));
      }
      read_whole(bytes, fixed_length(code))?;
      if !holds_value(code, context, bytes) {
        return Err(EncodingError::BytesLength(bytes.len()));
      }
      [&[code][..], context, bytes].concat()
    }
    Target::Detection | Target::Probe => {
      without_route(representation, context)?;
      let length = u8::try_from(file_name.len()).map_err(|_| EncodingError::FileNameLength(file_name.len()))?;
      [&[length][..], file_name.as_bytes(), bytes].concat()
    }
    Target::Toy | Target::Id3v2Skip | Target::Ebml => {
      without_route(representation, context)?;
      bytes.to_vec()
    }
  };
  if input.len() > MAXIMUM_INPUT_LENGTH {
    return Err(EncodingError::TooLong(input.len()));
  }
  Ok(input)
}

/// The code that `representations` give the route's `representation`.
fn code_of(representations: &[(&str, u8)], representation: Option<&str>) -> Result<u8, EncodingError> {
  let name = representation.ok_or(EncodingError::MissingRepresentation)?;
  representations
    .iter()
    .find_map(|&(known, code)| (known == name).then_some(code))
    .ok_or_else(|| EncodingError::UnknownRepresentation(name.to_owned()))
}

/// Refuses `bytes` that a reader or a conversion would not read to the last: none, or another length than the
/// `fixed` one of a conversion's layout.
fn read_whole(bytes: &[u8], fixed: Option<usize>) -> Result<(), EncodingError> {
  if bytes.is_empty() || fixed.is_some_and(|length| bytes.len() != length) {
    return Err(EncodingError::BytesLength(bytes.len()));
  }
  Ok(())
}

/// Refuses a representation or a context for a target that takes neither.
fn without_route(representation: Option<&str>, context: &[u8]) -> Result<(), EncodingError> {
  if representation.is_some() || !context.is_empty() {
    return Err(EncodingError::UnexpectedRoute);
  }
  Ok(())
}

/// The representations of the codec target `target`, each with its code; PCM's for any other target.
fn codec_forms(target: Target) -> &'static [(&'static str, u8)] {
  match target {
    Target::ToyCodec => &TOY_CODEC_REPRESENTATIONS,
    Target::FlacCodec => &FLAC_CODEC_REPRESENTATIONS,
    Target::Opus => OPUS_FORMS,
    Target::Vorbis => VORBIS_FORMS,
    Target::Alac => ALAC_FORMS,
    Target::AacCodec => AAC_FORMS,
    Target::MpegAudioCodec => MPEG_AUDIO_FORMS,
    Target::Ac3Codec => AC3_FORMS,
    Target::TrueHdCodec => TRUEHD_FORMS,
    Target::DtsCodec => DTS_FORMS,
    Target::Ac4Codec => AC4_FORMS,
    Target::Vp8 => VP8_FORMS,
    Target::Vp9 => VP9_FORMS,
    Target::Av1Codec => AV1_FORMS,
    Target::ProRes => PRORES_FORMS,
    Target::MotionJpeg => MOTION_JPEG_FORMS,
    Target::MpegVideoCodec => MPEG_VIDEO_FORMS,
    Target::DvCodec => DV_FORMS,
    Target::Ffv1 => FFV1_FORMS,
    Target::H264Codec => H264_FORMS,
    Target::H265Codec => H265_FORMS,
    Target::H266Codec => H266_FORMS,
    Target::ThreeGppTimedText => TIMED_TEXT_FORMS,
    Target::WebVttCodec => WEBVTT_FORMS,
    Target::VobSubCodec => VOBSUB_FORMS,
    Target::PgsCodec => PGS_FORMS,
    Target::DvbSubtitle => DVB_SUBTITLE_FORMS,
    Target::ImageHeader => IMAGE_FORMS,
    _ => PCM_FORMS,
  }
}

#[cfg(test)]
mod tests {
  use super::{EncodingError, encode};
  use crate::fuzzing_entry_points::constants::MAXIMUM_INPUT_LENGTH;
  use crate::fuzzing_entry_points::readers::READER_REPRESENTATIONS;
  use crate::fuzzing_entry_points::values::VALUE_REPRESENTATIONS;
  use crate::fuzzing_entry_points::{Parser, Target, run};

  #[test]
  fn writes_each_targets_encoding_which_its_entry_point_reads() {
    let codec = encode(Target::ToyCodec, Some("two_byte_lengths"), &[1, 0, 0, 0, 0], "", b"ab").unwrap();
    assert_eq!(codec, b"\x01\x01\x00\x00\x00\x00ab");
    assert_eq!(run(Target::ToyCodec, &codec).parser(), Some(Parser::ToyCodec));
    let named = encode(Target::Detection, None, &[], "movie.mkv", b"not a toy").unwrap();
    assert_eq!(&named[..10], b"\x09movie.mkv");
    assert_eq!(run(Target::Detection, &named).outcome(), "hint_only");
    for target in [Target::Toy, Target::Id3v2Skip, Target::Ebml] {
      assert_eq!(encode(target, None, &[], "a", b"xy").unwrap(), b"xy", "{target:?}");
    }
    // A script of one field of 8 bits, most significant bit first.
    let read = encode(
      Target::Readers,
      Some("bits_most_significant_first"),
      &[1, 8],
      "",
      b"\xab",
    )
    .unwrap();
    assert_eq!(read, b"\x01\x02\x01\x08\xab");
    assert_eq!(run(Target::Readers, &read).outcome(), "read");
    // The checksums of one piece of a byte, and then the rest.
    let checksums = encode(Target::Readers, Some("checksums"), &[1], "", b"ab").unwrap();
    assert_eq!(checksums, b"\x04\x01\x01ab");
    assert_eq!(run(Target::Readers, &checksums).outcome(), "read");
    // A text in UTF-8, the mode 0.
    let text = encode(Target::Values, Some("text"), &[0], "", "café".as_bytes()).unwrap();
    assert_eq!(text, b"\x0c\x00caf\xc3\xa9");
    assert_eq!(run(Target::Values, &text).outcome(), "converted");
    let code = encode(Target::Values, Some("four_character_code"), &[], "", b"isom").unwrap();
    assert_eq!(run(Target::Values, &code).outcome(), "converted");
    // A codec code, an ISO sample entry of an audio stream, its namespace and kind the parameters (plan Phase 4,
    // task 2).
    let codec_code = encode(Target::Values, Some("codec_code"), &[4, 1], "", b"fLaC").unwrap();
    assert_eq!(codec_code, b"\x0d\x04\x01fLaC");
    assert_eq!(run(Target::Values, &codec_code).outcome(), "converted");
    assert!(encode(Target::Values, Some("codec_code"), &[7, 1], "", b"fLaC").is_err());
    // A code of another width than its namespace's is refused as it is encoded, where its seed would be rejected
    // before the registry (the third review of plan Phase 4, task 2); a Matroska `CodecID` has any length.
    for (context, code) in [
      ([4, 1], &b"fLa"[..]),
      ([4, 1], b"fLaC "),
      ([1, 0], b"H26"),
      ([2, 1], &[0xac][..]),
      ([3, 1], &[0; 15][..]),
      ([5, 1], &[0x40, 0][..]),
      ([6, 0], b"raw"),
    ] {
      let refused = encode(Target::Values, Some("codec_code"), &context, "", code);
      assert_eq!(
        refused,
        Err(EncodingError::BytesLength(code.len())),
        "{context:?} {code:?}"
      );
      let input = [&[13][..], &context, code].concat();
      assert_eq!(
        run(Target::Values, &input).outcome(),
        "rejected",
        "{context:?} {code:?}"
      );
    }
    for code in [&b"A"[..], b"A_FLAC", b"A_AAC/MPEG4/LC/SBR"] {
      let encoded = encode(Target::Values, Some("codec_code"), &[0, 1], "", code).unwrap();
      assert_ne!(run(Target::Values, &encoded).outcome(), "rejected", "{code:?}");
    }
    // An instant counted in seconds from 1904, its epoch and unit the parameters, and its count the bytes.
    let instant = encode(Target::Values, Some("instant"), &[1, 0], "", &[0; 8]).unwrap();
    assert_eq!(run(Target::Values, &instant).outcome(), "converted");
  }

  #[test]
  fn names_every_reader_and_conversion_that_their_targets_read() {
    for (name, code) in READER_REPRESENTATIONS {
      let script: &[u8] = if name == "checksums" { &[1] } else { &[0, 8] };
      assert_eq!(
        encode(Target::Readers, Some(name), script, "", b"x").unwrap(),
        [&[code, u8::try_from(script.len()).unwrap()][..], script, b"x"].concat(),
        "{name}"
      );
    }
    let readers: Vec<u8> = READER_REPRESENTATIONS.iter().map(|(_, code)| *code).collect();
    assert_eq!(readers, (0..5).collect::<Vec<u8>>());
    let values: Vec<u8> = VALUE_REPRESENTATIONS.iter().map(|(_, code)| *code).collect();
    assert_eq!(values, (0..14).collect::<Vec<u8>>());
  }

  #[test]
  fn refuses_a_route_that_does_not_fit_its_target() {
    assert_eq!(
      encode(Target::ToyCodec, Some("units"), &[0; 5], "", b"x"),
      Err(EncodingError::UnknownRepresentation("units".to_owned()))
    );
    assert_eq!(
      encode(Target::ToyCodec, None, &[], "", b"x"),
      Err(EncodingError::MissingRepresentation)
    );
    assert_eq!(
      encode(Target::ToyCodec, Some("one_byte_lengths"), &[0], "", b"x"),
      Err(EncodingError::ContextLength(1))
    );
    assert_eq!(
      encode(Target::Toy, Some("one_byte_lengths"), &[], "", b"x"),
      Err(EncodingError::UnexpectedRoute)
    );
    assert_eq!(
      encode(Target::Probe, None, &[0], "", b"x"),
      Err(EncodingError::UnexpectedRoute)
    );
    assert_eq!(
      encode(Target::Probe, None, &[], &"a".repeat(256), b"x"),
      Err(EncodingError::FileNameLength(256))
    );
    assert_eq!(
      encode(Target::Readers, None, &[], "", b"x"),
      Err(EncodingError::MissingRepresentation)
    );
    assert_eq!(
      encode(Target::Readers, Some("bits"), &[], "", b"x"),
      Err(EncodingError::UnknownRepresentation("bits".to_owned()))
    );
    assert_eq!(
      encode(Target::Readers, Some("bytes"), &[0; 256], "", b"x"),
      Err(EncodingError::ContextLength(256))
    );
    assert_eq!(
      encode(Target::Values, Some("language"), &[], "", b"x"),
      Err(EncodingError::UnknownRepresentation("language".to_owned()))
    );
    assert_eq!(
      encode(Target::Id3v2Skip, None, &[0], "", b"x"),
      Err(EncodingError::UnexpectedRoute)
    );
  }

  #[test]
  fn refuses_a_seed_that_would_not_read_its_bytes() {
    let readers = |name: &str, script: &[u8], bytes: &[u8]| encode(Target::Readers, Some(name), script, "", bytes);
    // A script without a read gave `read` without reading a byte, as the second review of plan Phase 3, task 20,
    // found; so does a last read without its parameter, which the entry point passes over.
    assert_eq!(run(Target::Readers, b"\x00\x00ab").outcome(), "read");
    assert_eq!(readers("bytes", &[], b"ab"), Err(EncodingError::IncompleteScript(0)));
    assert_eq!(readers("bytes", &[0], b"ab"), Err(EncodingError::IncompleteScript(1)));
    assert_eq!(
      readers("network_abstraction_unit_payload", &[0, 8, 1], b"ab"),
      Err(EncodingError::IncompleteScript(3))
    );
    assert_eq!(
      readers("checksums", &[], b"ab"),
      Err(EncodingError::IncompleteScript(0))
    );
    assert_eq!(readers("bytes", &[0, 8], b""), Err(EncodingError::BytesLength(0)));
    // A take of no bytes and a field of no bits gave `read` over bytes that they never read, as the third review of
    // plan Phase 3, task 20, found.
    assert_eq!(run(Target::Readers, b"\x00\x02\x14\x00ab").outcome(), "read");
    assert_eq!(run(Target::Readers, b"\x01\x02\x01\x00ab").outcome(), "read");
    assert_eq!(readers("bytes", &[20, 0], b"ab"), Err(EncodingError::NothingRead));
    assert_eq!(
      readers("bits_most_significant_first", &[1, 0], b"ab"),
      Err(EncodingError::NothingRead)
    );
    assert!(readers("bytes", &[20, 0, 20, 1], b"ab").is_ok());
    let values = |name: &str, context: &[u8], bytes: &[u8]| encode(Target::Values, Some(name), context, "", bytes);
    // A context that held the code converted it without the region's byte.
    assert_eq!(run(Target::Values, b"\x0aFAKEx").outcome(), "converted");
    assert_eq!(
      values("four_character_code", b"FAKE", b"x"),
      Err(EncodingError::UnacceptedContext(b"FAKE".to_vec()))
    );
    assert_eq!(
      values("four_character_code", &[], b"x"),
      Err(EncodingError::BytesLength(1))
    );
    assert_eq!(
      values("four_character_code", &[], b"isomx"),
      Err(EncodingError::BytesLength(5))
    );
    assert_eq!(values("guid", &[], &[0; 15]), Err(EncodingError::BytesLength(15)));
    assert_eq!(
      values("instant", &[3, 0], &[0; 8]),
      Err(EncodingError::UnacceptedContext(vec![3, 0]))
    );
    assert_eq!(
      values("instant", &[0, 0], &[0; 10]),
      Err(EncodingError::BytesLength(10))
    );
    assert_eq!(
      values("text", &[12], b"x"),
      Err(EncodingError::UnacceptedContext(vec![12]))
    );
    assert_eq!(
      values("text", &[11, 32], b"x"),
      Err(EncodingError::UnacceptedContext(vec![11, 32]))
    );
    assert_eq!(values("text", &[0], b""), Err(EncodingError::BytesLength(0)));
    assert_eq!(
      values("iso_639_2_code", &[0], b"eng"),
      Err(EncodingError::UnacceptedContext(vec![0]))
    );
    assert!(values("iso_639_2_code", &[], b"eng").is_ok());
  }

  #[test]
  fn an_input_beyond_the_fuzz_runs_length_is_no_seed() {
    let bytes = vec![0_u8; MAXIMUM_INPUT_LENGTH];
    assert_eq!(
      encode(Target::Toy, None, &[], "", &bytes).map(|input| input.len()),
      Ok(MAXIMUM_INPUT_LENGTH)
    );
    assert_eq!(
      encode(Target::Probe, None, &[], "a", &bytes),
      Err(EncodingError::TooLong(MAXIMUM_INPUT_LENGTH + 2))
    );
    assert_eq!(
      encode(Target::ToyCodec, Some("one_byte_lengths"), &[0, 0, 0, 0, 1], "", &bytes),
      Err(EncodingError::TooLong(MAXIMUM_INPUT_LENGTH + 6))
    );
  }
}
