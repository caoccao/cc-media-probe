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

#![cfg(any(fuzzing, cc_media_probe_repository))]

use super::ExactFraction;
use crate::constants::MAXIMUM_EXACT_DIGITS;
use crate::input::tests::OptionalBlocks;
use crate::input::{Budget, NoOptionalMemory, Workspace};
use crate::utilities::{EXACT_DIGITS_BOUND_BITS, FixedPoint, Natural};
use crate::{Limit, Limits, Rational};

fn budget() -> Budget {
  Budget::new(&Limits::new())
}

fn fraction(numerator: i128, denominator: u128, workspace: &mut Workspace<'_>) -> ExactFraction {
  ExactFraction::of_parts(numerator < 0, numerator.unsigned_abs(), denominator, workspace)
    .unwrap()
    .unwrap()
}

fn texts(fraction: &ExactFraction) -> (String, String) {
  fraction
    .texts(&mut Workspace::new(&mut budget(), &mut NoOptionalMemory))
    .unwrap()
}

#[test]
fn reduces_and_refuses_a_zero_denominator() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  assert_eq!(fraction(48_000, 2_002, workspace), fraction(24_000, 1_001, workspace));
  let negative = fraction(-6, 4, workspace);
  assert_eq!(texts(&negative), ("-3".to_owned(), "2".to_owned()));
  assert!(negative.is_negative());
  assert_eq!(
    ExactFraction::of_parts(true, 0, 5, workspace).unwrap(),
    ExactFraction::of_parts(false, 0, 1, workspace).unwrap()
  );
  assert_eq!(ExactFraction::of_parts(false, 1, 0, workspace), Ok(None));
  assert_eq!(fraction(i128::MIN, 1, workspace).numerator().to_u128(), Some(1 << 127));
}

#[test]
fn converts_ticks_exactly() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  // A Matroska chapter time of 2^64 - 1 nanoseconds, the example of json-output.md section 7.14: reduced, its
  // numerator lies beyond the exact range.
  let nanosecond = fraction(1, 1_000_000_000, workspace);
  let start = ExactFraction::of_ticks(i128::from(u64::MAX), &nanosecond, workspace)
    .unwrap()
    .unwrap();
  assert_eq!(
    texts(&start),
    ("3689348814741910323".to_owned(), "200000000".to_owned())
  );
  assert_eq!(Rational::of_fraction(&start), None);
  let tick = fraction(1, 48_000, workspace);
  let time = ExactFraction::of_ticks(-2_002, &tick, workspace).unwrap();
  assert_eq!(time, Some(fraction(-1_001, 24_000, workspace)));
}

#[test]
fn sums_what_cancels_only_once_whole() {
  // The review of plan Phase 3, task 10: (2^127 + 1)/2^127 + (2^127 - 1)/2^127 is exactly 2, though the sum of the
  // numerators passes 128 bits.
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let power = 1_u128 << 127;
  let above = ExactFraction::of_parts(false, power + 1, power, workspace)
    .unwrap()
    .unwrap();
  let below = ExactFraction::of_parts(false, power - 1, power, workspace)
    .unwrap()
    .unwrap();
  assert_eq!(above.sum(&below, workspace).unwrap(), Some(fraction(2, 1, workspace)));
  let negated = ExactFraction::of_parts(true, power - 1, power, workspace)
    .unwrap()
    .unwrap();
  assert_eq!(
    above.difference(&negated, workspace).unwrap(),
    Some(fraction(2, 1, workspace))
  );
  assert_eq!(
    above.difference(&below, workspace).unwrap().map(|value| texts(&value)),
    Some(("1".to_owned(), "85070591730234615865843651857942052864".to_owned()))
  );
}

#[test]
fn keeps_an_exact_value_wider_than_128_bits() {
  // The review of plan Phase 3, task 10: a sampling frequency of 2^-128, whose denominator needs 129 bits.
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let small = fraction(1, 1 << 64, workspace);
  let product = small.product(&small, workspace).unwrap().unwrap();
  assert_eq!(
    texts(&product),
    ("1".to_owned(), "340282366920938463463374607431768211456".to_owned())
  );
  assert_eq!(product.denominator().to_u128(), None);
  let back = product.quotient(&small, workspace).unwrap();
  assert_eq!(back, Some(small));
}

