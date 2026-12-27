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
//! The text decoding of the values' target (plan Phase 3, task 12): a text's bytes decoded in an encoding that the
//! input names, in one that the file names and no decoder reads, by the guess for a text that declares none, or after
//! the byte-order mark at its start, among the encodings that the input permits. Each is checked against its
//! encoding's rules, written apart from the decoders: the text decodes exactly where its bytes are well-formed, the
//! decoded text encodes back into its bytes, a leading U+FEFF among them, and the mark is read once, as the review of
//! that task asked.

use super::checked::outcome;
use super::constants::{
  BYTE_ORDER_MARK, BYTE_ORDER_MARK_MODE, GUESS_MODE, HIGH_SURROGATES, KNOWN_ENCODINGS, LARGEST_ASCII,
  LARGEST_CODE_POINT, LOW_SURROGATES, NAMED_ENCODING, NAMED_GUESS_MODE, NAMED_MODE, SURROGATES, TEXT_MODES,
  UNICODE_SCHEMES, UTF8_SEQUENCES, UTF8_TAIL,
};
use crate::Limits;
use crate::input::Budget;
use crate::model::{EncodingName, TextEncoding};
use crate::utilities::{Decoding, TextFinding, byte_order_mark, decode_text, decode_undeclared};

/// Whether `bytes` follow RFC 3629 section 4's sequences of UTF-8, a leading byte-order mark being U+FEFF's.
fn is_utf8(bytes: &[u8]) -> bool {
  let mut rest = bytes;
  while let Some((&first, after)) = rest.split_first() {
    if first <= LARGEST_ASCII {
      rest = after;
      continue;
    }
    let Some((_, second, tails)) = UTF8_SEQUENCES.iter().find(|(firsts, _, _)| firsts.contains(&first)) else {
      return false;
    };
    let Some((head, remainder)) = after.split_at_checked(tails.saturating_add(1)) else {
      return false;
    };
    let Some((second_byte, tail_bytes)) = head.split_first() else {
      return false;
    };
    if !second.contains(second_byte) || !tail_bytes.iter().all(|byte| UTF8_TAIL.contains(byte)) {
      return false;
    }
    rest = remainder;
  }
  true
}

/// The code units of `bytes`, `width` bytes each in the byte order that `big_endian` gives, or none where a unit
/// lacks bytes.
fn units(bytes: &[u8], width: usize, big_endian: bool) -> Option<Vec<u32>> {
  let whole = bytes.len().checked_rem(width)? == 0;
  let value = |unit: &[u8]| {
    let fold = |value: u32, byte: &u8| value.wrapping_shl(u8::BITS) | u32::from(*byte);
    if big_endian {
      unit.iter().fold(0, fold)
    } else {
      unit.iter().rev().fold(0, fold)
    }
  };
  whole.then(|| bytes.chunks(width).map(value).collect())
}

/// Whether the UTF-16 `units` pair every surrogate, a high one before a low one (RFC 2781 section 2.2).
fn pairs_surrogates(units: &[u32]) -> bool {
  let mut expecting_low = false;
  for unit in units {
    if expecting_low != LOW_SURROGATES.contains(unit) {
      return false;
    }
    expecting_low = HIGH_SURROGATES.contains(unit);
  }
  !expecting_low
}

/// Whether `encoding` serializes its code units big-endian.
fn is_big_endian(encoding: &TextEncoding) -> bool {
  matches!(encoding, TextEncoding::Utf16BigEndian | TextEncoding::Utf32BigEndian)
}

