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

//! The greatest common divisor of two unsigned integers, by Euclid's algorithm, without any operation that can panic,
//! at the width of its arguments: `Rational::new` reduces 64-bit parts at 64 bits, and only what needs 128 bits reduces
//! at 128, the products of the values' fuzzing entry point and the bit rates that reading a report tries, as the second
//! review of plan Phase 3, task 10, asked, which found the published constructor slowed by remainders of 128 bits.

/// An unsigned integer of which Euclid's algorithm takes remainders.
pub(crate) trait Remainder: Copy {
  /// The remainder of the division by `divisor`, or `None` for a divisor of 0.
  fn remainder(self, divisor: Self) -> Option<Self>;
}

impl Remainder for u64 {
  fn remainder(self, divisor: u64) -> Option<u64> {
    self.checked_rem(divisor)
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository, test))]
impl Remainder for u128 {
  fn remainder(self, divisor: u128) -> Option<u128> {
    self.checked_rem(divisor)
  }
}

/// The greatest common divisor of `first` and `second`; 0 only when both are 0, and `first` when `second` is 0.
pub(crate) fn greatest_common_divisor<Integer: Remainder>(mut first: Integer, mut second: Integer) -> Integer {
  while let Some(remainder) = first.remainder(second) {
    first = second;
    second = remainder;
  }
  first
}

#[cfg(test)]
mod tests {
  use super::greatest_common_divisor;

  #[test]
  fn finds_the_greatest_common_divisor_at_64_bits() {
    assert_eq!(greatest_common_divisor(48_000_u64, 2_002), 2);
    assert_eq!(greatest_common_divisor(2_002_u64, 48_000), 2);
    assert_eq!(greatest_common_divisor(7_u64, 13), 1);
    assert_eq!(greatest_common_divisor(0_u64, 5), 5);
    assert_eq!(greatest_common_divisor(5_u64, 0), 5);
    assert_eq!(greatest_common_divisor(0_u64, 0), 0);
    assert_eq!(greatest_common_divisor(1_u64 << 63, 1 << 62), 1 << 62);
    assert_eq!(greatest_common_divisor(u64::MAX, 1 << 63), 1);
  }

  #[test]
  fn finds_the_greatest_common_divisor_at_128_bits() {
    assert_eq!(greatest_common_divisor(u128::MAX, 1 << 127), 1);
    assert_eq!(greatest_common_divisor(1_u128 << 120, 3 << 100), 1 << 100);
    assert_eq!(greatest_common_divisor(0_u128, 7), 7);
  }
}
