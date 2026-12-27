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

//! The exact fractions of the values' target: a time stored in ticks and a fixed-point number, against the fraction
//! that reducing the plain product or quotient by Euclid's algorithm gives, and the arithmetic of two fractions,
//! against the identities that exact arithmetic keeps, results wider than 128 bits included. A fraction of 64-bit
//! parts and its products never pass the digits of an exact value, so a constructor gives none only for a zero
//! denominator, and an operation whose inverse applies gives the first fraction back, as the review of plan Phase 3,
//! task 10, asked. A fixed-point number is checked at every width that its fraction bits can have, against lowest terms
//! that the model finds by halving: 0 is 0/1 at every width, and a denominator of more bits than 10^10000 has gives
//! none, as the second review of that task asked, which found 0 with 128 fraction bits given no rational.

use super::checked::outcome;
use super::constants::{DIGITS_BOUND_BITS, FIRST_WIDE_CHOICE, LARGEST_EXACT, MINUS_SIGN, NO_SIGN, WIDE_FRACTION_BITS};
use crate::input::{Budget, NoOptionalMemory, Workspace};
use crate::utilities::{ByteReader, ExactFraction, FixedPoint, Natural, greatest_common_divisor};
use crate::{Limit, Limits, Rational, Seconds};

/// The fraction that `result` gives, or `None` for none or a limit, which the default limits never reach here.
fn given(result: Result<Option<ExactFraction>, Limit>) -> Option<ExactFraction> {
  result.ok().flatten()
}

/// The fraction of a signed numerator and a denominator.
fn fraction_of((numerator, denominator): (i64, u64), workspace: &mut Workspace<'_>) -> Option<ExactFraction> {
  let magnitude = u128::from(numerator.unsigned_abs());
  given(ExactFraction::of_parts(
    numerator < 0,
    magnitude,
    u128::from(denominator),
    workspace,
  ))
}

/// Whether `fraction` is the magnitude `numerator` over `denominator`, below zero where `negative`, in its parts and in
/// the texts of an exact value.
fn is_exactly(
  fraction: &ExactFraction,
  negative: bool,
  (numerator, denominator): (u128, u128),
  workspace: &mut Workspace<'_>,
) -> bool {
  let sign = if negative { MINUS_SIGN } else { NO_SIGN };
  let expected = ([sign, &numerator.to_string()].concat(), denominator.to_string());
  fraction.is_negative() == negative
    && fraction.numerator().to_u128() == Some(numerator)
    && fraction.denominator().to_u128() == Some(denominator)
    && fraction.texts(workspace).ok() == Some(expected)
}

/// Whether `fraction` gives a rational exactly where both of its parts are at most 2^53 - 1, and the rational gives the
/// fraction back.
fn holds_rational(fraction: &ExactFraction, workspace: &mut Workspace<'_>) -> bool {
  let within = |part: &Natural| part.to_u128().is_some_and(|part| part <= LARGEST_EXACT);
  let rational = Rational::of_fraction(fraction);
  rational.is_some() == (within(fraction.numerator()) && within(fraction.denominator()))
    && rational.is_none_or(|rational| {
      Seconds::from_rational(rational).as_rational() == rational
        && ExactFraction::of_rational(rational, workspace).ok().as_ref() == Some(fraction)
    })
}

/// The magnitude `numerator` over `denominator` reduced by Euclid's algorithm in 128 bits.
fn reduced(numerator: u128, denominator: u128) -> (u128, u128) {
  let divisor = greatest_common_divisor(numerator, denominator);
  (
    numerator.checked_div(divisor).unwrap_or_default(),
    denominator.checked_div(divisor).unwrap_or_default(),
  )
}

/// The outcome of `data`, a count of ticks (a signed 64-bit integer) and a tick's length as a numerator and a
/// denominator (unsigned 64-bit integers), each big-endian, or `None` for too few bytes.
pub(super) fn ticks(data: &[u8]) -> Option<&'static str> {
  let mut reader = ByteReader::new(data);
  let (ticks, numerator, denominator) = (
    reader.big_endian::<i64>().ok()?,
    reader.big_endian::<u64>().ok()?,
    reader.big_endian::<u64>().ok()?,
  );
  let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let Some(length) = given(ExactFraction::of_parts(
    false,
    u128::from(numerator),
    u128::from(denominator),
    workspace,
  )) else {
    return Some(outcome(false, denominator == 0));
  };
  let converted = given(ExactFraction::of_ticks(i128::from(ticks), &length, workspace));
  // The plain product holds below 2^127, and reducing it gives the one fraction of its value.
  let magnitude = u128::from(ticks.unsigned_abs()).saturating_mul(u128::from(numerator));
  let expected = reduced(magnitude, u128::from(denominator));
  let held = denominator != 0
    && converted.as_ref().is_some_and(|time| {
      is_exactly(time, ticks < 0 && magnitude != 0, expected, workspace) && holds_rational(time, workspace)
    });
  Some(outcome(true, held))
}

/// The magnitude and the power of 2 of `integer` over 2^`bits` in lowest terms, halving both while each is even: 0
/// over 2^0 for 0.
fn halved(integer: i64, bits: u32) -> (u64, u32) {
  let (mut magnitude, mut power) = (integer.unsigned_abs(), bits);
  if magnitude == 0 {
    return (0, 0);
  }
  while magnitude & 1 == 0 && power > 0 {
    magnitude = magnitude.wrapping_shr(1);
    power = power.saturating_sub(1);
  }
  (magnitude, power)
}

