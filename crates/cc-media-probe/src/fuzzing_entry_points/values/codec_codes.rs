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

//! The codec code of the values' target (plan Phase 4, task 2): a code as its container stores it, in the namespace
//! and for the kind of stream that two bytes name, which the codec registry reads. Its check, written apart from the
//! registry, reads the raw identifier back to the stored code in the spelling of its namespace (`api.md` section 6.4),
//! and holds what the code names to the registry's rules (plan milestone 4D): a codec that has a name, of the kind for
//! which a QuickTime code is registered; a namespace that a code of its own namespace may point to, from a QuickTime
//! code only in a stream of the kind registered for it, and limited to less support only from an ISO sample entry to
//! an object type, as `m4ae`'s is; the codec's configuration only for an object type or an ISO sample entry, limited
//! by none; and nothing for a damaged Matroska code or a `SubFormat` GUID whose tag points on. The code is looked up as
//! a container's field stores it, with any support. A WAVE format tag is read as stored, little-endian
//! (`microsoft-waveformatex`), so that a seed of a file's bytes reaches its codec.

use super::checked::outcome;
use super::constants::{CODEC_NAMESPACES, PRINTABLE_ASCII, QUICKTIME_MPEG4_ENTRIES, STREAM_KINDS};
use super::identifiers::bytes_of;
use crate::model::CodecNamespace;
use crate::registry::{Code, Found, Support, identify};
use crate::utilities::FourCharacterCode;
use crate::{Codec, StreamKind};

/// The code of `stored` in `namespace`, or `None` for bytes of another length than the namespace's codes have; a
/// Matroska `CodecID` has any length, and a WAVE format tag is two bytes, little-endian, as a file stores it.
fn stored_code<'stored>(namespace: &CodecNamespace, stored: &'stored [u8]) -> Option<Code<'stored>> {
  let four = || stored.try_into().ok().map(FourCharacterCode::new);
  match namespace {
    CodecNamespace::MatroskaCodecIdentifier => Some(Code::Matroska(stored)),
    CodecNamespace::RiffFourCharacterCode => four().map(Code::RiffVideo),
    CodecNamespace::WaveFormatTag => Some(Code::WaveFormatTag(u16::from_le_bytes(stored.try_into().ok()?))),
    CodecNamespace::WaveSubformat => Some(Code::WaveSubformat(stored.try_into().ok()?)),
    CodecNamespace::IsoSampleEntry => four().map(Code::IsoSampleEntry),
    CodecNamespace::Mpeg4ObjectType => match stored {
      [object_type] => Some(Code::Mpeg4ObjectType(*object_type)),
      _ => None,
    },
    CodecNamespace::QuickTimeCode => four().map(Code::QuickTime),
    _ => None,
  }
}

/// The namespace that `byte` names, modulo their number.
fn namespace_of(byte: u8) -> Option<&'static CodecNamespace> {
  CODEC_NAMESPACES.get(usize::from(byte).checked_rem(CODEC_NAMESPACES.len())?)
}

/// Whether `stored` is a code of the namespace that `namespace_byte` names, as the conversion reads it: exactly the
/// bytes of a code of its namespace, and any number for a Matroska `CodecID`, so that a seed's route of another width
/// is refused when it is encoded, not when its seed runs.
pub(super) fn holds_code(namespace_byte: u8, stored: &[u8]) -> bool {
  namespace_of(namespace_byte).is_some_and(|namespace| stored_code(namespace, stored).is_some())
}

/// Whether `value` is `number` in canonical decimal, digits alone without a leading 0 but for 0 itself, as the
/// standard library writes an integer.
fn canonical(value: &str, number: u64) -> bool {
  value == number.to_string()
}

/// Whether `value` spells `code`, stored as `stored`: a Matroska `CodecID` as its characters before the first null
/// octet, each printable byte itself and any other U+FFFD; a code of bytes as their lowercase hexadecimal; and a
/// coded number in canonical decimal.
fn spells(code: &Code<'_>, stored: &[u8], value: &str) -> bool {
  match code {
    Code::Matroska(_) => {
      let text: Vec<u8> = stored.iter().copied().take_while(|byte| *byte != 0).collect();
      let characters: Vec<char> = value.chars().collect();
      characters.len() == text.len()
        && characters.iter().zip(&text).all(|(character, byte)| {
          let expected = if PRINTABLE_ASCII.contains(byte) {
            char::from(*byte)
          } else {
            char::REPLACEMENT_CHARACTER
          };
          *character == expected
        })
    }
    Code::WaveFormatTag(tag) => canonical(value, u64::from(*tag)),
    Code::Mpeg4ObjectType(object_type) => canonical(value, u64::from(*object_type)),
    _ => bytes_of(value).as_deref() == Some(stored),
  }
}