#[test]
fn adds_subtracts_multiplies_and_divides_exactly() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let third = fraction(1, 3, workspace);
  let sixth = fraction(-1, 6, workspace);
  let expected =
    |numerator, denominator, workspace: &mut Workspace<'_>| Some(fraction(numerator, denominator, workspace));
  assert_eq!(third.sum(&sixth, workspace).unwrap(), expected(1, 6, workspace));
  assert_eq!(sixth.sum(&third, workspace).unwrap(), expected(1, 6, workspace));
  assert_eq!(sixth.difference(&third, workspace).unwrap(), expected(-1, 2, workspace));
  assert_eq!(third.difference(&third, workspace).unwrap(), expected(0, 1, workspace));
  assert_eq!(sixth.sum(&sixth, workspace).unwrap(), expected(-1, 3, workspace));
  assert_eq!(third.product(&sixth, workspace).unwrap(), expected(-1, 18, workspace));
  assert_eq!(third.quotient(&sixth, workspace).unwrap(), expected(-2, 1, workspace));
  assert_eq!(third.quotient(&fraction(0, 1, workspace), workspace), Ok(None));
  assert_eq!(fraction(-1, 6, workspace).negation(), fraction(1, 6, workspace));
  assert_eq!(fraction(0, 1, workspace).negation(), fraction(0, 1, workspace));
}

#[test]
fn gives_none_where_a_part_passes_the_digits_of_an_exact_value() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  // 10^5000 - 1 squared has 10000 digits; times 10 it has 10001.
  let nines = "9".repeat(MAXIMUM_EXACT_DIGITS / 2);
  let part = Natural::from_digits(&nines, workspace).unwrap();
  let one = Natural::from_digits("1", workspace).unwrap();
  let wide = ExactFraction::reduced(false, part, one, workspace).unwrap().unwrap();
  let square = wide.product(&wide, workspace).unwrap().unwrap();
  assert_eq!(texts(&square).0.len(), MAXIMUM_EXACT_DIGITS);
  assert_eq!(square.product(&fraction(10, 1, workspace), workspace), Ok(None));
  assert_eq!(
    square
      .product(&fraction(1, 10, workspace), workspace)
      .map(|value| value.is_some()),
    Ok(true)
  );
}

#[test]
fn reads_a_fixed_point_number() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  for (integer, bits, numerator, denominator) in [
    (0x0001_8000, 16, 3, 2),
    (-0x0100, 8, -1, 1),
    (0, 64, 0, 1),
    (i64::MIN, 63, -1, 1),
    (1, 30, 1, 1 << 30),
  ] {
    let fixed = FixedPoint::new(integer, bits);
    let exact = ExactFraction::of_fixed_point(fixed, workspace).unwrap().unwrap();
    assert_eq!(
      exact,
      fraction(numerator, denominator, workspace),
      "{integer} over 2^{bits}"
    );
    assert_eq!(
      fixed.rational(),
      Rational::new(i64::try_from(numerator).unwrap(), u64::try_from(denominator).unwrap())
    );
  }
  let tiny = ExactFraction::of_fixed_point(FixedPoint::new(1, 64), workspace)
    .unwrap()
    .unwrap();
  assert_eq!(texts(&tiny), ("1".to_owned(), "18446744073709551616".to_owned()));
  assert_eq!(FixedPoint::new(1, 64).rational(), None);
}

#[test]
fn holds_a_rational_and_gives_one_back_within_the_exact_range() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let rational = Rational::new(-30_000, 1_001).unwrap();
  let fraction_of_rational = ExactFraction::of_rational(rational, workspace).unwrap();
  assert_eq!(Rational::of_fraction(&fraction_of_rational), Some(rational));
  let largest = fraction(9_007_199_254_740_991, 1, workspace);
  assert_eq!(
    Rational::of_fraction(&largest).map(|value| value.numerator()),
    Some(9_007_199_254_740_991)
  );
  assert_eq!(
    Rational::of_fraction(&fraction(1, 9_007_199_254_740_992, workspace)),
    None
  );
}

#[test]
fn returns_every_limb_and_gives_the_limit_that_refuses_one() {
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let third = fraction(1, 3, workspace);
  let sum = third.sum(&third, workspace).unwrap().unwrap();
  sum.release(workspace);
  third.release(workspace);
  assert_eq!(workspace.budget().working_memory(), 0);
  // A part of 1/2 holds 2 limbs, and making it takes a limb more for each part's working copy: 48 bytes. A product
  // of it takes 2 limbs for each of its parts beside its own 4, and the second does not fit.
  let mut small = Budget::new(&Limits::new().with_working_memory(48));
  let small = &mut Workspace::new(&mut small, &mut room);
  let half = fraction(1, 2, small);
  assert_eq!(half.product(&half, small), Err(Limit::WorkingMemory));
  half.release(small);
  assert_eq!(small.budget().working_memory(), 0);
  assert_eq!(small.budget().exhausted(), [Limit::WorkingMemory]);
}

