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

//! `FixedPoint`, a fixed-point number as the byte reader reads it. "Fixed-point numbers are signed or unsigned values
//! resulting from dividing an integer by an appropriate power of 2" (ISO/IEC 14496-12:2015, clause 6.2.2), such as
//! the 16.16 rate and the 8.8 volume of a movie header, or the 2.30 entries of a matrix. The number stays exact, as its
//! integer and its power of 2, and gives its rational, or its exact fraction where the details keep it, as the review
//! of plan Phase 3, task 10, asked, which found no conversion reading it.

use crate::Rational;

/// A fixed-point number: its integer divided by 2 to the power of its fraction bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FixedPoint {
  /// The integer as stored.
  integer: i64,
  /// The bits of the integer below the binary point: 16 for a 16.16 number.
  fraction_bits: u32,
}

impl FixedPoint {
  /// The number `integer` ÷ 2^`fraction_bits`.
  pub(crate) fn new(integer: i64, fraction_bits: u32) -> FixedPoint {
    FixedPoint { integer, fraction_bits }
  }

  /// The number in lowest terms, as its numerator and the power of 2 of its denominator: the integer and the fraction
  /// bits, each less the factors of 2 that they share, so that the numerator is odd or the power is 0. Zero is 0 over
  /// 2^0 at every width, as the second review of plan Phase 3, task 10, asked, which found 0 with 128 fraction bits
  /// given no rational.
  pub(crate) fn lowest_terms(self) -> (i64, u32) {
    if self.integer == 0 {
      return (0, 0);
    }
    let twos = self.integer.trailing_zeros().min(self.fraction_bits);
    let numerator = self.integer.checked_shr(twos).unwrap_or(self.integer);
    (numerator, self.fraction_bits.saturating_sub(twos))
  }

  /// The number as a reduced `Rational`, or `None` where a part of it lies beyond 2^53 - 1, so that
  /// `ExactFraction::of_fixed_point` gives the exact value that the details keep instead (R24).
  pub(crate) fn rational(self) -> Option<Rational> {
    let (numerator, power) = self.lowest_terms();
    Rational::new(numerator, 1_u64.checked_shl(power)?)
  }
}
