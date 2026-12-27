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

use super::{Natural, Uncounted};

/// The natural that `digits` spell.
fn number(digits: &str) -> Natural {
  let Ok(number) = Natural::from_digits(digits, &mut Uncounted);
  number
}

#[test]
fn reads_digits_of_any_width_into_limbs() {
  assert!(number("0").is_zero());
  assert!(number("1").is_one());
  assert_eq!(number("18446744073709551615").limbs, [u64::MAX]);
  assert_eq!(number("18446744073709551616").limbs, [0, 1]);
  assert_eq!(number("170141183460469231731687303715884105728").limbs, [0, 1 << 63]);
  assert_eq!(
    number("340282366920938463463374607431768211455").to_u128(),
    Some(u128::MAX)
  );
  assert_eq!(number("340282366920938463463374607431768211456").to_u128(), None);
  let Ok(value) = Natural::of_u128(u128::MAX, &mut Uncounted);
  assert_eq!(value, number("340282366920938463463374607431768211455"));
  let Ok(zero) = Natural::of_u128(0, &mut Uncounted);
  assert!(zero.is_zero() && zero.limbs.is_empty());
}

#[test]
fn finds_the_greatest_common_divisor_with_its_powers_of_two() {
  let source = &mut Uncounted;
  for (first, second, divisor) in [
    ("48000", "2002", "2"),
    ("7", "13", "1"),
    ("0", "5", "5"),
    ("5", "0", "5"),
    ("0", "0", "0"),
    // 2^130 × 15 and 2^70 × 35, whose divisor is 2^70 × 5.
    (
      "20416942015256307807802476445906092687360",
      "41320706725109395619840",
      "5902958103587056517120",
    ),
    (
      "340282366920938463463374607431768211456",
      "18446744073709551616",
      "18446744073709551616",
    ),
  ] {
    let Ok(found) = number(first).greatest_common_divisor(&number(second), source);
    assert_eq!(found, number(divisor), "{first} and {second}");
  }
}

/// Limbs from the allocator, with the lists counted.
struct Counted(usize);

impl super::number::LimbSource for Counted {
  type Refusal = std::convert::Infallible;

  fn take(&mut self, capacity: usize) -> Result<Vec<u64>, std::convert::Infallible> {
    self.0 = self.0.saturating_add(1);
    Ok(Vec::with_capacity(capacity))
  }

  fn give_back(&mut self, limbs: Vec<u64>) {
    drop(limbs);
  }
}

#[test]
fn knows_the_divisor_of_0_and_1_without_a_step() {
  // The second review of plan Phase 3, task 10, found a whole number of 10,000 digits over 1 reduced step by step:
  // the divisor of 0 or 1 and any number is a copy, one list.
  let wide = number(&"9".repeat(crate::constants::MAXIMUM_EXACT_DIGITS));
  for (first, second, divisor) in [
    (&wide, &number("1"), "1"),
    (&number("1"), &wide, "1"),
    (&number("0"), &wide, ""),
  ] {
    let mut source = Counted(0);
    let Ok(found) = first.greatest_common_divisor(second, &mut source);
    assert_eq!(source.0, 1);
    assert!(divisor.is_empty() && found == *second || found == number(divisor));
  }
}

