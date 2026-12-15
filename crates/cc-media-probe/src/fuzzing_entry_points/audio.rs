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

//! Codec targets for self-contained audio records (test kit sections 6.2 and 6.3). Compare a single
//! call with one-byte assembly, then check the normalized fields, diagnostics and the detail status.

use super::assembled::{assembled, out_of_reach};
use super::constants::{
  AAC_ROUTES, AC3_ROUTES, AC4_CODEC_STRING, AC4_ROUTES, CODE_SEPARATOR, CONFIGURATION_BOX_CODE, COOKIE, DTS_ROUTES,
  FRAME_HEADER, IDENTIFICATION, LEGACY, MISMATCH, PCM_BOX, SOUND, TRUEHD_ROUTES, WAVE,
};
use super::encoding::decode_context;
use super::{Parser, Reached};
use crate::codecs::audio::{
  aac, ac3, ac4, alac, dts, mpeg_audio, opus, pcm,
  record::{Fields, Parser as RecordParser},
  truehd, vorbis,
};
use crate::codecs::{Assembled, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::details::CodecDetails;
use crate::input::Budget;
use crate::registry::{Found, Support};
use crate::{Codec, Limits};

/// Runs the identification header or the Opus-specific ISO box.
#[must_use]
pub fn opus(input: &[u8]) -> Reached {
  let Some((&code, rest)) = input.split_first() else {
    return Reached::malformed_input();
  };
  let format = match code {
    IDENTIFICATION => opus::Format::Identification,
    CONFIGURATION_BOX_CODE => opus::Format::Configuration,
    _ => return Reached::malformed_input(),
  };
  check::<opus::OpusHeader>(Parser::Opus, format, rest)
}

/// Runs a Vorbis I identification header.
#[must_use]
pub fn vorbis(input: &[u8]) -> Reached {
  single::<vorbis::VorbisHeader>(input, IDENTIFICATION, Parser::Vorbis)
}

/// Runs an ALAC magic cookie with or without the legacy wrapper.
#[must_use]
pub fn alac(input: &[u8]) -> Reached {
  match input {
    [COOKIE, rest @ ..] => check::<alac::AlacHeader>(Parser::Alac, alac::Format::Cookie, rest),
    [LEGACY, rest @ ..] => check::<alac::AlacHeader>(Parser::Alac, alac::Format::Legacy, rest),
    _ => Reached::malformed_input(),
  }
}

/// Runs a WAVE format, QuickTime sound description or ISO PCM configuration. A sample entry code
/// precedes the framing and length in the last two forms.
#[must_use]
pub fn pcm(input: &[u8]) -> Reached {
  let (format, rest) = match input {
    [WAVE, rest @ ..] => (pcm::Format::Wave, rest),
    [kind @ (SOUND | PCM_BOX), rest @ ..] => {
      let Some((&code, context)) = rest.split_first_chunk() else {
        return Reached::malformed_input();
      };
      let format = if *kind == SOUND {
        pcm::Format::Sound(code)
      } else if matches!(code, pcm::constants::INTEGER_ENTRY | pcm::constants::FLOAT_ENTRY) {
        pcm::Format::Configuration(code)
      } else {
        return Reached::malformed_input();
      };
      (format, context)
    }
    _ => return Reached::malformed_input(),
  };
  check::<pcm::PcmHeader>(Parser::Pcm, format, rest)
}

/// Runs the MPEG-4 audio configuration or ADTS reader.
#[must_use]
pub fn aac_codec(input: &[u8]) -> Reached {
  routed::<aac::AacHeader>(input, Parser::AacCodec, AAC_ROUTES)
}

/// Runs the MPEG audio layer I, II or III header reader.
#[must_use]
pub fn mpeg_audio_codec(input: &[u8]) -> Reached {
  single::<mpeg_audio::MpegAudioHeader>(input, FRAME_HEADER, Parser::MpegAudioCodec)
}

/// Runs the AC-3 and E-AC-3 syncframe and specific box reader.
#[must_use]
pub fn ac3_codec(input: &[u8]) -> Reached {
  routed::<ac3::Ac3Header>(input, Parser::Ac3Codec, AC3_ROUTES)
}

/// Runs the TrueHD major sync and MLP specific box reader.
#[must_use]
pub fn truehd_codec(input: &[u8]) -> Reached {
  routed::<truehd::TrueHdHeader>(input, Parser::TrueHdCodec, TRUEHD_ROUTES)
}

/// Runs the DTS frame and DTS specific box reader.
#[must_use]
pub fn dts_codec(input: &[u8]) -> Reached {
  routed::<dts::DtsHeader>(input, Parser::DtsCodec, DTS_ROUTES)
}

/// Runs the AC-4 specific box reader, whose codecs parameter a parsed header gives in its form and a cut never gives (TS
/// 103 190-2 section E.13).
#[must_use]
pub fn ac4_codec(input: &[u8]) -> Reached {
  let reached = routed::<ac4::Ac4Header>(input, Parser::Ac4Codec, AC4_ROUTES);
  if reached.parser().is_none() || codec_string_holds(input) {
    reached
  } else {
    Reached::at(Parser::Ac4Codec, MISMATCH, Vec::new())
  }
}

/// Whether the AC-4 codecs parameter of `input`'s header has its form where the header is parsed, which alone a container
/// asks it of, and is absent where a cut or a later version stops the reading before the presentations' end; a box
/// whose fields its end contradicts after them is malformed whatever it would give.
fn codec_string_holds(input: &[u8]) -> bool {
  let Some((framing, context, bytes)) = input.get(1..).and_then(decode_context) else {
    return true;
  };
  let input = (framing, ac4::Format::ConfigurationBox);
  let result = RecordParser::<ac4::Ac4Header>::parse(input, context, bytes, ac4::Ac4Header::default(), true);
  let (prefix, length) = AC4_CODEC_STRING;
  match result.outcome {
    Outcome::Parsed(header) => {
      ac4::codec_string(&header).is_none_or(|string| string.starts_with(prefix) && string.len() == length)
    }
    Outcome::Malformed => true,
    _ => ac4::codec_string(&result.established).is_none(),
  }
}

/// Runs `input` through `Header`'s reader in the representation of `forms` whose code begins it.
fn routed<Header: Fields>(input: &[u8], parser: Parser, forms: &[(u8, Header::Format)]) -> Reached {
  let Some((code, rest)) = input.split_first() else {
    return Reached::malformed_input();
  };
  match forms.iter().find(|(known, _)| known == code) {
    Some(&(_, format)) => check::<Header>(parser, format, rest),
    None => Reached::malformed_input(),
  }
}

fn single<Header: Fields<Format = ()>>(input: &[u8], representation: u8, parser: Parser) -> Reached {
  match input {
    [code, rest @ ..] if *code == representation => check::<Header>(parser, (), rest),
    _ => Reached::malformed_input(),
  }
}

/// Exercise ISO mapping separately from non-ISO callers of the same codec grammar.
fn configuration_agrees(object: Option<u8>, mapped: Option<&Codec>) -> bool {
  let Some(object) = object else {
    return mapped == Some(&Codec::Unknown);
  };
  let resolved = match mpeg_audio::resolve(Some(object), Support::Parsed) {
    Found::Codec(codec, _) => codec,
    _ => Codec::Unknown,
  };
  mapped == Some(&resolved) && mpeg_audio::codec_string(mpeg_audio::CONFIGURATION, Some(object)).is_some()
}

fn check<Header: Fields>(parser: Parser, format: Header::Format, rest: &[u8]) -> Reached {
  let Some((framing, context, bytes)) = decode_context(rest) else {
    return Reached::malformed_input();
  };
  let input = (framing, format);
  let result = RecordParser::<Header>::parse(input, context, bytes, Header::default(), true);
  let ending = match result.outcome {
    Outcome::Parsed(fields) => Assembled::Parsed(fields),
    Outcome::PartiallyParsedByDesign(()) => Assembled::PartiallyParsedByDesign(()),
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    _ => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: result.established.has_fields(),
      attempted: framing == Framing::Packet || !bytes.is_empty(),
    },
  };
  let mut budget = Budget::new(&Limits::new().with_retained_data(u64::MAX));
  let holds = result
    .established
    .mapped(&ending, bytes, &mut budget, 0)
    .is_ok_and(|mapped| {
      let status = ending.status();
      let fits = match (&mapped.details, parser) {
        (CodecDetails::Aac(value), Parser::AacCodec) => {
          value.fits_status(&status)
            && match value.audio_object_type() {
              None => matches!(ending, Assembled::Malformed) || mapped.audio.codec == Some(Codec::Aac),
              object => configuration_agrees(object, mapped.audio.codec.as_ref()),
            }
        }
        (CodecDetails::MpegAudio(value), Parser::MpegAudioCodec) => value.fits_status(&status),
        (CodecDetails::MpegAudio(value), Parser::AacCodec) => {
          value.fits_status(&status) && configuration_agrees(value.audio_object_type(), mapped.audio.codec.as_ref())
        }
        (CodecDetails::AudioSpecificConfiguration(value), Parser::AacCodec) => {
          value.fits_status(&status) && configuration_agrees(value.audio_object_type(), mapped.audio.codec.as_ref())
        }
        (CodecDetails::Ac3(value), Parser::Ac3Codec) => {
          value.fits_status(&status) && mapped.audio.codec.as_ref().is_none_or(|codec| *codec == Codec::Ac3)
        }
        (CodecDetails::EnhancedAc3(value), Parser::Ac3Codec) => {
          value.fits_status(&status)
            && mapped
              .audio
              .codec
              .as_ref()
              .is_none_or(|codec| *codec == Codec::EnhancedAc3)
        }
        (CodecDetails::TrueHd(value), Parser::TrueHdCodec) => {
          value.fits_status(&status) && mapped.audio.codec.is_none()
        }
        (CodecDetails::Dts(value), Parser::DtsCodec) => value.fits_status(&status) && mapped.audio.codec.is_none(),
        (CodecDetails::Ac4(value), Parser::Ac4Codec) => value.fits_status(&status) && mapped.audio.codec.is_none(),
        (CodecDetails::Opus(value), Parser::Opus) => value.fits_status(&status),
        (CodecDetails::Vorbis(value), Parser::Vorbis) => value.fits_status(&status),
        (CodecDetails::Alac(value), Parser::Alac) => value.fits_status(&status),
        (CodecDetails::Pcm(value), Parser::Pcm) => value.fits_status(&status),
        _ => false,
      };
      fits
        && mapped
          .audio
          .channel_layout
          .as_ref()
          .is_none_or(|layout| u64::try_from(layout.channels().len()).ok() == mapped.audio.channel_count)
        && mapped
          .findings
          .iter()
          .all(|finding| finding.description().1.contains(CODE_SEPARATOR))
    });
  // A malformed record also has a prefix. A change of delivery must preserve its details.
  let delivered = assembled::<RecordParser<Header>>(&out_of_reach(), input, context, bytes);
  let agrees = holds && delivered.ending() == Some(&ending) && *delivered.established() == result.established;
  Reached::at(
    parser,
    if agrees { result.outcome.name() } else { MISMATCH },
    Vec::new(),
  )
}

