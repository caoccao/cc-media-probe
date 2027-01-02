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
//! A natural read from canonical decimal digits, as an exact value's parts are written (`json-output.md` section 8),
//! `DIGITS_PER_STEP` digits a step, so that each step's value fits 64 bits: 10^19 is below 2^64, so a number of n steps
//! has at most n limbs.

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository, test))]
use super::constants::{DECIMAL_RADIX, DIGITS_PER_STEP};
use super::number::{Natural, split};

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository, test))]
use super::number::LimbSource;

impl Natural {
  /// The number that the canonical decimal digits `digits` spell, its limbs from `source`.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository, test))]
  pub(crate) fn from_digits<Source: LimbSource>(digits: &str, source: &mut Source) -> Result<Natural, Source::Refusal> {
    let radix = u64::from(DECIMAL_RADIX);
    let mut number = Natural {
      limbs: source.take(digits.len().div_ceil(DIGITS_PER_STEP))?,
    };
    for step in digits.as_bytes().chunks(DIGITS_PER_STEP) {
      let (scale, value) = step.iter().fold((1, 0), |(scale, value): (u64, u64), digit| {
        let digit = char::from(*digit).to_digit(DECIMAL_RADIX).map_or(0, u64::from);
        (scale.wrapping_mul(radix), value.wrapping_mul(radix).wrapping_add(digit))
      });
      number.multiply_add(scale, value);
    }
    Ok(number)
  }

  /// Whether canonical digits give exactly a positive significand times a power of two.
  /// Compare before narrowing so no low bits can disappear in a rounded or truncated value.
  #[cfg(feature = "serde")]
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn matches_shifted(digits: &str, significand: u64, shift: u64) -> bool {
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
      return false;
    }
    let Ok(mut actual) = Self::from_digits(digits, &mut super::Uncounted);
    if actual.trailing_zeros() < shift {
      return false;
    }
    actual.shift_right(shift);
    actual.limbs.as_slice() == [significand]
  }

  /// Multiplies the number by `factor` and adds `addend`, in place; the limb that a carry adds fits the room that the
  /// number was given.
  pub(super) fn multiply_add(&mut self, factor: u64, addend: u64) {
    let mut carry = addend;
    for limb in &mut self.limbs {
      let product = u128::from(*limb)
        .wrapping_mul(u128::from(factor))
        .wrapping_add(u128::from(carry));
      (*limb, carry) = split(product);
    }
    if carry != 0 {
      self.limbs.push(carry);
    }
  }
}