#[test]
fn shifts_by_whole_limbs_and_by_bits() {
  let source = &mut Uncounted;
  let Ok(shifted) = number("3").shifted_left(130, source);
  assert_eq!(shifted.limbs, [0, 0, 12]);
  assert_eq!(shifted.trailing_zeros(), 130);
  let mut back = shifted;
  back.shift_right(129);
  assert_eq!(back, number("6"));
  let Ok(same) = number("5").shifted_left(64, source);
  assert_eq!(same.limbs, [0, 5]);
  let Ok(zero) = number("0").shifted_left(7, source);
  assert!(zero.is_zero() && zero.trailing_zeros() == 0);
  let mut gone = number("5");
  gone.shift_right(200);
  assert!(gone.is_zero());
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
mod arithmetic {
  use super::{Uncounted, number};
  use crate::constants::MAXIMUM_EXACT_DIGITS;
  use crate::input::tests::OptionalBlocks;
  use crate::input::{Budget, NoOptionalMemory, Workspace};
  use crate::utilities::Natural;
  use crate::utilities::{EXACT_DIGITS_BOUND_BITS, LimbSource};
  use crate::{Limit, Limits};

  #[test]
  fn adds_subtracts_and_multiplies_across_limbs() {
    let source = &mut Uncounted;
    let largest = number("340282366920938463463374607431768211455");
    let Ok(sum) = largest.sum(&number("1"), source);
    assert_eq!(sum, number("340282366920938463463374607431768211456"));
    let Ok(sum) = number("1").sum(&largest, source);
    assert_eq!(sum.limbs, [0, 0, 1]);
    let Ok(difference) = sum.difference(&number("1"), source);
    assert_eq!(difference, largest);
    let Ok(square) = number("18446744073709551615").product(&number("18446744073709551615"), source);
    assert_eq!(square, number("340282366920938463426481119284349108225"));
    let Ok(product) =
      number("10000000000000000000000000000000000000007").product(&number("1000000000000000000000000000009"), source);
    assert_eq!(
      product,
      number("10000000000000000000000000000090000000007000000000000000000000000000063")
    );
    let Ok(zero) = number("0").product(&largest, source);
    assert!(zero.is_zero());
  }

  #[test]
  fn divides_exactly_by_an_odd_or_even_divisor() {
    let source = &mut Uncounted;
    for (dividend, divisor, quotient) in [
      (
        "10000000000000000000000000000090000000007000000000000000000000000000063",
        "1000000000000000000000000000009",
        "10000000000000000000000000000000000000007",
      ),
      // 2^200 × 3^50 over 2^100 × 3^20.
      (
        "1153617588319010271378133306175011326520419737189530113840977835459429144159137562624",
        "4420024338794077316988270789431736139776",
        "260998017181451471490840401845154587317633024",
      ),
      ("0", "7", "0"),
      ("18446744073709551615", "18446744073709551615", "1"),
    ] {
      let Ok(found) = number(dividend).exact_quotient(&number(divisor), source);
      assert_eq!(found, number(quotient), "{dividend} over {divisor}");
    }
  }

  #[test]
  fn writes_decimal_text_at_exactly_its_length() {
    let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    for (digits, negative, text) in [
      ("0", false, "0"),
      ("10000000000000000000", true, "-10000000000000000000"),
      ("9999999999999999999", false, "9999999999999999999"),
      (
        "10000000000000000000000000000090000000007000000000000000000000000000063",
        false,
        "10000000000000000000000000000090000000007000000000000000000000000000063",
      ),
    ] {
      let written = number(digits).decimal_text(negative, workspace).unwrap();
      assert_eq!((written.as_str(), written.capacity()), (text, text.len()));
    }
    assert_eq!(workspace.budget().working_memory(), 0);
  }

  #[test]
  fn has_at_most_the_digits_of_an_exact_value() {
    let source = &mut Uncounted;
    let largest = "9".repeat(MAXIMUM_EXACT_DIGITS);
    let bound = format!("1{}", "0".repeat(MAXIMUM_EXACT_DIGITS));
    assert_eq!(number(&largest).has_exact_digits(source), Ok(true));
    assert_eq!(number(&bound).has_exact_digits(source), Ok(false));
    assert_eq!(number("0").has_exact_digits(source), Ok(true));
    let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
    let text = number(&largest).decimal_text(true, &mut Workspace::new(&mut budget, &mut room));
    assert_eq!(text.map(|text| text.len()), Ok(MAXIMUM_EXACT_DIGITS + 1));
  }

  #[test]
  fn tells_the_digits_by_the_bits_and_builds_the_bound_only_at_its_bits() {
    // The second review of plan Phase 3, task 10, found 10^10000 held for the whole process, outside the budget: the
    // bound has 33,220 bits, a number of other bits needs no limb to be told, and the bound built for a number of its
    // bits is charged and given back.
    let source = &mut Uncounted;
    let Ok(bound) = Natural::exact_digits_bound(source);
    assert_eq!(bound, number(&format!("1{}", "0".repeat(MAXIMUM_EXACT_DIGITS))));
    assert_eq!(bound.bits(), EXACT_DIGITS_BOUND_BITS);
    let Ok(below) = Natural::of_u128(1, source).map(|one| one.shifted_left(EXACT_DIGITS_BOUND_BITS - 2, source));
    let Ok(above) = Natural::of_u128(1, source).map(|one| one.shifted_left(EXACT_DIGITS_BOUND_BITS, source));
    let (Ok(below), Ok(above)) = (below, above);
    let mut none = Budget::new(&Limits::new().with_working_memory(0));
    let (mut room, mut cache) = (NoOptionalMemory, OptionalBlocks(0));
    let empty = &mut Workspace::new(&mut none, &mut room);
    assert_eq!(below.has_exact_digits(empty), Ok(true));
    assert_eq!(above.has_exact_digits(empty), Ok(false));
    assert_eq!(bound.has_exact_digits(empty), Err(Limit::WorkingMemory));
    let bytes = u64::try_from(bound.limbs.capacity() * size_of::<u64>()).unwrap();
    let mut budget = Budget::new(&Limits::new().with_working_memory(bytes));
    budget.try_charge_memory(bytes).unwrap();
    cache.0 = bytes;
    let workspace = &mut Workspace::new(&mut budget, &mut cache);
    let Ok(within) = bound.difference(&number("1"), &mut Uncounted);
    assert_eq!(within.has_exact_digits(workspace), Ok(true));
    assert_eq!(bound.has_exact_digits(workspace), Ok(false));
    assert_eq!(workspace.budget().working_memory(), 0);
    assert_eq!(workspace.budget().usage().peak_working_memory(), bytes);
    assert_eq!(workspace.budget().exhausted(), []);
  }

  #[test]
  fn charges_its_limbs_to_the_working_memory_and_returns_them() {
    let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    let limbs = workspace.take(3).unwrap();
    assert_eq!(workspace.budget().working_memory(), 24);
    workspace.give_back(limbs);
    assert_eq!(workspace.budget().working_memory(), 0);
    let mut small = Budget::new(&Limits::new().with_working_memory(16));
    let small = &mut Workspace::new(&mut small, &mut room);
    assert_eq!(small.take(3), Err(Limit::WorkingMemory));
    assert_eq!(small.budget().working_memory(), 0);
    assert_eq!(small.budget().exhausted(), [Limit::WorkingMemory]);
    assert_eq!(
      number("340282366920938463463374607431768211456").decimal_text(false, small),
      Err(Limit::WorkingMemory)
    );
  }

  #[test]
  fn takes_back_optional_memory_before_a_list_of_limbs_names_the_limit() {
    // The second review of plan Phase 3, task 10, found a list refused while optional cache blocks held the working
    // memory, and the working memory marked exhausted.
    let mut budget = Budget::new(&Limits::new().with_working_memory(32));
    budget.try_charge_memory(24).unwrap();
    let mut cache = OptionalBlocks(24);
    let workspace = &mut Workspace::new(&mut budget, &mut cache);
    let limbs = workspace.take(3).unwrap();
    assert_eq!(workspace.budget().working_memory(), 24);
    assert_eq!(workspace.budget().exhausted(), []);
    assert_eq!(workspace.take(2), Err(Limit::WorkingMemory));
    assert_eq!(workspace.budget().exhausted(), [Limit::WorkingMemory]);
    workspace.give_back(limbs);
    assert_eq!(cache.0, 0);
  }
}
