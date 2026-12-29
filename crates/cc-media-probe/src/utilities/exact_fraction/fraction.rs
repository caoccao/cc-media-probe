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
//! `ExactFraction`, a fraction kept exact and reduced, on the way from what a file stores to a `Rational` or to the
//! exact value that the details keep beyond the exact range (R24; plan section 8.4; field guide section 2). Its parts
//! are naturals of any width, as the maintainer chose at the review of plan Phase 3, task 10, which found a sampling
//! frequency of 2^-128 whose exact value 128-bit parts could not hold: a fraction exists wherever each part of its
//! reduced form has at most the `MAXIMUM_EXACT_DIGITS` digits that an exact value's part may have
//! (`json-output.md` section 8), and none beyond, so that the field it would fill is absent with a diagnostic and the
//! details keep the stored inputs. Every limb is charged to the probe's working memory before it is reserved and
//! returned when the fraction is released (plan section 7.5), with the source's optional memory given back first
//! where the limit refuses one, as the second review of that task asked; a limit that still refuses one gives the
//! limit, and what the arguments alone decide, such as a zero denominator, is decided before any limb. The fractions
//! are compiled in repository builds and fuzzing, whose callers are the values' fuzzing entry point until a format of
//! the published build reads with them.

use crate::Limit;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::Rational;
use crate::input::Workspace;
use crate::utilities::Natural;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::utilities::{EXACT_DIGITS_BOUND_BITS, FixedPoint};

/// A fraction: a sign, and a numerator and a denominator of any width, reduced, with a denominator of at least 1, each
/// part of at most `MAXIMUM_EXACT_DIGITS` digits, and zero never below zero.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ExactFraction {
  /// Whether the fraction is below zero.
  pub(super) negative: bool,
  /// The magnitude of the numerator.
  pub(super) numerator: Natural,
  /// The denominator, at least 1.
  pub(super) denominator: Natural,
}

/// Gives the limbs of each of `numbers` back to `workspace`.
pub(super) fn give_back<const COUNT: usize>(workspace: &mut Workspace<'_>, numbers: [Natural; COUNT]) {
  for number in numbers {
    number.release(workspace);
  }
}