/// Whether `number`, of the magnitude `magnitude` over 2^`power` and below zero where `negative`, with a denominator
/// beyond 128 bits, has those parts and no rational.
fn holds_wide_power(
  number: &ExactFraction,
  (negative, magnitude, power): (bool, u64, u32),
  workspace: &mut Workspace<'_>,
) -> bool {
  let one = Natural::of_u128(1, workspace).ok();
  let denominator = one.and_then(|one| one.shifted_left(u64::from(power), workspace).ok());
  number.is_negative() == negative
    && number.numerator().to_u128() == Some(u128::from(magnitude))
    && denominator.as_ref() == Some(number.denominator())
    && Rational::of_fraction(number).is_none()
}

/// The outcome of `data`, a fixed-point number's integer (a signed 64-bit integer, big-endian) and a byte that gives
/// its fraction bits, or `None` for too few bytes: a byte up to 128 gives them itself, and a greater byte one of
/// `WIDE_FRACTION_BITS`. The number is the integer over 2 to the power of the bits in lowest terms, with its rational
/// wherever the fraction gives one, and none only for a denominator of more bits than 10^10000 has.
pub(super) fn fixed_point(data: &[u8]) -> Option<&'static str> {
  let mut reader = ByteReader::new(data);
  let integer = reader.big_endian::<i64>().ok()?;
  let choice = reader.byte().ok()?;
  let bits = match choice.checked_sub(FIRST_WIDE_CHOICE) {
    None => u32::from(choice),
    Some(wide) => *WIDE_FRACTION_BITS.get(usize::from(wide).checked_rem(WIDE_FRACTION_BITS.len())?)?,
  };
  let fixed = FixedPoint::new(integer, bits);
  let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let converted = given(ExactFraction::of_fixed_point(fixed, workspace));
  let (magnitude, power) = halved(integer, bits);
  let negative = integer < 0;
  let held = match (converted.as_ref(), 1_u128.checked_shl(power)) {
    (Some(number), Some(denominator)) => {
      is_exactly(number, negative, (u128::from(magnitude), denominator), workspace)
        && holds_rational(number, workspace)
        && fixed.rational() == Rational::of_fraction(number)
    }
    (Some(number), None) => {
      power < DIGITS_BOUND_BITS
        && fixed.rational().is_none()
        && holds_wide_power(number, (negative, magnitude, power), workspace)
    }
    (None, _) => power >= DIGITS_BOUND_BITS,
  };
  Some(outcome(converted.is_some(), held))
}

/// Whether the square of `product`, which can pass 128 bits, divided by the product gives the product back, and the
/// square plus `first` less `first` gives the square back, its denominator read back from its text.
fn holds_wide(product: &ExactFraction, first: &ExactFraction, workspace: &mut Workspace<'_>) -> bool {
  let Some(square) = given(product.product(product, workspace)) else {
    return false;
  };
  let quotient = given(square.quotient(product, workspace));
  let sum = given(square.sum(first, workspace));
  let back = sum.as_ref().and_then(|sum| given(sum.difference(first, workspace)));
  let denominator = square.texts(workspace).ok().map(|(_, denominator)| denominator);
  let read = denominator.and_then(|denominator| Natural::from_digits(&denominator, workspace).ok());
  (product.numerator().is_zero() || quotient.as_ref() == Some(product))
    && back.as_ref() == Some(&square)
    && read.as_ref() == Some(square.denominator())
}

/// The outcome of `data`, two fractions, each a signed 64-bit numerator and an unsigned 64-bit denominator,
/// big-endian, or `None` for too few bytes.
pub(super) fn arithmetic(data: &[u8]) -> Option<&'static str> {
  let mut reader = ByteReader::new(data);
  let mut parts =
    || -> Option<(i64, u64)> { Some((reader.big_endian::<i64>().ok()?, reader.big_endian::<u64>().ok()?)) };
  let (first_parts, second_parts) = (parts()?, parts()?);
  let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
  let workspace = &mut Workspace::new(&mut budget, &mut room);
  let (first, second) = (
    fraction_of(first_parts, workspace),
    fraction_of(second_parts, workspace),
  );
  let made = first.is_some() == (first_parts.1 != 0) && second.is_some() == (second_parts.1 != 0);
  let (Some(first), Some(second)) = (first, second) else {
    return Some(outcome(false, made));
  };
  let is_first = |result: Option<ExactFraction>| result.as_ref() == Some(&first);
  let zero = fraction_of((0, 1), workspace);
  let sum = given(first.sum(&second, workspace));
  let product = given(first.product(&second, workspace));
  let sum_back = sum.as_ref().and_then(|sum| given(sum.difference(&second, workspace)));
  let product_back = product
    .as_ref()
    .and_then(|product| given(product.quotient(&second, workspace)));
  let negated_twice = fraction_of(first_parts, workspace).map(|fraction| fraction.negation().negation());
  let held = made
    && sum.is_some()
    && sum == given(second.sum(&first, workspace))
    && is_first(sum_back)
    && given(first.difference(&first, workspace)) == zero
    && product == given(second.product(&first, workspace))
    && if second.numerator().is_zero() {
      product_back.is_none()
    } else {
      is_first(product_back)
    }
    && zero
      .as_ref()
      .is_some_and(|zero| given(first.quotient(zero, workspace)).is_none())
    && is_first(negated_twice)
    && product
      .as_ref()
      .is_some_and(|product| holds_wide(product, &first, workspace));
  Some(outcome(true, held))
}
