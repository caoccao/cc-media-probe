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
//! The greatest common divisor of two naturals, by the binary GCD algorithm: Stein's algorithm, which needs only
//! shifts, comparisons and subtractions, and takes a number of steps linear in the bits and a time quadratic in them,
//! which the bound on an exact value's digits bounds (`json-output.md` section 8). The strict reader checks with it
//! that an exact value read back is reduced, and the exact fractions reduce with it.

use super::number::{LimbSource, Natural};

/// The limb and the bit within it of a shift by `bits`.
fn limb_and_bit(bits: u64) -> (usize, u32) {
  let limb_bits = u64::from(u64::BITS);
  let whole = usize::try_from(bits.checked_div(limb_bits).unwrap_or(0)).unwrap_or(usize::MAX);
  let shift = u32::try_from(bits.checked_rem(limb_bits).unwrap_or(0)).unwrap_or(0);
  (whole, shift)
}

impl Natural {
  /// The zero bits below the lowest one bit; 0 for 0.
  pub(super) fn trailing_zeros(&self) -> u64 {
    let zero_limbs = self.limbs.iter().take_while(|limb| **limb == 0).count();
    self.limbs.get(zero_limbs).map_or(0, |lowest| {
      u64::try_from(zero_limbs)
        .unwrap_or(u64::MAX)
        .saturating_mul(u64::from(u64::BITS))
        .saturating_add(u64::from(lowest.trailing_zeros()))
    })
  }

  /// Divides the number by 2^`bits` in place, rounding down.
  pub(super) fn shift_right(&mut self, bits: u64) {
    let (whole, shift) = limb_and_bit(bits);
    self.limbs.drain(..whole.min(self.limbs.len()));
    if shift != 0 {
      let mut higher = 0;
      for limb in self.limbs.iter_mut().rev() {
        let shifted = limb.wrapping_shr(shift) | higher;
        higher = limb.wrapping_shl(u64::BITS.wrapping_sub(shift));
        *limb = shifted;
      }
    }
    self.trim();
  }

  /// 2^`exponent`, its limbs from `source`: no limb but the highest is set, so nothing is shifted.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn power_of_two<Source: LimbSource>(
    exponent: u64,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    let (whole, shift) = limb_and_bit(exponent);
    let mut limbs = source.take(whole.saturating_add(1))?;
    limbs.resize(whole, 0);
    limbs.push(1_u64.wrapping_shl(shift));
    Ok(Natural { limbs })
  }

  /// The number times 2^`bits`, its limbs from `source`.
  pub(crate) fn shifted_left<Source: LimbSource>(
    &self,
    bits: u64,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    let (whole, shift) = limb_and_bit(bits);
    if self.is_zero() {
      return self.copy(source);
    }
    let mut limbs = source.take(self.limbs.len().saturating_add(whole).saturating_add(1))?;
    limbs.resize(whole, 0);
    let mut lower = 0;
    for limb in &self.limbs {
      limbs.push(limb.wrapping_shl(shift) | lower);
      lower = if shift == 0 {
        0
      } else {
        limb.wrapping_shr(u64::BITS.wrapping_sub(shift))
      };
    }
    limbs.push(lower);
    Ok(Natural::trimmed(limbs))
  }

  /// Subtracts `smaller`, which is not greater than the number, in place.
  pub(crate) fn subtract(&mut self, smaller: &Natural) {
    let mut borrow = false;
    for (position, limb) in self.limbs.iter_mut().enumerate() {
      let other = smaller.limbs.get(position).copied().unwrap_or(0);
      let (difference, first_borrow) = limb.overflowing_sub(other);
      let (difference, second_borrow) = difference.overflowing_sub(u64::from(borrow));
      *limb = difference;
      borrow = first_borrow || second_borrow;
    }
    self.trim();
  }

  /// The greatest common divisor of the number and `other`, its limbs and those of its working copies from `source`;
  /// 0 only where both are 0. Where either is 0 or 1, the divisor is known without a step, so a whole number of any
  /// width over 1 costs no more than its copy, as the second review of plan Phase 3, task 10, asked, which found every
  /// such number reduced step by step.
  pub(crate) fn greatest_common_divisor<Source: LimbSource>(
    &self,
    other: &Natural,
    source: &mut Source,
  ) -> Result<Natural, Source::Refusal> {
    if self.is_zero() || other.is_one() {
      return other.copy(source);
    }
    if other.is_zero() || self.is_one() {
      return self.copy(source);
    }
    let mut first = self.copy(source)?;
    let mut second = match other.copy(source) {
      Ok(second) => second,
      Err(refusal) => {
        first.release(source);
        return Err(refusal);
      }
    };
    let common = first.trailing_zeros().min(second.trailing_zeros());
    first.shift_right(first.trailing_zeros());
    loop {
      second.shift_right(second.trailing_zeros());
      if first > second {
        std::mem::swap(&mut first, &mut second);
      }
      second.subtract(&first);
      if second.is_zero() {
        break;
      }
    }
    second.release(source);
    if common == 0 {
      return Ok(first);
    }
    let divisor = first.shifted_left(common, source);
    first.release(source);
    divisor
  }
}
