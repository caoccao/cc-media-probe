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

//! The exact sum, difference, product and quotient of two fractions, each reduced only once it is whole: the review of
//! plan Phase 3, task 10, found (2^127 + 1)/2^127 + (2^127 - 1)/2^127 refused, since the sum of the numerators passed
//! 128 bits before the common denominator cancelled, so a result is none only where a part of its reduced form has
//! more digits than an exact value's part may have. a/b ± c/d is (ad ± cb)/bd, a/b × c/d is ac/bd, and a/b ÷ c/d is
//! ad/bc.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::fraction::give_back;
use super::fraction::{ExactFraction, both};
use crate::Limit;
use crate::input::Workspace;
use crate::utilities::Natural;

impl ExactFraction {
  /// The fraction with the other sign.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn negation(self) -> ExactFraction {
    let negative = !self.negative && !self.numerator.is_zero();
    ExactFraction { negative, ..self }
  }

  /// The sum, or `None` where a part of it has more than `MAXIMUM_EXACT_DIGITS` digits.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn sum(
    &self,
    other: &ExactFraction,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    self.added(other, other.negative, workspace)
  }

  /// The difference, or `None` where a part of it has more than `MAXIMUM_EXACT_DIGITS` digits.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn difference(
    &self,
    other: &ExactFraction,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    self.added(other, !other.negative, workspace)
  }

  /// The product, or `None` where a part of it has more than `MAXIMUM_EXACT_DIGITS` digits.
  pub(crate) fn product(
    &self,
    other: &ExactFraction,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    let negative = self.negative != other.negative;
    self.scaled(&other.numerator, &other.denominator, negative, workspace)
  }

  /// The quotient, or `None` for a zero divisor, before any limb, as the second review of plan Phase 3, task 10,
  /// asked, which found a division by 0 refused by the working memory, or where a part of it has more than
  /// `MAXIMUM_EXACT_DIGITS` digits.
  pub(crate) fn quotient(
    &self,
    other: &ExactFraction,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    if other.numerator.is_zero() {
      return Ok(None);
    }
    let negative = self.negative != other.negative;
    self.scaled(&other.denominator, &other.numerator, negative, workspace)
  }

  /// The fraction's numerator times `numerator_factor` over its denominator times `denominator_factor`, below zero
  /// where `negative`, reduced.
  fn scaled(
    &self,
    numerator_factor: &Natural,
    denominator_factor: &Natural,
    negative: bool,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    let (numerator, denominator) = both(
      workspace,
      |workspace| self.numerator.product(numerator_factor, workspace),
      |workspace| self.denominator.product(denominator_factor, workspace),
    )?;
    ExactFraction::reduced(negative, numerator, denominator, workspace)
  }

  /// The fraction plus the magnitude of `other`, taken below zero where `other_negative`, reduced.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn added(
    &self,
    other: &ExactFraction,
    other_negative: bool,
    workspace: &mut Workspace<'_>,
  ) -> Result<Option<ExactFraction>, Limit> {
    let (own, others) = both(
      workspace,
      |workspace| self.numerator.product(&other.denominator, workspace),
      |workspace| other.numerator.product(&self.denominator, workspace),
    )?;
    let (negative, numerator) = if self.negative == other_negative {
      (self.negative, own.sum(&others, workspace))
    } else if own >= others {
      (self.negative, own.difference(&others, workspace))
    } else {
      (other_negative, others.difference(&own, workspace))
    };
    give_back(workspace, [own, others]);
    let numerator = numerator?;
    let denominator = match self.denominator.product(&other.denominator, workspace) {
      Ok(denominator) => denominator,
      Err(limit) => {
        numerator.release(workspace);
        return Err(limit);
      }
    };
    ExactFraction::reduced(negative, numerator, denominator, workspace)
  }
}