/// The numbers that `first` and `second` make, or the limit of either, the first number given back where the second
/// gives a limit.
pub(super) fn both(
  workspace: &mut Workspace<'_>,
  first: impl FnOnce(&mut Workspace<'_>) -> Result<Natural, Limit>,
  second: impl FnOnce(&mut Workspace<'_>) -> Result<Natural, Limit>,
) -> Result<(Natural, Natural), Limit> {
  let first = first(workspace)?;
  match second(workspace) {
    Ok(second) => Ok((first, second)),
    Err(limit) => {
      first.release(workspace);
      Err(limit)
    }
  }
}

impl ExactFraction {
  /// The reduced parts of a finite binary64 value, also when the denominator needs 1075 bits.
  pub(crate) fn of_binary(parts: (i64, i64), workspace: &mut Workspace<'_>) -> Result<Self, Limit> {
    let (significand, exponent) = parts;
    let (numerator, denominator) = both(
      workspace,
      |workspace| {
        let magnitude = Natural::of_u128(u128::from(significand.unsigned_abs()), workspace)?;
        if exponent <= 0 {
          return Ok(magnitude);
        }
        let shifted = magnitude.shifted_left(exponent.unsigned_abs(), workspace);
        magnitude.release(workspace);
        shifted
      },
      |workspace| Natural::power_of_two(exponent.min(0).unsigned_abs(), workspace),
    )?;
    Ok(Self::kept(significand < 0, numerator, denominator))
  }

  /// `numerator` over `denominator`, below zero where `negative` and the numerator is not 0, reduced; `None` for a
  /// zero denominator or a reduced part of more than `MAXIMUM_EXACT_DIGITS` digits. The parts are given back where
  /// no fraction keeps them.
  pub(super) fn reduced(
    negative: bool,
    numerator: Natural,
    denominator: Natural,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    if denominator.is_zero() {
      give_back(workspace, [numerator, denominator]);
      return Ok(None);
    }
    let divisor = match numerator.greatest_common_divisor(&denominator, workspace) {
      Ok(divisor) => divisor,
      Err(limit) => {
        give_back(workspace, [numerator, denominator]);
        return Err(limit);
      }
    };
    if divisor.is_one() {
      divisor.release(workspace);
      return ExactFraction::bounded(negative, numerator, denominator, workspace);
    }
    let parts = both(
      workspace,
      |workspace| numerator.exact_quotient(&divisor, workspace),
      |workspace| denominator.exact_quotient(&divisor, workspace),
    );
    give_back(workspace, [numerator, denominator, divisor]);
    let (numerator, denominator) = parts?;
    ExactFraction::bounded(negative, numerator, denominator, workspace)
  }

  /// The fraction of the reduced parts, or `None`, with the parts given back, where either has more than
  /// `MAXIMUM_EXACT_DIGITS` digits.
  fn bounded(
    negative: bool,
    numerator: Natural,
    denominator: Natural,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    let within = numerator
      .has_exact_digits(workspace)
      .and_then(|within| Ok(within && denominator.has_exact_digits(workspace)?));
    if within != Ok(true) {
      give_back(workspace, [numerator, denominator]);
      return within.map(|_| None);
    }
    Ok(Some(ExactFraction::kept(negative, numerator, denominator)))
  }

  /// The fraction of reduced parts that each have at most `MAXIMUM_EXACT_DIGITS` digits, below zero where `negative`
  /// and the numerator is not 0.
  fn kept(negative: bool, numerator: Natural, denominator: Natural) -> ExactFraction {
    let negative = negative && !numerator.is_zero();
    ExactFraction {
      negative,
      numerator,
      denominator,
    }
  }

  /// The magnitude `numerator` over `denominator`, below zero where `negative`, reduced; `None` for a zero
  /// denominator, before any limb, as the second review of plan Phase 3, task 10, asked, which found 1/0 refused by
  /// a working memory of 0 bytes.
  pub(crate) fn of_parts(
    negative: bool,
    numerator: u128,
    denominator: u128,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    if denominator == 0 {
      return Ok(None);
    }
    let (numerator, denominator) = both(
      workspace,
      |workspace| Natural::of_u128(numerator, workspace),
      |workspace| Natural::of_u128(denominator, workspace),
    )?;
    ExactFraction::reduced(negative, numerator, denominator, workspace)
  }

  /// The fraction of `rational`, which is reduced already.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn of_rational(rational: Rational, workspace: &mut Workspace<'_>) -> Result<ExactFraction, Limit> {
    let numerator = u128::from(rational.numerator().unsigned_abs());
    let (numerator, denominator) = both(
      workspace,
      |workspace| Natural::of_u128(numerator, workspace),
      |workspace| Natural::of_u128(u128::from(rational.denominator()), workspace),
    )?;
    Ok(ExactFraction::kept(rational.numerator() < 0, numerator, denominator))
  }

  /// The fixed-point number `fixed`, its integer over 2 to the power of its fraction bits, reduced: the number that
  /// "dividing an integer by an appropriate power of 2" gives (ISO/IEC 14496-12:2015, clause 6.2.2). It is reduced
  /// before any limb, so that 0 is 0/1 at every width and a denominator of more digits than an exact value's part
  /// may have gives none without being built, as the second review of plan Phase 3, task 10, asked, which found 0
  /// with 2^32 - 1 fraction bits refused by the working memory. A power of 2 below that check's bound is below
  /// 10^`MAXIMUM_EXACT_DIGITS`, since no power of 10 above 1 is a power of 2, so the fraction is kept without the
  /// bound being built again, as the third review asked, which found 1/2^33,219 refused where 1/2^33,218 fit.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn of_fixed_point(
    fixed: FixedPoint,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    let (numerator, power) = fixed.lowest_terms();
    // 2^power has power + 1 bits, more than 10^MAXIMUM_EXACT_DIGITS has from a power of its bits on.
    if u64::from(power) >= EXACT_DIGITS_BOUND_BITS {
      return Ok(None);
    }
    let (magnitude, denominator) = both(
      workspace,
      |workspace| Natural::of_u128(u128::from(numerator.unsigned_abs()), workspace),
      |workspace| Natural::power_of_two(u64::from(power), workspace),
    )?;
    Ok(Some(ExactFraction::kept(numerator < 0, magnitude, denominator)))
  }

  /// `ticks` times a tick of `length`, as a time stored in ticks is converted (field guide section 2, "Time").
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn of_ticks(
    ticks: i128,
    length: &ExactFraction,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<Self>, Limit> {
    let Some(count) = ExactFraction::of_parts(ticks < 0, ticks.unsigned_abs(), 1, workspace)? else {
      return Ok(None);
    };
    let time = count.product(length, workspace);
    count.release(workspace);
    time
  }

  /// Gives the fraction's limbs back to `workspace`.
  pub(crate) fn release(self, workspace: &mut Workspace<'_>) {
    give_back(workspace, [self.numerator, self.denominator]);
  }

  /// Whether the fraction is below zero.
  pub(crate) fn is_negative(&self) -> bool {
    self.negative
  }

  /// The magnitude of the numerator.
  pub(crate) fn numerator(&self) -> &Natural {
    &self.numerator
  }

  /// The denominator, at least 1.
  pub(crate) fn denominator(&self) -> &Natural {
    &self.denominator
  }
}
