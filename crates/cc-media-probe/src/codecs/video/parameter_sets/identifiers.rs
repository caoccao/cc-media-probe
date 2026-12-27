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

//! ITU-T H.264, sections 7.4.2.1.1 and 7.4.2.2, ITU-T H.265, sections 7.4.3.1 to 7.4.3.3, and ITU-T H.266, sections
//! 7.4.3.3 to 7.4.3.5: a set of parameter set identifiers in storage of a fixed size, one bit for each of the 256 that an H.264 picture parameter set can have,
//! those of every other kind of set among them, which the walk of a stream's own data keeps of the sets that it counts
//! without keeping them, and the findings of a damaged activation name (`api.md` section 11.5; R36). An identifier
//! beyond 255, which no kind of set allows and an Exp-Golomb code gives all the same, is kept as it is, the first eight
//! of a set, so that a set not kept hides no link to another of them (the review of revision 261 of plan Phase 4, task
//! 9); once more differ, the set may hold any of them.

use super::constants::{
  ACTIVATION_UNANSWERED, IDENTIFIER_WORDS, IDENTIFIERS_BEYOND, IDENTIFIERS_NONE, LIST_SEPARATOR, LISTED_IDENTIFIERS,
  PICTURE_SETS_READ, SEQUENCE_SETS_READ, UNLISTED_IDENTIFIERS,
};

/// The bits of each word of the set.
const WORD_BITS: u32 = u64::BITS;

/// A set of parameter set identifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Identifiers {
  /// One bit for each identifier from 0 to 255, bit `i % 64` of word `i / 64` for identifier `i`.
  words: [u64; IDENTIFIER_WORDS],
  /// The first identifiers beyond 255, each once, in the order added, and 0, which is none of them, in the places
  /// after.
  beyond: [u32; UNLISTED_IDENTIFIERS],
  /// Whether the set holds more identifiers beyond 255 than those, or a set whose identifier is not known, either of
  /// which any identifier beyond the words may then be.
  more: bool,
}

impl Identifiers {
  /// The word and the bit of `identifier`, none beyond 255.
  fn place(identifier: u32) -> Option<(usize, u64)> {
    let word = usize::try_from(identifier.checked_div(WORD_BITS)?).ok()?;
    let bit = 1_u64.wrapping_shl(identifier.checked_rem(WORD_BITS)?);
    (identifier < LISTED_IDENTIFIERS).then_some((word, bit))
  }

  /// Adds `identifier`, or, where it is not known or has no place, marks the set as holding any beyond the words.
  pub(crate) fn insert(&mut self, identifier: Option<u32>) {
    let Some(identifier) = identifier else {
      self.more = true;
      return;
    };
    if let Some((word, bit)) = Self::place(identifier) {
      if let Some(slot) = self.words.get_mut(word) {
        *slot |= bit;
      }
      return;
    }
    let mut places = self.beyond.iter_mut();
    match places.find(|place| **place == 0 || **place == identifier) {
      Some(place) => *place = identifier,
      None => self.more = true,
    }
  }

  /// Adds every identifier of `other`, those beyond 255 in the order that it holds them in, so that this set keeps the
  /// first of both together (the review of revision 262 of plan Phase 4, task 9).
  pub(crate) fn join(&mut self, other: &Self) {
    for (word, others) in self.words.iter_mut().zip(other.words) {
      *word |= others;
    }
    for identifier in other.beyond.into_iter().filter(|&identifier| identifier != 0) {
      self.insert(Some(identifier));
    }
    self.more |= other.more;
  }

  /// Whether the set may hold `identifier`.
  pub(crate) fn contains(&self, identifier: u32) -> bool {
    match Self::place(identifier) {
      Some((word, bit)) => self.words.get(word).is_some_and(|slot| slot & bit != 0),
      None => self.more || self.beyond.contains(&identifier),
    }
  }

  /// The identifiers beyond 255 that the set keeps, in ascending order.
  fn unlisted(&self) -> impl Iterator<Item = u32> + use<> {
    let mut beyond = self.beyond;
    beyond.sort_unstable();
    beyond.into_iter().filter(|&identifier| identifier != 0)
  }

  /// The identifiers of the set, in ascending order and separated by commas, with those that it does not keep named
  /// together.
  pub(crate) fn names(&self) -> String {
    let listed = (0..LISTED_IDENTIFIERS).filter(|&identifier| self.contains(identifier));
    let mut names: Vec<String> = listed
      .chain(self.unlisted())
      .map(|identifier| identifier.to_string())
      .collect();
    if self.more {
      names.push(IDENTIFIERS_BEYOND.to_owned());
    }
    if names.is_empty() {
      IDENTIFIERS_NONE.to_owned()
    } else {
      names.join(LIST_SEPARATOR)
    }
  }
}

/// The part of a damaged activation's message that lists the identifiers of the sequence and of the picture parameter
/// sets read.
pub(crate) fn sets_read((sequences, pictures): (&Identifiers, &Identifiers)) -> String {
  format!(
    "{SEQUENCE_SETS_READ}: {}; {PICTURE_SETS_READ}: {}",
    sequences.names(),
    pictures.names()
  )
}

/// The message of an activation whose `link` names `identifier`, which no set has, beside the sets `read`.
pub(crate) fn unanswered(link: &str, identifier: u32, read: (&Identifiers, &Identifiers)) -> String {
  format!("{link} {identifier}, {ACTIVATION_UNANSWERED}; {}", sets_read(read))
}
