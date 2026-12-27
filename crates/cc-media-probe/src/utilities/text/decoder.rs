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
//! `Decoder`, an in-house decoder of plan D22, and the characters that it reads from a text's bytes: the Unicode
//! encoding schemes of the Unicode Standard 18.0.0, section 3.10, ISO 8859-1 as the first 256 code points (section
//! 2.8.3), and the single-byte decoder of the WHATWG Encoding Standard (section 9.1) with its indexes for
//! Windows-1252 and Mac OS Roman. Each reads a text whole or not at all: a sequence that is ill-formed is an error
//! (the Unicode Standard 18.0.0, section 3.2.4, C10), and the probe keeps the bytes rather than a guess (G3.4). No
//! decoder looks for a byte-order mark, which a format reads first where its rules allow one (`byte_order_mark`), so
//! a leading U+FEFF is a character of every encoding scheme, as the maintainer chose at the review of plan Phase 3,
//! task 12, which found a UTF-8 mark dropped twice. The strict reader checks with them that an undecoded text read
//! back does not decode (`decodes`), so they are compiled with the `serde` feature too.

use super::constants::{UPPER_HALF_LENGTH, UPPER_HALF_START, UTF16_UNIT_LENGTH, UTF32_UNIT_LENGTH};
use super::tables::{MAC_ROMAN_UPPER_HALF, WINDOWS1252_UPPER_HALF};
use crate::model::TextEncoding;

/// An in-house decoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Decoder {
  /// The UTF-8 encoding scheme (D95; RFC 3629 section 4).
  Utf8,
  /// The UTF-16BE or UTF-16LE encoding scheme (D96, D97; RFC 2781 section 2.2), big-endian where `big_endian` holds.
  Utf16 {
    /// Whether the code units are serialized big-endian.
    big_endian: bool,
  },
  /// The UTF-32BE or UTF-32LE encoding scheme (D99, D100), big-endian where `big_endian` holds.
  Utf32 {
    /// Whether the code units are serialized big-endian.
    big_endian: bool,
  },
  /// ISO 8859-1, each byte the code point of its value: "The first 256 codes follow precisely the arrangement of
  /// ISO/IEC 8859-1" (section 2.8.3).
  Iso8859Part1,
  /// A single-byte encoding whose upper half is `upper_half`: ASCII below 0x80, and the index above.
  SingleByte {
    /// The code points of the bytes 0x80 to 0xFF.
    upper_half: &'static [char; UPPER_HALF_LENGTH],
  },
}

impl Decoder {
  /// The in-house decoder of `encoding`, or none for one that the file names and no decoder reads, or that a newer
  /// version knows (plan D22).
  pub(super) fn of(encoding: &TextEncoding) -> Option<Decoder> {
    match encoding {
      TextEncoding::Utf8 => Some(Decoder::Utf8),
      TextEncoding::Utf16BigEndian => Some(Decoder::Utf16 { big_endian: true }),
      TextEncoding::Utf16LittleEndian => Some(Decoder::Utf16 { big_endian: false }),
      TextEncoding::Utf32BigEndian => Some(Decoder::Utf32 { big_endian: true }),
      TextEncoding::Utf32LittleEndian => Some(Decoder::Utf32 { big_endian: false }),
      TextEncoding::Iso8859Part1 => Some(Decoder::Iso8859Part1),
      TextEncoding::Windows1252 => Some(Decoder::SingleByte {
        upper_half: &WINDOWS1252_UPPER_HALF,
      }),
      TextEncoding::MacRoman => Some(Decoder::SingleByte {
        upper_half: &MAC_ROMAN_UPPER_HALF,
      }),
      TextEncoding::Other(_) | TextEncoding::Unrecognized(_) => None,
    }
  }

  /// Hands each character of `bytes` to `each` in order, and says whether the bytes are well-formed; where they are
  /// not, `each` has seen only the characters before the first ill-formed sequence. A leading U+FEFF is a character
  /// of the text in every encoding scheme: "an initial byte sequence <FF FE> in UTF-16LE is interpreted as text"
  /// (section 3.2.5, C11), and the WHATWG Encoding Standard's decoder of UTF-8 reads `EF BB BF` as U+FEFF too, its
  /// "UTF-8 decode" dropping the mark before the decoder runs (section 6).
  pub(super) fn read(self, bytes: &[u8], each: &mut dyn FnMut(char)) -> bool {
    match self {
      Decoder::Utf8 => std::str::from_utf8(bytes)
        .map(|text| text.chars().for_each(each))
        .is_ok(),
      Decoder::Utf16 { big_endian } => {
        let (units, rest) = bytes.as_chunks::<UTF16_UNIT_LENGTH>();
        let units = units.iter().map(|unit| {
          if big_endian {
            u16::from_be_bytes(*unit)
          } else {
            u16::from_le_bytes(*unit)
          }
        });
        rest.is_empty() && char::decode_utf16(units).all(|character| character.map(&mut *each).is_ok())
      }
      Decoder::Utf32 { big_endian } => {
        let (units, rest) = bytes.as_chunks::<UTF32_UNIT_LENGTH>();
        let value = |unit: &[u8; UTF32_UNIT_LENGTH]| {
          if big_endian {
            u32::from_be_bytes(*unit)
          } else {
            u32::from_le_bytes(*unit)
          }
        };
        rest.is_empty()
          && units
            .iter()
            .all(|unit| char::from_u32(value(unit)).map(&mut *each).is_some())
      }
      Decoder::Iso8859Part1 => {
        for byte in bytes {
          each(char::from(*byte));
        }
        true
      }
      Decoder::SingleByte { upper_half } => bytes.iter().all(|byte| {
        let character = match byte.checked_sub(UPPER_HALF_START) {
          None => Some(char::from(*byte)),
          Some(index) => upper_half.get(usize::from(index)).copied(),
        };
        character.map(&mut *each).is_some()
      }),
    }
  }
}

/// Whether `bytes` decode in `encoding`, or none where no in-house decoder reads it: the strict reader's check that an
/// undecoded text of an encoding that this version decodes holds bytes that do not decode in it, as the review of plan
/// Phase 3, task 12, asked. ISO 8859-1, Windows-1252 and Mac OS Roman give every byte a character, so a text of theirs
/// always decodes.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) fn decodes(encoding: &TextEncoding, bytes: &[u8]) -> Option<bool> {
  Decoder::of(encoding).map(|decoder| decoder.read(bytes, &mut |_| {}))
}
