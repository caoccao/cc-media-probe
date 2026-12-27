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

//! The characters that can complete a character of which the bytes read hold a part (`docs/design/detection.md`
//! section 5.3), each with the code units that it takes: a UTF-16 code unit of which one byte was read, completed by
//! each value of its other byte; and, where an XML document's text is decoded as Unicode, a high surrogate whose low
//! surrogate was not read, completed as a pair or left unpaired, and a UTF-8 sequence that the bytes read cut, completed
//! by each code point whose sequence begins with the bytes read, or left ill-formed. A completion outside ASCII is a
//! class (`super::unicode`), so that a few judgments cover every value, as the review of the third part of plan Phase
//! 3, task 18, needed, which read a character that only continues an XML name start a processing instruction's target.

use super::unicode::{pair_range, sequence_range};
use crate::detect::constants::text::{
  HIGH_SURROGATES, LAST_ASCII, LONGEST_SEQUENCE, LOW_SURROGATES, NO_CHARACTER, NON_ASCII, OUTSIDE_ASCII,
  SURROGATE_PAIR_UNITS,
};
use crate::detect::rules::xml::characters::{class_of, classes_between};

/// The completions of a character of which the bytes read hold a part: the characters of ASCII among them, one code
/// unit each, and the classes outside ASCII with the code units that each takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Completions {
  ascii: u128,
  outside: u32,
}

impl Completions {
  /// The completions of a UTF-16 code unit of which the bytes read hold one byte, `byte`, its most significant where
  /// `big_endian` holds: each value of its other byte, a character of ASCII or one outside it, `NON_ASCII`, or,
  /// decoded as Unicode where `unicode` holds, the class of the character that it starts.
  pub(crate) fn of_unit(byte: u8, big_endian: bool, unicode: bool) -> Self {
    (0..=u8::MAX).fold(Self::default(), |completions, other| {
      let unit = if big_endian {
        u16::from_be_bytes([byte, other])
      } else {
        u16::from_le_bytes([byte, other])
      };
      match u8::try_from(unit).ok().filter(u8::is_ascii) {
        Some(ascii) => completions.with(ascii, 1),
        None if unicode => completions.with_unit(unit),
        None => completions.with(NON_ASCII, 1),
      }
    })
  }

  /// The completions of a high surrogate, `high`, whose low surrogate the bytes read do not hold: a surrogate pair's
  /// character, or `NO_CHARACTER` where the code unit after it is no low surrogate.
  pub(crate) fn of_pair(high: u16) -> Self {
    let classes = pair_range(high)
      .into_iter()
      .flat_map(|(first, last)| classes_between(first, last));
    classes
      .fold(Self::default(), |completions, class| {
        completions.with(class, SURROGATE_PAIR_UNITS)
      })
      .with(NO_CHARACTER, 1)
  }

  /// The completions of a UTF-8 sequence that the bytes read cut, `held`: the class of each code point whose sequence
  /// begins with them, or `NO_CHARACTER` for each byte read where the byte after them continues no such sequence.
  pub(crate) fn of_sequence(held: &[u8]) -> Self {
    let range = sequence_range(held);
    let classes = range
      .into_iter()
      .flat_map(|(first, last, length)| classes_between(first, last).map(move |class| (class, length)));
    classes
      .fold(Self::default(), |completions, (class, length)| {
        completions.with(class, length)
      })
      .with(NO_CHARACTER, held.len())
  }

  /// The completions of the code unit `unit` outside ASCII, decoded as Unicode, where the bytes read end after it.
  fn with_unit(self, unit: u16) -> Self {
    if HIGH_SURROGATES.contains(&unit) {
      let pair = Self::of_pair(unit);
      Self {
        ascii: self.ascii | pair.ascii,
        outside: self.outside | pair.outside,
      }
    } else if LOW_SURROGATES.contains(&unit) {
      self.with(NO_CHARACTER, 1)
    } else {
      self.with(class_of(u32::from(unit)), 1)
    }
  }

  /// These completions and `character`, which takes `units` code units.
  fn with(self, character: u8, units: usize) -> Self {
    if character.is_ascii() {
      let ascii = 1_u128.checked_shl(u32::from(character)).unwrap_or_default();
      return Self {
        ascii: self.ascii | ascii,
        ..self
      };
    }
    let class = OUTSIDE_ASCII.iter().position(|class| *class == character);
    let outside = class
      .and_then(|class| index(class, units))
      .and_then(|index| 1_u32.checked_shl(index))
      .unwrap_or_default();
    Self {
      outside: self.outside | outside,
      ..self
    }
  }

  /// Each completion: a character or a class, and the code units that it takes.
  pub(crate) fn iter(self) -> impl Iterator<Item = (u8, usize)> {
    let set = |bits: u128, index: u32| bits.checked_shr(index).is_some_and(|bits| bits & 1 == 1);
    let ascii = (0..=LAST_ASCII)
      .filter(move |character| set(self.ascii, u32::from(*character)))
      .map(|character| (character, 1));
    let outside = OUTSIDE_ASCII
      .into_iter()
      .enumerate()
      .flat_map(move |(class, character)| {
        (1..=LONGEST_SEQUENCE)
          .filter(move |units| index(class, *units).is_some_and(|index| set(u128::from(self.outside), index)))
          .map(move |units| (character, units))
      });
    ascii.chain(outside)
  }

  /// The completions that a rule is judged with: each but `NO_CHARACTER`, which no text that the rules decode as
  /// Unicode holds (W3C XML 1.0, section 2.2, `[2] Char`), so that a rule over it rules the format out and leaves the
  /// least length that the others wait for as it is.
  pub(crate) fn judged(self) -> impl Iterator<Item = (u8, usize)> {
    self.iter().filter(|(character, _)| *character != NO_CHARACTER)
  }

  /// The only completion, where there is one.
  pub(crate) fn single(self) -> Option<(u8, usize)> {
    let mut each = self.iter();
    match (each.next(), each.next()) {
      (Some(only), None) => Some(only),
      _ => None,
    }
  }

  /// The only character of ASCII among the completions, where there is one.
  pub(crate) fn ascii_alone(self) -> Option<u8> {
    let alone = self.ascii.is_power_of_two();
    alone.then(|| u8::try_from(self.ascii.trailing_zeros()).ok()).flatten()
  }
}

/// The bit of the completions outside ASCII that the class at `class` of `OUTSIDE_ASCII` takes with `units` code
/// units.
fn index(class: usize, units: usize) -> Option<u32> {
  let index = class
    .checked_mul(LONGEST_SEQUENCE)?
    .checked_add(units.checked_sub(1)?)?;
  u32::try_from(index).ok()
}
