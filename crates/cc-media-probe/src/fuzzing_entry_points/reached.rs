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

//! What a target's entry point reached (`docs/design/test-kit.md` section 6.3): the parser that the seed check asks
//! for, its outcome by name, and for a container each stream's header state.

use super::constants::{MISMATCH, REJECTED};
use crate::completeness::HeaderState;

/// A parser that an entry point can reach. Plan Phase 3, task 20, added detection and the full public probe, so the
/// enum is non-exhaustive, as every public enum is, which the second review of plan Phase 3, task 6, found it was not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Parser {
  /// The toy container's walker.
  ToyContainer,
  /// The toy codec's parser.
  ToyCodec,
  /// The FLAC codec header's parser, with its mapping and its details.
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
  /// The readers and the CRC-32 checksums that parsers share.
  Readers,
  /// The conversions of the shared types: languages, media types, exact fractions, instants, channel masks, color
  /// code points, GUIDs and four-character codes.
  Values,
  /// The skip over a leading ID3v2 tag.
  Id3v2Skip,
  /// The EBML layer and the schema of Matroska.
  Ebml,
  /// Detection, through the public API.
  Detection,
  /// The full public probe, through the public API.
  PublicProbe,
}

/// The parser that an input reached, if any, and what it gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
  parser: Option<Parser>,
  outcome: String,
  streams: Vec<HeaderState>,
}

impl Reached {
  /// An input rejected before any parser, with the outcome that rejected it.
  pub(crate) fn rejected(outcome: &'static str) -> Reached {
    Reached {
      parser: None,
      outcome: outcome.to_owned(),
      streams: Vec::new(),
    }
  }

  /// An input that its target's encoding rejects.
  pub(crate) fn malformed_input() -> Reached {
    Reached::rejected(REJECTED)
  }

  /// An input that reached `parser` with `outcome`, and for a container these streams' header states.
  pub(crate) fn at(parser: Parser, outcome: &'static str, streams: Vec<HeaderState>) -> Reached {
    Reached::named(parser, outcome.to_owned()).with_streams(streams)
  }

  /// An input that reached `parser` with `outcome`, a name that the public API gives, such as an error kind's.
  pub(crate) fn named(parser: Parser, outcome: String) -> Reached {
    Reached {
      parser: Some(parser),
      outcome,
      streams: Vec::new(),
    }
  }

  /// The same, with these streams' header states.
  fn with_streams(self, streams: Vec<HeaderState>) -> Reached {
    Reached { streams, ..self }
  }

  /// The parser, or `None` for an input rejected before any parser.
  #[must_use]
  pub fn parser(&self) -> Option<Parser> {
    self.parser
  }

  /// The outcome, as fixtures record it: `rejected` for an input that its encoding rejects, and detection's outcome
  /// for one that a container target's detection rejects.
  #[must_use]
  pub fn outcome(&self) -> &str {
    &self.outcome
  }

  /// For a container, each declared stream's header state, in the order of the report's streams.
  #[must_use]
  pub fn streams(&self) -> &[HeaderState] {
    &self.streams
  }

  /// Whether the target's code and its model disagreed on the input, the outcome `mismatch`, which a fuzz target
  /// reports as a failure (section 6.3).
  #[must_use]
  pub fn is_mismatch(&self) -> bool {
    self.outcome == MISMATCH
  }
}

#[cfg(test)]
mod tests {
  use super::{Parser, Reached};
  use crate::completeness::HeaderState;

  #[test]
  fn keeps_the_parser_the_outcome_and_the_streams_and_tells_a_mismatch() {
    let rejected = Reached::malformed_input();
    assert_eq!(
      (rejected.parser(), rejected.outcome(), rejected.streams()),
      (None, "rejected", &[][..])
    );
    let walked = Reached::at(Parser::ToyContainer, "report", vec![HeaderState::Parsed]);
    assert_eq!(walked.streams(), [HeaderState::Parsed]);
    assert!(!walked.is_mismatch());
    assert!(Reached::at(Parser::Values, "mismatch", Vec::new()).is_mismatch());
    let named = Reached::named(Parser::PublicProbe, "unknown_format".to_owned());
    assert_eq!(
      (named.parser(), named.outcome()),
      (Some(Parser::PublicProbe), "unknown_format")
    );
  }
}
