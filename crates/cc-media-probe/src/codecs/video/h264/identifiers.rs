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

//! ITU-T H.264, sections 7.4.2.1.1 and 7.4.2.2: a set of parameter set identifiers in storage of a fixed size, one bit
//! for each of the 256 that a picture parameter set can have, the 32 of a sequence parameter set among them, which the
//! walk of a stream's own data keeps of the sets that it counts without keeping them, and the findings of a damaged
//! activation name (`api.md` section 11.5).

use super::constants::{IDENTIFIER_WORDS, PICTURE_IDENTIFIERS};

/// The bits of each word of the set.
const WORD_BITS: u32 = u64::BITS;

/// A set of parameter set identifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Identifiers {
  /// One bit for each identifier from 0 to 255, bit `i % 64` of word `i / 64` for identifier `i`.
  words: [u64; IDENTIFIER_WORDS],
  /// Whether the set holds an identifier beyond 255, or a set whose identifier is not known, which every identifier
  /// beyond the words may then be.
  beyond: bool,
}

impl Identifiers {
  /// The word and the bit of `identifier`, none beyond 255.
  fn place(identifier: u32) -> Option<(usize, u64)> {
    let word = usize::try_from(identifier.checked_div(WORD_BITS)?).ok()?;
    let bit = 1_u64.wrapping_shl(identifier.checked_rem(WORD_BITS)?);
    (identifier < PICTURE_IDENTIFIERS).then_some((word, bit))
  }

  /// Adds `identifier`, or, where it is not known, marks the set as holding any identifier beyond the words.
  pub(crate) fn insert(&mut self, identifier: Option<u32>) {
    match identifier.and_then(Self::place) {
      Some((word, bit)) => {
        if let Some(slot) = self.words.get_mut(word) {
          *slot |= bit;
        }
      }
      None => self.beyond = true,
    }
  }

  /// Whether the set may hold `identifier`.
  pub(crate) fn contains(&self, identifier: u32) -> bool {
    match Self::place(identifier) {
      Some((word, bit)) => self.words.get(word).is_some_and(|slot| slot & bit != 0),
      None => self.beyond,
    }
  }

  /// The identifiers from 0 to 255 of the set, in ascending order.
  pub(crate) fn iter(&self) -> impl Iterator<Item = u32> + '_ {
    (0..PICTURE_IDENTIFIERS).filter(|&identifier| self.contains(identifier))
  }

  /// Whether the set holds an identifier beyond 255, or one not known.
  pub(crate) fn has_beyond(&self) -> bool {
    self.beyond
  }
}
