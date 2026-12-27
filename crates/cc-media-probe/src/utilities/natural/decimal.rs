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
//! A natural in decimal, as an exact value's part is written (`json-output.md` section 8), held at exactly its length
//! and charged to the retained data, and whether a natural has at most the `MAXIMUM_EXACT_DIGITS` digits that such a
//! part may have. The digits come `DIGITS_PER_STEP` at a time, as the remainders of dividing a working copy by 10^19,
//! each step but the first written with its leading zeros. The digits are told by the bits first: a number of fewer
//! bits than 10^`MAXIMUM_EXACT_DIGITS` is below it and one of more is above it, so only a number of exactly its bits
//! is compared with it, built from the number's source for the comparison and given back, as the second review of
//! plan Phase 3, task 10, asked, which found the bound held for the whole process in a list that the allocator alone
//! grew, beyond the budget.

use std::cmp::Ordering;
use std::fmt::Write;

use super::constants::{
  DECIMAL_RADIX, DIGITS_PER_STEP, EXACT_DIGITS_BOUND_BITS, LIMBS_PER_EXTRA_STEP, STEP_SCALE, ZERO_DIGIT,
};
use super::number::{LimbSource, Natural};
use crate::Limit;
use crate::constants::MAXIMUM_EXACT_DIGITS;
use crate::input::Workspace;
use crate::utilities::constants::MINUS_SIGN;
use crate::utilities::decimal_length;

impl Natural {
  /// 10^`MAXIMUM_EXACT_DIGITS`, the least number with more digits than an exact value's part may have, its limbs
  /// from `source`, with room for all of them first.
  pub(super) fn exact_digits_bound<Source: LimbSource>(source: &mut Source) -> Result<Natural, Source::Refusal> {
    let limbs = EXACT_DIGITS_BOUND_BITS.div_ceil(u64::from(u64::BITS));
    let mut bound = Natural {
      limbs: source.take(usize::try_from(limbs).unwrap_or(usize::MAX))?,
    };
    bound.limbs.push(1);
    for _ in 0..MAXIMUM_EXACT_DIGITS.checked_div(DIGITS_PER_STEP).unwrap_or(0) {
      bound.multiply_add(STEP_SCALE, 0);
    }
    let rest = MAXIMUM_EXACT_DIGITS.checked_rem(DIGITS_PER_STEP).unwrap_or(0);
    let ten = u64::from(DECIMAL_RADIX);
    bound.multiply_add(ten.checked_pow(u32::try_from(rest).unwrap_or(0)).unwrap_or(1), 0);
    Ok(bound)
  }

  /// The bits of the number, up to its highest one bit; 0 for 0.
  pub(super) fn bits(&self) -> u64 {
    self.limbs.last().map_or(0, |highest| {
      u64::try_from(self.limbs.len())
        .unwrap_or(u64::MAX)
        .saturating_mul(u64::from(u64::BITS))
        .saturating_sub(u64::from(highest.leading_zeros()))
    })
  }

  /// Whether the number has at most `MAXIMUM_EXACT_DIGITS` decimal digits. A number of exactly the bits of
  /// 10^`MAXIMUM_EXACT_DIGITS` is compared with it, whose limbs come from `source`, which can refuse them.
  pub(crate) fn has_exact_digits<Source: LimbSource>(&self, source: &mut Source) -> Result<bool, Source::Refusal> {
    match self.bits().cmp(&EXACT_DIGITS_BOUND_BITS) {
      Ordering::Less => Ok(true),
      Ordering::Greater => Ok(false),
      Ordering::Equal => {
        let bound = Natural::exact_digits_bound(source)?;
        let within = *self < bound;
        bound.release(source);
        Ok(within)
      }
    }
  }

  /// The number in decimal, after a minus sign where `negative`, held at exactly its length and charged to the
  /// retained data, its working copies charged to the working memory of `workspace`.
  pub(crate) fn decimal_text(&self, negative: bool, workspace: &mut Workspace<'_>) -> Result<String, Limit> {
    let mut rest = self.copy(workspace)?;
    // 10^19 is above 2^63, so n limbs give at most n + n / 64 + 1 steps.
    let length = rest.limbs.len();
    let capacity = length
      .saturating_add(length.div_ceil(LIMBS_PER_EXTRA_STEP))
      .saturating_add(1);
    let mut steps = match workspace.take(capacity) {
      Ok(steps) => steps,
      Err(limit) => {
        rest.release(workspace);
        return Err(limit);
      }
    };
    while !rest.is_zero() {
      steps.push(rest.divide_by_limb(STEP_SCALE));
    }
    rest.release(workspace);
    let first = steps.last().copied().unwrap_or(0);
    let digits = DIGITS_PER_STEP
      .saturating_mul(steps.len().saturating_sub(1))
      .saturating_add(decimal_length(first))
      .saturating_add(usize::from(negative));
    let text = workspace.budget().reserve_text(digits).map(|mut text| {
      if negative {
        text.push(MINUS_SIGN);
      }
      let _ = write!(text, "{first}");
      for step in steps.iter().rev().skip(1) {
        text.extend(std::iter::repeat_n(
          ZERO_DIGIT,
          DIGITS_PER_STEP.saturating_sub(decimal_length(*step)),
        ));
        let _ = write!(text, "{step}");
      }
      text
    });
    workspace.give_back(steps);
    text
  }
}
