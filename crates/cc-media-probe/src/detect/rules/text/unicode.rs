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

//! The characters of a text in UTF-8 or UTF-16 decoded as Unicode, which an XML document's text reads (the Unicode
//! Standard, section 3.9, Table 3-7, for UTF-8's well-formed sequences, and section 3.8, D71 and D73, for UTF-16's
//! surrogates; W3C XML 1.0, sections 2.2 and 4.3.3): each code unit of a character becomes the character's class, and
//! each code unit of an ill-formed UTF-8 sequence, or an unpaired surrogate, `NO_CHARACTER`, which no XML document
//! holds. The standard library's validator of UTF-8 reads each sequence, its maximal subpart where it is ill-formed.
//! Where the bytes read end inside a UTF-8 sequence or a surrogate pair, the code points whose code units begin with
//! those read are a range, whose classes complete the character (`super::completions`).

use crate::detect::constants::text::{
  CONTINUATION_BYTES, HIGH_SURROGATES, LONGEST_CUT_SEQUENCE, LONGEST_SEQUENCE, LOW_SURROGATES, NO_CHARACTER,
};
use crate::detect::rules::xml::characters::class_of;

/// How a UTF-8 sequence reads from its first byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sequence {
  /// A character: its code point and its bytes.
  Whole(u32, usize),
  /// The bytes read end inside it.
  Cut,
  /// It is ill-formed.
  Ill,
}

/// How the UTF-8 sequence that starts at `lead` of `bytes` reads.
fn sequence(bytes: &[u8], lead: usize) -> Sequence {
  let rest = bytes.get(lead..).unwrap_or_default();
  let window = rest.get(..LONGEST_SEQUENCE).unwrap_or(rest);
  let (valid, ending) = match std::str::from_utf8(window) {
    Ok(text) => (text, None),
    Err(error) => {
      let valid = window.get(..error.valid_up_to()).unwrap_or_default();
      (std::str::from_utf8(valid).unwrap_or_default(), Some(error.error_len()))
    }
  };
  match (valid.chars().next(), ending) {
    (Some(character), _) => Sequence::Whole(u32::from(character), character.len_utf8()),
    (None, Some(None)) => Sequence::Cut,
    (None, _) => Sequence::Ill,
  }
}

/// The last byte of `bytes` at or before `at`, `farthest` before it at most and none before `start`, that continues no
/// sequence: the first byte of the sequence that can hold the byte at `at`.
fn lead(bytes: &[u8], start: usize, at: usize, farthest: usize) -> Option<usize> {
  (0..=farthest)
    .map_while(|back| at.checked_sub(back).filter(|position| *position >= start))
    .find(|position| {
      bytes
        .get(*position)
        .is_some_and(|byte| !CONTINUATION_BYTES.contains(byte))
    })
}

/// The class of the character of UTF-8 that holds the byte at `at` of `bytes`, whose text starts at `start`: the byte
/// where it is ASCII, the class of the sequence that holds it, and `NO_CHARACTER` where no well-formed one does.
pub(crate) fn utf8_class(bytes: &[u8], start: usize, at: usize) -> Option<u8> {
  let byte = *bytes.get(at)?;
  if byte.is_ascii() {
    return Some(byte);
  }
  let farthest = LONGEST_SEQUENCE.saturating_sub(1);
  let class = match lead(bytes, start, at, farthest).map(|lead| (lead, sequence(bytes, lead))) {
    Some((lead, Sequence::Whole(code_point, length))) if lead.saturating_add(length) > at => class_of(code_point),
    _ => NO_CHARACTER,
  };
  Some(class)
}

/// Where the UTF-8 sequence that the end of `bytes`, whose text starts at `start`, cuts starts, if one does.
pub(crate) fn cut_sequence(bytes: &[u8], start: usize) -> Option<usize> {
  let last = bytes.len().checked_sub(1)?;
  let lead = lead(bytes, start, last, LONGEST_CUT_SEQUENCE.saturating_sub(1))?;
  (sequence(bytes, lead) == Sequence::Cut).then_some(lead)
}

/// The least and the greatest code points whose UTF-8 sequences begin with `held`, a sequence that the bytes read cut,
/// and the bytes of those sequences: the byte after the first, where the bytes read do not hold it, the least and the
/// greatest that a well-formed sequence holds after it, and each byte after it any continuation byte.
pub(crate) fn sequence_range(held: &[u8]) -> Option<(u32, u32, usize)> {
  let length = usize::try_from(held.first()?.leading_ones()).ok()?;
  let decode = |second: u8, rest: u8| {
    let bytes: [u8; LONGEST_SEQUENCE] = std::array::from_fn(|index| {
      held
        .get(index)
        .copied()
        .unwrap_or(if index == 1 { second } else { rest })
    });
    match sequence(bytes.get(..length)?, 0) {
      Sequence::Whole(code_point, _) => Some(code_point),
      Sequence::Cut | Sequence::Ill => None,
    }
  };
  let (least, greatest) = (*CONTINUATION_BYTES.start(), *CONTINUATION_BYTES.end());
  let lowest = (least..=greatest).find_map(|second| decode(second, least))?;
  let highest = (least..=greatest).rev().find_map(|second| decode(second, greatest))?;
  Some((lowest, highest, length))
}

/// The class of the character of UTF-16 that holds the code unit at `index`, given each whole code unit by `unit`:
/// the code unit where it is ASCII, the class of the code point of a surrogate pair or of a code unit of its own, and
/// `NO_CHARACTER` for an unpaired surrogate.
pub(crate) fn utf16_class(unit: impl Fn(usize) -> Option<u16>, index: usize) -> Option<u8> {
  let value = unit(index)?;
  if let Some(ascii) = u8::try_from(value).ok().filter(u8::is_ascii) {
    return Some(ascii);
  }
  let pair = if HIGH_SURROGATES.contains(&value) {
    unit(index.saturating_add(1)).map(|low| (value, low))
  } else if LOW_SURROGATES.contains(&value) {
    index.checked_sub(1).and_then(&unit).map(|high| (high, value))
  } else {
    return Some(class_of(u32::from(value)));
  };
  Some(
    pair
      .and_then(|(high, low)| paired(high, low))
      .map_or(NO_CHARACTER, class_of),
  )
}

/// The code point of the surrogate pair of `high` and `low`, none where they are no pair.
fn paired(high: u16, low: u16) -> Option<u32> {
  let pair = HIGH_SURROGATES.contains(&high) && LOW_SURROGATES.contains(&low);
  char::decode_utf16([high, low])
    .next()?
    .ok()
    .filter(|_| pair)
    .map(u32::from)
}

/// The least and the greatest code points of the surrogate pairs that start with `high`, a high surrogate.
pub(crate) fn pair_range(high: u16) -> Option<(u32, u32)> {
  Some((
    paired(high, *LOW_SURROGATES.start())?,
    paired(high, *LOW_SURROGATES.end())?,
  ))
}
