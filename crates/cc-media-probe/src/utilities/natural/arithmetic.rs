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
//! The sum, the difference and the product of two naturals, and the quotient of one by a divisor that divides it, each
//! with its limbs from a source, for the exact fractions of plan Phase 3, task 10. The exact quotient needs no trial
//! digits: Jebelean's exact division takes each limb of the quotient, from the lowest, as the lowest limb of what is
//! left times the inverse of the odd divisor modulo 2^64, and subtracts that multiple of the divisor, so what is left
//! ends at 0 where the divisor divides the number.

use super::constants::INVERSE_STEPS;
use super::number::{LimbSource, Natural, split};

/// The inverse of `odd` modulo 2^64, by Newton's iteration x ← x(2 − odd·x), which doubles the bits that are right
/// at each step from the three of `odd` itself, since an odd number's square is 1 modulo 8.
fn inverse(odd: u64) -> u64 {
  (0..INVERSE_STEPS).fold(odd, |inverse, _| {
    inverse.wrapping_add(inverse.wrapping_mul(1_u64.wrapping_sub(odd.wrapping_mul(inverse))))
  })
}

impl Natural {
  /// The sum of the number and `other`, its limbs from `source`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn sum<Source: LimbSource>(
    &self,
    other: &Natural,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    let (longer, shorter) = if self.limbs.len() >= other.limbs.len() {
      (self, other)
    } else {
      (other, self)
    };
    let mut limbs = source.take(longer.limbs.len().saturating_add(1))?;
    let mut carry = 0;
    for (position, limb) in longer.limbs.iter().enumerate() {
      let addend = shorter.limbs.get(position).copied().unwrap_or(0);
      let total = u128::from(*limb)
        .wrapping_add(u128::from(addend))
        .wrapping_add(u128::from(carry));
      let (low, high) = split(total);
      limbs.push(low);
      carry = high;
    }
    limbs.push(carry);
    Ok(Natural::trimmed(limbs))
  }

  /// The number less `smaller`, which is not greater, its limbs from `source`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn difference<Source: LimbSource>(
    &self,
    smaller: &Natural,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    let mut difference = self.copy(source)?;
    difference.subtract(smaller);
    Ok(difference)
  }

  /// The product of the number and `other`, its limbs from `source`, by long multiplication.
  pub(crate) fn product<Source: LimbSource>(
    &self,
    other: &Natural,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    let length = self.limbs.len().saturating_add(other.limbs.len());
    let mut limbs = source.take(length)?;
    limbs.resize(length, 0);
    for (position, factor) in self.limbs.iter().enumerate() {
      let mut cells = limbs.get_mut(position..).unwrap_or_default().iter_mut();
      let mut carry = 0;
      // The multiplicands go first, so that the cell after the last stays for the carry.
      for (multiplicand, cell) in other.limbs.iter().zip(cells.by_ref()) {
        // At most (2^64 - 1)^2 + 2 (2^64 - 1), which is 2^128 - 1.
        let total = u128::from(*factor)
          .wrapping_mul(u128::from(*multiplicand))
          .wrapping_add(u128::from(*cell))
          .wrapping_add(u128::from(carry));
        (*cell, carry) = split(total);
      }
      if let Some(cell) = cells.next() {
        *cell = carry;
      }
    }
    Ok(Natural::trimmed(limbs))
  }

  /// The number divided by `divisor`, which is not 0 and divides it, its limbs and those of its working copies from
  /// `source`.
  pub(crate) fn exact_quotient<Source: LimbSource>(
    &self,
    divisor: &Natural,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    let twos = divisor.trailing_zeros();
    let mut rest = self.copy(source)?;
    rest.shift_right(twos);
    let mut odd = match divisor.copy(source) {
      Ok(odd) => odd,
      Err(refusal) => {
        rest.release(source);
        return Err(refusal);
      }
    };
    odd.shift_right(twos);
    let length = rest.limbs.len().saturating_add(1).saturating_sub(odd.limbs.len());
    let taken = source.take(length);
    let mut quotient = match taken {
      Ok(quotient) => quotient,
      Err(refusal) => {
        rest.release(source);
        odd.release(source);
        return Err(refusal);
      }
    };
    let odd_inverse = odd.limbs.first().copied().map_or(0, inverse);
    for position in 0..length {
      let digit = rest.limbs.get(position).copied().unwrap_or(0).wrapping_mul(odd_inverse);
      rest.subtract_multiple(position, digit, &odd);
      quotient.push(digit);
    }
    rest.release(source);
    odd.release(source);
    Ok(Natural::trimmed(quotient))
  }

  /// Subtracts `digit` times `divisor` times 2^(64 `offset`), which is not greater than the number, in place.
  fn subtract_multiple(&mut self, offset: usize, digit: u64, divisor: &Natural) {
    let cells = self.limbs.get_mut(offset..).unwrap_or_default();
    let (mut carry, mut borrow) = (0, false);
    for (index, cell) in cells.iter_mut().enumerate() {
      let multiplicand = divisor.limbs.get(index);
      if multiplicand.is_none() && carry == 0 && !borrow {
        break;
      }
      let product = u128::from(digit)
        .wrapping_mul(u128::from(multiplicand.copied().unwrap_or(0)))
        .wrapping_add(u128::from(carry));
      let (low, high) = split(product);
      let (difference, first_borrow) = cell.overflowing_sub(low);
      let (difference, second_borrow) = difference.overflowing_sub(u64::from(borrow));
      (*cell, carry, borrow) = (difference, high, first_borrow || second_borrow);
    }
  }

  /// Divides the number by `divisor`, which is not 0, in place, and gives the remainder.
  pub(super) fn divide_by_limb(&mut self, divisor: u64) -> u64 {
    let divisor = u128::from(divisor);
    let mut remainder = 0;
    for limb in self.limbs.iter_mut().rev() {
      let value = u128::from(remainder).wrapping_shl(u64::BITS) | u128::from(*limb);
      *limb = u64::try_from(value.checked_div(divisor).unwrap_or(0)).unwrap_or(0);
      remainder = u64::try_from(value.checked_rem(divisor).unwrap_or(0)).unwrap_or(0);
    }
    self.trim();
    remainder
  }
}
