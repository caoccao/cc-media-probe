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

//! A codec code as its container stores it, in one of the namespaces of `0.1.0`, and its raw identifier, the code in
//! the spelling of its namespace (`api.md` section 6.4; `json-output.md` section 7.3): a text code is its text, a code
//! of bytes is its bytes as stored in lowercase hexadecimal, and a coded number is canonical decimal.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::GUID_BYTES;
use super::constants::{NULL_OCTET, PRINTABLE};
use crate::model::{CodecNamespace, RawCodecIdentifier};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::utilities::{FourCharacterCode, decimal, encode_bytes};

/// A codec code as stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Code<'stored> {
  /// The bytes of a Matroska `CodecID` string element.
  Matroska(&'stored [u8]),
  /// A RIFF four-character code of video, a `BITMAPINFOHEADER`'s `biCompression`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  RiffVideo(FourCharacterCode),
  /// A WAVE format tag, a `WAVEFORMATEX`'s `wFormatTag`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  WaveFormatTag(u16),
  /// The `SubFormat` GUID of an extensible WAVE format, its 16 bytes as stored.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  WaveSubformat([u8; GUID_BYTES]),
  /// An ISO sample entry's format.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  IsoSampleEntry(FourCharacterCode),
  /// An MPEG-4 object type indication.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Mpeg4ObjectType(u8),
  /// A QuickTime sample description's data format.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  QuickTime(FourCharacterCode),
}

impl Code<'_> {
  /// The namespace of the code.
  pub(crate) fn namespace(&self) -> CodecNamespace {
    match self {
      Code::Matroska(_) => CodecNamespace::MatroskaCodecIdentifier,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::RiffVideo(_) => CodecNamespace::RiffFourCharacterCode,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::WaveFormatTag(_) => CodecNamespace::WaveFormatTag,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::WaveSubformat(_) => CodecNamespace::WaveSubformat,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::IsoSampleEntry(_) => CodecNamespace::IsoSampleEntry,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::Mpeg4ObjectType(_) => CodecNamespace::Mpeg4ObjectType,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::QuickTime(_) => CodecNamespace::QuickTimeCode,
    }
  }

  /// The code as a raw identifier, in the spelling of its namespace.
  pub(crate) fn raw_identifier(&self) -> RawCodecIdentifier {
    let value = match self {
      Code::Matroska(stored) => {
        let characters = matroska_characters(stored);
        let mut text = String::with_capacity(stored.len());
        text.extend(characters);
        text
      }
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::RiffVideo(code) | Code::IsoSampleEntry(code) | Code::QuickTime(code) => code.hexadecimal(),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::WaveFormatTag(tag) => decimal(u64::from(*tag)),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::WaveSubformat(guid) => encode_bytes(guid),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Code::Mpeg4ObjectType(object_type) => decimal(u64::from(*object_type)),
    };
    RawCodecIdentifier::new(self.namespace(), value)
  }
}

/// The text of a Matroska `CodecID` stored as `stored`: its bytes before the first null octet, which ends the value
/// (RFC 8794 section 13), each printable ASCII byte as itself and any other as U+FFFD, so that a damaged value keeps
/// its length and matches no code (`api.md` section 6.4).
pub(crate) fn matroska_characters(stored: &[u8]) -> impl Iterator<Item = char> + Clone {
  stored.iter().take_while(|byte| **byte != NULL_OCTET).map(|byte| {
    if PRINTABLE.contains(byte) {
      char::from(*byte)
    } else {
      char::REPLACEMENT_CHARACTER
    }
  })
}