/// Whether `bytes` are well-formed in `encoding`: RFC 3629 section 4's sequences for UTF-8, every surrogate paired for
/// UTF-16, and scalar values for UTF-32 (the Unicode Standard 18.0.0, section 3.9, D90); any bytes for a single-byte
/// encoding, whose every byte has a character.
fn is_well_formed(encoding: &TextEncoding, bytes: &[u8]) -> bool {
  let big_endian = is_big_endian(encoding);
  let scalar = |unit: &u32| *unit <= LARGEST_CODE_POINT && !SURROGATES.contains(unit);
  match encoding {
    TextEncoding::Utf8 => is_utf8(bytes),
    TextEncoding::Utf16LittleEndian | TextEncoding::Utf16BigEndian => {
      units(bytes, size_of::<u16>(), big_endian).is_some_and(|units| pairs_surrogates(&units))
    }
    TextEncoding::Utf32LittleEndian | TextEncoding::Utf32BigEndian => {
      units(bytes, size_of::<u32>(), big_endian).is_some_and(|units| units.iter().all(scalar))
    }
    _ => true,
  }
}

/// The bytes of a code unit, given big-endian as `bytes`, in the byte order that `big_endian` gives.
fn ordered<const WIDTH: usize>(mut bytes: [u8; WIDTH], big_endian: bool) -> [u8; WIDTH] {
  if !big_endian {
    bytes.reverse();
  }
  bytes
}

/// The bytes that `text` encodes into in `encoding`, a Unicode encoding scheme or ISO 8859-1, each character's code
/// point there; none for another encoding, or a character beyond ISO 8859-1's 256.
fn encoded(encoding: &TextEncoding, text: &str) -> Option<Vec<u8>> {
  let big_endian = is_big_endian(encoding);
  let utf16 = |unit: u16| ordered(unit.to_be_bytes(), big_endian);
  let utf32 = |unit: u32| ordered(unit.to_be_bytes(), big_endian);
  match encoding {
    TextEncoding::Utf8 => Some(text.as_bytes().to_vec()),
    TextEncoding::Utf16LittleEndian | TextEncoding::Utf16BigEndian => {
      Some(text.encode_utf16().flat_map(utf16).collect())
    }
    TextEncoding::Utf32LittleEndian | TextEncoding::Utf32BigEndian => {
      Some(text.chars().map(u32::from).flat_map(utf32).collect())
    }
    TextEncoding::Iso8859Part1 => text.chars().map(|character| u8::try_from(character).ok()).collect(),
    _ => None,
  }
}

/// Whether `text` has one character a byte of `bytes`, each with the shape of a WHATWG index (section 9.1): a byte
/// below 0x80 gives itself, and one above a character that is not ASCII.
fn has_single_byte_shape(bytes: &[u8], text: &str) -> bool {
  text.chars().count() == bytes.len()
    && bytes.iter().zip(text.chars()).all(|(byte, character)| {
      let ascii = *byte <= LARGEST_ASCII;
      ascii == character.is_ascii() && (!ascii || char::from(*byte) == character)
    })
}

/// Whether `decoding`, of `bytes` in a known `encoding`, has a text exactly where the bytes are well-formed, and a
/// text that gives the bytes again, a leading U+FEFF of every encoding scheme kept, since no decoder drops a mark; a
/// text of Windows-1252 or Mac OS Roman has the shape of its index instead.
fn is_decoded_as_ruled(encoding: &TextEncoding, bytes: &[u8], decoding: &Decoding) -> bool {
  let well_formed = is_well_formed(encoding, bytes);
  match decoding {
    Decoding::Undecoded(finding) => *finding == TextFinding::NotDecoded && !well_formed,
    Decoding::Text(text) => {
      let spelled = match encoding {
        TextEncoding::Windows1252 | TextEncoding::MacRoman => has_single_byte_shape(bytes, text),
        _ => encoded(encoding, text).is_some_and(|encoded| encoded == bytes),
      };
      well_formed && spelled
    }
  }
}

/// Whether `decoding`, of `bytes` in an encoding that no decoder reads, is an empty text for empty bytes and none
/// otherwise.
fn is_named_as_ruled(bytes: &[u8], decoding: &Decoding) -> bool {
  match decoding {
    Decoding::Text(text) => bytes.is_empty() && text.is_empty(),
    Decoding::Undecoded(finding) => !bytes.is_empty() && *finding == TextFinding::EncodingUnsupported,
  }
}

