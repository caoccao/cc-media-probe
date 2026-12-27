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
//! Whether an exact rational is reduced (`json-output.md` section 8; plan section 8.8, R24): its numerator and its
//! denominator have no common factor but 1, so a whole number has the denominator 1 and every exact value has one
//! form, as the second review of the third slice's first part asked, which read 18014398509481986/2 for
//! 9007199254740993 seconds. The parts are canonical decimal strings of at most `MAXIMUM_EXACT_DIGITS` digits, which
//! the caller checks, so each is read into a natural of the utilities, whose greatest common divisor, by the binary GCD
//! algorithm, takes a time quadratic in the bits, which the bound on the digits bounds. No probe runs, so the naturals
//! take their limbs from the allocator alone.

use crate::utilities::{Natural, Uncounted};

/// Whether the two canonical decimal numbers, without a sign, have no common factor but 1: whether a rational of
/// these parts is reduced. A part of 0 is reduced only over 1. Two even parts share 2, so they are told without the
/// algorithm, as a part of 1 is, as the second review of plan Phase 3, task 10, asked, which found a valid numerator
/// of 10,000 digits over 1 checked step by step.
pub(super) fn is_reduced(numerator: &str, denominator: &str) -> bool {
  let source = &mut Uncounted;
  let Ok(numerator) = Natural::from_digits(numerator, source);
  let Ok(denominator) = Natural::from_digits(denominator, source);
  if numerator.is_even() && denominator.is_even() {
    return false;
  }
  let Ok(divisor) = numerator.greatest_common_divisor(&denominator, source);
  divisor.is_one()
}

#[cfg(test)]
mod tests {
  use super::is_reduced;

  #[test]
  fn takes_a_rational_without_a_common_factor_as_reduced() {
    assert!(is_reduced("3689348814741910323", "200000000"));
    assert!(is_reduced("9007199254740993", "1"));
    assert!(is_reduced("0", "1"));
    assert!(is_reduced("1", "18446744073709551616"));
    assert!(is_reduced(
      "170141183460469231731687303715884105727",
      "170141183460469231731687303715884105728"
    ));
    assert!(is_reduced("340282366920938463463374607431768211457", "3"));
  }

  #[test]
  fn refuses_a_rational_with_a_common_factor() {
    assert!(!is_reduced("18014398509481986", "2"));
    assert!(!is_reduced("6", "4"));
    assert!(!is_reduced("0", "5"));
    assert!(!is_reduced("9", "3"));
    assert!(!is_reduced(
      "340282366920938463463374607431768211456",
      "18446744073709551616"
    ));
    assert!(!is_reduced("340282366920938463463374607431768211455", "3"));
  }
}
