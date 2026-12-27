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
//! `Natural`, a natural number of any width, which an exact value's parts can need (`json-output.md` section 8), and
//! the sources of its limbs. A part of a computed rational can exceed every machine integer, as the review of plan
//! Phase 3, task 10, found of a sampling frequency of 2^-128, so its numbers are lists of 64-bit limbs, and every list
//! comes from a `LimbSource`: the probe's budget, which charges each to the working memory before it is reserved
//! (plan section 7.5), as the maintainer chose at that review, or the allocator alone where no probe runs, as when the
//! strict reader checks that an exact value read back is reduced.

use std::cmp::Ordering;
#[cfg(any(feature = "serde", test))]
use std::convert::Infallible;

#[cfg(any(fuzzing, cc_media_probe_repository, test))]
use super::constants::LIMBS_OF_U128;

/// Where the limbs of a number come from, and go back to.
pub(crate) trait LimbSource {
  /// What a request that the source refuses gives.
  type Refusal;

  /// An empty list with room for at least `capacity` limbs.
  fn take(&mut self, capacity: usize) -> Result<Vec<u64>, Self::Refusal>;

  /// Gives back `limbs`, which `take` gave.
  fn give_back(&mut self, limbs: Vec<u64>);
}

/// Limbs from the allocator alone, for numbers that no probe's limits bound, such as those of an exact value read
/// back, whose parts the reader holds to at most `MAXIMUM_EXACT_DIGITS` digits first.
#[cfg(any(feature = "serde", test))]
#[derive(Debug)]
pub(crate) struct Uncounted;

#[cfg(any(feature = "serde", test))]
impl LimbSource for Uncounted {
  type Refusal = Infallible;

  fn take(&mut self, capacity: usize) -> Result<Vec<u64>, Infallible> {
    Ok(Vec::with_capacity(capacity))
  }

  fn give_back(&mut self, limbs: Vec<u64>) {
    drop(limbs);
  }
}

/// A natural number: its limbs of 64 bits, the least significant first, with no zero limb at the top, so that 0 has
/// no limb. An operation that makes a number takes its limbs from a source, with room for every limb that it can
/// write, so a list never grows past what its source gave.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Natural {
  /// The limbs, the least significant first.
  pub(super) limbs: Vec<u64>,
}

/// The low and the high limb of a 128-bit value.
pub(super) fn split(value: u128) -> (u64, u64) {
  let low = u64::try_from(value & u128::from(u64::MAX)).unwrap_or(0);
  let high = u64::try_from(value.wrapping_shr(u64::BITS)).unwrap_or(0);
  (low, high)
}

impl Natural {
  /// The number of `limbs`, with the zero limbs at the top removed.
  pub(super) fn trimmed(limbs: Vec<u64>) -> Natural {
    let mut number = Natural { limbs };
    number.trim();
    number
  }

  /// Removes the zero limbs at the top.
  pub(super) fn trim(&mut self) {
    while self.limbs.last() == Some(&0) {
      self.limbs.pop();
    }
  }

  /// `value`, its limbs from `source`.
  #[cfg(any(fuzzing, cc_media_probe_repository, test))]
  pub(crate) fn of_u128<Source: LimbSource>(value: u128, source: &mut Source) -> Result<Natural, Source::Refusal> {
    let (low, high) = split(value);
    let mut limbs = source.take(LIMBS_OF_U128)?;
    limbs.extend([low, high]);
    Ok(Natural::trimmed(limbs))
  }

  /// A copy of the number, its limbs from `source`.
  pub(crate) fn copy<Source: LimbSource>(&self, source: &mut Source) -> Result<Natural, Source::Refusal> {
    let mut limbs = source.take(self.limbs.len())?;
    limbs.extend_from_slice(&self.limbs);
    Ok(Natural { limbs })
  }

  /// Gives the number's limbs back to `source`.
  pub(crate) fn release<Source: LimbSource>(self, source: &mut Source) {
    source.give_back(self.limbs);
  }

  /// Whether the number is 0.
  pub(crate) fn is_zero(&self) -> bool {
    self.limbs.is_empty()
  }

  /// Whether the number is 1.
  pub(crate) fn is_one(&self) -> bool {
    self.limbs == [1]
  }

  /// Whether the number is even; 0 is. The strict reader's check of the lowest terms reads it.
  #[cfg(feature = "serde")]
  pub(crate) fn is_even(&self) -> bool {
    self.limbs.first().is_none_or(|lowest| lowest & 1 == 0)
  }

  /// The number as a 128-bit integer, or `None` where it is wider.
  #[cfg(any(fuzzing, cc_media_probe_repository, test))]
  pub(crate) fn to_u128(&self) -> Option<u128> {
    match self.limbs.as_slice() {
      [] => Some(0),
      [low] => Some(u128::from(*low)),
      [low, high] => Some(u128::from(*high).wrapping_shl(u64::BITS) | u128::from(*low)),
      _ => None,
    }
  }
}

impl PartialOrd for Natural {
  fn partial_cmp(&self, other: &Natural) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for Natural {
  /// By the number of limbs, then limb by limb from the most significant.
  fn cmp(&self, other: &Natural) -> Ordering {
    self
      .limbs
      .len()
      .cmp(&other.limbs.len())
      .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
  }
}