/// The Unicode encoding schemes whose bits `mask` sets, in the order of `KNOWN_ENCODINGS`: the encodings whose
/// byte-order mark a field permits.
fn permitted(mask: u8) -> Vec<TextEncoding> {
  let schemes = KNOWN_ENCODINGS.iter().take(UNICODE_SCHEMES).enumerate();
  let set = |(index, _): &(usize, &TextEncoding)| {
    let bit = u32::try_from(*index).ok().and_then(|bit| mask.checked_shr(bit));
    bit.is_some_and(|shifted| shifted & 1 == 1)
  };
  schemes.filter(set).map(|(_, encoding)| encoding.clone()).collect()
}

/// Whether the byte-order mark `found` at the start of `bytes` is the longest that the U+FEFF of a `permitted`
/// encoding scheme gives there, with its length, and none is found where none is.
fn is_mark_as_ruled(bytes: &[u8], permitted: &[TextEncoding], found: Option<&(TextEncoding, usize)>) -> bool {
  let longest = permitted
    .iter()
    .filter_map(|encoding| Some((encoding, encoded(encoding, BYTE_ORDER_MARK)?)))
    .filter(|(_, mark)| bytes.starts_with(mark))
    .max_by_key(|(_, mark)| mark.len())
    .map(|(encoding, mark)| (encoding, mark.len()));
  longest == found.map(|(encoding, length)| (encoding, *length))
}

/// The text conversion: the first byte names a mode, modulo their number, and the rest are the text's bytes. The
/// outcome is `converted` where the text decoded, `refused` where it did not, and `mismatch` where either breaks a
/// rule of its encoding.
pub(super) fn text(data: &[u8]) -> Option<&'static str> {
  let (&mode, bytes) = data.split_first()?;
  let mut budget = Budget::new(&Limits::new());
  let named = TextEncoding::Other(EncodingName::new(NAMED_ENCODING));
  let (decoding, held) = match mode.checked_rem(TEXT_MODES)? {
    NAMED_MODE => {
      let decoding = decode_text(&mut budget, bytes, &named).ok()?;
      let held = is_named_as_ruled(bytes, &decoding);
      (decoding, held)
    }
    GUESS_MODE => {
      let guess = decode_undeclared(&mut budget, bytes, true, &TextEncoding::Windows1252).ok()?;
      let expected = if is_utf8(bytes) {
        &TextEncoding::Utf8
      } else {
        &TextEncoding::Windows1252
      };
      let held = guess.encoding == expected
        && guess.finding() == TextFinding::EncodingAssumed
        && is_decoded_as_ruled(expected, bytes, &guess.decoding);
      (guess.decoding, held)
    }
    NAMED_GUESS_MODE => {
      let guess = decode_undeclared(&mut budget, bytes, false, &named).ok()?;
      let finding = if bytes.is_empty() {
        TextFinding::EncodingAssumed
      } else {
        TextFinding::EncodingUnsupported
      };
      let held = guess.encoding == &named && guess.finding() == finding && is_named_as_ruled(bytes, &guess.decoding);
      (guess.decoding, held)
    }
    BYTE_ORDER_MARK_MODE => {
      let (&mask, bytes) = bytes.split_first()?;
      let permitted = permitted(mask);
      let found = byte_order_mark(bytes, &permitted);
      let marked = is_mark_as_ruled(bytes, &permitted, found.as_ref());
      let (encoding, length) = found.unwrap_or((TextEncoding::Utf8, 0));
      let rest = bytes.get(length..)?;
      let decoding = decode_text(&mut budget, rest, &encoding).ok()?;
      let held = marked && is_decoded_as_ruled(&encoding, rest, &decoding);
      (decoding, held)
    }
    known => {
      let encoding = KNOWN_ENCODINGS.get(usize::from(known))?;
      let decoding = decode_text(&mut budget, bytes, encoding).ok()?;
      let held = is_decoded_as_ruled(encoding, bytes, &decoding);
      (decoding, held)
    }
  };
  Some(outcome(matches!(decoding, Decoding::Text(_)), held))
}
