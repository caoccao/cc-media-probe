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
//! The constants of the naturals.

/// The radix of a decimal digit.
pub const DECIMAL_RADIX: u32 = 10;

/// The decimal digits that one step of reading or writing a natural takes, so that each step's value fits 64 bits:
/// 10^19 is below 2^64.
pub const DIGITS_PER_STEP: usize = 19;

/// The limbs of a 128-bit value.
#[cfg(any(fuzzing, cc_media_probe_repository, test))]
pub const LIMBS_OF_U128: usize = 2;

/// 10^`DIGITS_PER_STEP`, the value of one step of decimal digits.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const STEP_SCALE: u64 = 10_000_000_000_000_000_000;

/// The limbs for which writing a natural in decimal needs a step more than one a limb: a step holds 63.1 bits, so 64
/// limbs need at most 65 steps.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const LIMBS_PER_EXTRA_STEP: usize = 64;

/// The steps of Newton's iteration that give the inverse of an odd limb modulo 2^64: the bits that are right double
/// at each step, from 3 to 96.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const INVERSE_STEPS: usize = 5;

/// The digit that pads a step of decimal digits.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const ZERO_DIGIT: char = '0';

/// The bits of 10^`MAXIMUM_EXACT_DIGITS`, the least number with more digits than a part of an exact value may have
/// (`json-output.md` section 8): ⌊10,000 × log₂ 10⌋ + 1, since 2^33,219 < 10^10,000 < 2^33,220, as a test checks.
/// A number of fewer bits has fewer digits, and one of more bits has more.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const EXACT_DIGITS_BOUND_BITS: u64 = 33_220;
