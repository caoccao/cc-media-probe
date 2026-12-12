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
  CODE_SEPARATOR, CONFIGURATION_BOX_CODE, COOKIE, IDENTIFICATION, LEGACY, MISMATCH, PCM_BOX, SOUND, WAVE,
};
use super::encoding::decode_context;
use super::{Parser, Reached};
use crate::Limits;
use crate::codecs::audio::{
  alac, opus, pcm,
  record::{Fields, Parser as RecordParser},
  vorbis,
};
use crate::codecs::{Assembled, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::details::CodecDetails;
use crate::input::Budget;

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
  match input {
    [IDENTIFICATION, rest @ ..] => check::<vorbis::VorbisHeader>(Parser::Vorbis, (), rest),
    _ => Reached::malformed_input(),
  }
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

fn check<Header: Fields>(parser: Parser, format: Header::Format, rest: &[u8]) -> Reached {
  let Some((framing, context, bytes)) = decode_context(rest) else {
    return Reached::malformed_input();
  };
  let input = (framing, format);
  let result = RecordParser::<Header>::parse(input, context, bytes, Header::default(), true);
  let ending = match result.outcome {
    Outcome::Parsed(fields) => Assembled::Parsed(fields),
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    _ => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: result.established != Header::default(),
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
  use super::{alac, opus, pcm, vorbis};
  use crate::fuzzing_entry_points::{EncodingError, Target, encode};

  #[test]
  fn rejects_unknown_representations_and_incomplete_contexts_before_parsing() {
    for target in [opus, vorbis, alac, pcm] {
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