#[test]
fn takes_back_optional_memory_before_the_working_memory_refuses_a_limb() {
  // The second review of plan Phase 3, task 10, found 1/2 refused while optional cache blocks held half of a working
  // memory of 64 bytes, and the working memory marked exhausted though releasing the blocks let it through.
  let mut budget = Budget::new(&Limits::new().with_working_memory(64));
  budget.try_charge_memory(32).unwrap();
  let mut cache = OptionalBlocks(32);
  let workspace = &mut Workspace::new(&mut budget, &mut cache);
  let half = ExactFraction::of_parts(false, 1, 2, workspace).unwrap().unwrap();
  assert_eq!(texts(&half), ("1".to_owned(), "2".to_owned()));
  half.release(workspace);
  assert_eq!(workspace.budget().exhausted(), []);
  assert_eq!(workspace.budget().working_memory(), 0);
  assert_eq!(cache.0, 0);
}

#[test]
fn decides_a_zero_denominator_and_a_zero_divisor_before_any_limb() {
  // The second review of plan Phase 3, task 10, found both refused by a working memory of 0 bytes.
  let (mut budget, mut room) = (budget(), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let (half, zero) = (fraction(1, 2, workspace), fraction(0, 1, workspace));
  let mut none = Budget::new(&Limits::new().with_working_memory(0));
  let empty = &mut Workspace::new(&mut none, &mut room);
  assert_eq!(ExactFraction::of_parts(false, 1, 0, empty), Ok(None));
  assert_eq!(ExactFraction::of_parts(true, u128::MAX, 0, empty), Ok(None));
  assert_eq!(half.quotient(&zero, empty), Ok(None));
  assert_eq!(zero.quotient(&zero, empty), Ok(None));
  assert_eq!(empty.budget().exhausted(), []);
  assert_eq!(empty.budget().usage().peak_working_memory(), 0);
}

#[test]
fn reads_zero_at_every_width_and_no_denominator_beyond_the_digits() {
  // The second review of plan Phase 3, task 10, found 0 over 2^128 given no rational and 0 over 2^(2^32 - 1) refused
  // by the working memory. A denominator of 2^33,219 has 10,000 digits; one of 2^33,220 has more, told before it is
  // built.
  for bits in [64, 65, 128, u32::try_from(EXACT_DIGITS_BOUND_BITS).unwrap(), u32::MAX] {
    assert_eq!(
      FixedPoint::new(0, bits).rational(),
      Rational::new(0, 1),
      "0 over 2^{bits}"
    );
    // 0/1 takes 2 limbs for its numerator and 1 for its denominator, and nothing is shifted.
    let mut none = Budget::new(&Limits::new().with_working_memory(3 * 8));
    let zero = ExactFraction::of_fixed_point(
      FixedPoint::new(0, bits),
      &mut Workspace::new(&mut none, &mut NoOptionalMemory),
    );
    assert_eq!(
      zero.unwrap().map(|zero| texts(&zero)),
      Some(("0".to_owned(), "1".to_owned()))
    );
    assert_eq!(FixedPoint::new(-6, bits).lowest_terms(), (-3, bits - 1));
  }
  for (integer, bits, digits) in [
    (1, EXACT_DIGITS_BOUND_BITS - 1, Some(10_000)),
    (2, EXACT_DIGITS_BOUND_BITS, Some(10_000)),
    (1, EXACT_DIGITS_BOUND_BITS, None),
    (-3, u64::from(u32::MAX), None),
  ] {
    let (mut budget, mut room) = (budget(), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    let fixed = FixedPoint::new(integer, u32::try_from(bits).unwrap());
    let exact = ExactFraction::of_fixed_point(fixed, workspace).unwrap();
    assert_eq!(
      exact.map(|exact| texts(&exact).1.len()),
      digits,
      "{integer} over 2^{bits}"
    );
    if digits.is_none() {
      assert_eq!(workspace.budget().usage().peak_working_memory(), 0);
    }
  }
}

#[test]
fn keeps_a_power_of_two_below_the_bound_without_building_the_bound() {
  // The third review of plan Phase 3, task 10, found 1/2^33,219 refused by 4,176 bytes of working memory, where
  // 1/2^33,218 fit: both denominators take 520 limbs, and the numerator 2, 16 bytes in all beside them.
  let bits = u32::try_from(EXACT_DIGITS_BOUND_BITS).unwrap();
  for (power, kept) in [(bits - 2, true), (bits - 1, true), (bits, false)] {
    let (mut budget, mut room) = (Budget::new(&Limits::new().with_working_memory(4_176)), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    let exact = ExactFraction::of_fixed_point(FixedPoint::new(1, power), workspace).unwrap();
    assert_eq!(exact.is_some(), kept, "1 over 2^{power}");
    if let Some(exact) = exact {
      assert_eq!(texts(&exact).1.len(), 10_000);
      exact.release(workspace);
    }
    assert_eq!(workspace.budget().exhausted(), []);
  }
}