#[cfg(test)]
mod tests {
  use super::{aac_codec, ac3_codec, ac4_codec, alac, dts_codec, mpeg_audio_codec, opus, pcm, truehd_codec, vorbis};
  use crate::fuzzing_entry_points::{EncodingError, Target, encode};

  #[test]
  fn rejects_unknown_representations_and_incomplete_contexts_before_parsing() {
    for target in [
      opus,
      vorbis,
      alac,
      pcm,
      aac_codec,
      mpeg_audio_codec,
      ac3_codec,
      truehd_codec,
      dts_codec,
      ac4_codec,
    ] {
      for input in [&[][..], &[255], &[0, 0], &[0, 0, 0, 0, 0, 2, 1]] {
        assert_eq!(target(input).parser(), None);
      }
    }
    let encode_box = |context: &[u8]| encode(Target::Pcm, Some("configuration_box"), context, "", &[0]);
    assert!(matches!(encode_box(&[0; 5]), Err(EncodingError::ContextLength(5))));
    assert!(matches!(encode_box(&[0; 9]), Err(EncodingError::UnacceptedContext(_))));
    assert_eq!(pcm(&[2, 0, 0, 0, 0, 1, 0, 0, 0, 0]).parser(), None);
    assert_eq!(pcm(&[1, 0, 0, 0]).parser(), None);
    assert!(pcm(&encode_box(b"ipcm\x01\0\0\0\0").unwrap()).parser().is_some());
  }
}