/// Whether `codec`, which `code` names in a stream of `kind`, is one that the registry may name: a codec with a name,
/// never the toy codec, and of the kind of the stream for a QuickTime code, which each source registers for one kind.
fn names(codec: &Codec, code: &Code<'_>, kind: &StreamKind) -> bool {
  let of_kind = !matches!(code, Code::QuickTime(_)) || codec.kind().as_ref() == Some(kind);
  codec.name().is_some() && !matches!(codec, Codec::Toy) && of_kind
}

/// Whether `code`, in a stream of `kind`, may name its codec by a code of `namespace`: a Matroska `CodecID` by a RIFF
/// four-character code or a WAVE format tag in its private data; an ISO sample entry by an MPEG-4 object type or an
/// original format; a WAVE format tag by a `SubFormat` GUID; and a QuickTime code by an object type, `mp4v` only in a
/// video stream and `mp4a` only in an audio one.
fn points_to(code: &Code<'_>, namespace: &CodecNamespace, kind: &StreamKind) -> bool {
  match code {
    Code::Matroska(_) => matches!(
      namespace,
      CodecNamespace::RiffFourCharacterCode | CodecNamespace::WaveFormatTag
    ),
    Code::IsoSampleEntry(_) => matches!(
      namespace,
      CodecNamespace::Mpeg4ObjectType | CodecNamespace::IsoSampleEntry
    ),
    Code::WaveFormatTag(_) => *namespace == CodecNamespace::WaveSubformat,
    Code::QuickTime(stored) => {
      *namespace == CodecNamespace::Mpeg4ObjectType && QUICKTIME_MPEG4_ENTRIES.contains(&(stored.bytes(), kind.clone()))
    }
    _ => false,
  }
}

/// Whether `most`, the most support of the codec that `code` points to in `namespace`, is a limit that the registry may
/// set: any for an ISO sample entry whose object type names its codec, such as the identification alone of an MPEG-4
/// audio enhancement layer, and none, `Parsed`, for every other pointer.
fn limits(code: &Code<'_>, namespace: &CodecNamespace, most: Support) -> bool {
  most == Support::Parsed || (matches!(code, Code::IsoSampleEntry(_)) && *namespace == CodecNamespace::Mpeg4ObjectType)
}

/// Whether the configuration of a codec of `code` may name it: object type 0x40's, by its audio object type, and an
/// ISO sample entry's, such as the namespace field of an XML subtitle entry or the `mime_format` of a text one.
fn configured(code: &Code<'_>) -> bool {
  matches!(code, Code::Mpeg4ObjectType(_) | Code::IsoSampleEntry(_))
}

/// The outcome of `data`, a byte that names the namespace and one that names the kind of stream, each modulo their
/// number, then the code as stored, or `None` for too few bytes or a code of another length than its namespace's:
/// `converted` where the registry names a codec, another namespace or the configuration, and `refused` where the code
/// takes the fallback.
pub(super) fn codec_code(data: &[u8]) -> Option<&'static str> {
  let [namespace_byte, kind_byte, stored @ ..] = data else {
    return None;
  };
  let namespace = namespace_of(*namespace_byte)?;
  let kind = STREAM_KINDS.get(usize::from(*kind_byte).checked_rem(STREAM_KINDS.len())?)?;
  let code = stored_code(namespace, stored)?;
  let identity = identify(&code, kind, Support::Parsed);
  let raw = &identity.raw_identifier;
  let spelled = raw.namespace() == namespace && spells(&code, stored, raw.value());
  let damaged = matches!(code, Code::Matroska(_)) && raw.value().contains(char::REPLACEMENT_CHARACTER);
  let (converted, held) = match &identity.found {
    Found::Codec(codec, _) => (true, !damaged && names(codec, &code, kind)),
    Found::Elsewhere(elsewhere, most) => (
      true,
      !damaged && points_to(&code, elsewhere, kind) && limits(&code, elsewhere, *most),
    ),
    Found::Configuration(most) => (true, !damaged && configured(&code) && *most == Support::Parsed),
    Found::Unknown => (false, true),
  };
  Some(outcome(converted, spelled && held))
}
