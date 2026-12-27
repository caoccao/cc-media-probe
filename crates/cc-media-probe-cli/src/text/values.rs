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

//! The values of the text layout that the tool writes in its own form (`docs/design/cli.md` section 8.1): a
//! duration as `HH:MM:SS.mmm`, rounded to the nearest millisecond, and a bit rate rounded to the nearest whole bit
//! per second, each with ties away from zero, and an estimate beside an absent value (R25).

use cc_media_probe::model::EstimateMethod;
use cc_media_probe::{Rational, Seconds};

use crate::constants::layout::{
  BITS_PER_SECOND, ESTIMATED, LIST_SEPARATOR, MILLISECONDS_PER_SECOND, MINUS_SIGN, NO_SIGN, SIXTY, UNKNOWN,
};

/// `seconds` as `HH:MM:SS.mmm`, whose hours have at least two digits and grow as needed.
pub(super) fn duration(seconds: Seconds) -> String {
  let exact = seconds.as_rational();
  let milliseconds = rounded(
    u128::from(exact.numerator().unsigned_abs()).saturating_mul(MILLISECONDS_PER_SECOND),
    u128::from(exact.denominator()),
  );
  let whole_seconds = milliseconds.checked_div(MILLISECONDS_PER_SECOND).unwrap_or_default();
  let minutes = whole_seconds.checked_div(SIXTY).unwrap_or_default();
  let hours = minutes.checked_div(SIXTY).unwrap_or_default();
  let milliseconds = milliseconds.checked_rem(MILLISECONDS_PER_SECOND).unwrap_or_default();
  let whole_seconds = whole_seconds.checked_rem(SIXTY).unwrap_or_default();
  let minutes = minutes.checked_rem(SIXTY).unwrap_or_default();
  format!(
    "{}{hours:02}:{minutes:02}:{whole_seconds:02}.{milliseconds:03}",
    sign(exact)
  )
}

/// `rate`, in bits per second, rounded to a whole number, with its unit.
pub(super) fn bit_rate(rate: Rational) -> String {
  let whole = rounded(
    u128::from(rate.numerator().unsigned_abs()),
    u128::from(rate.denominator()),
  );
  format!("{}{whole} {BITS_PER_SECOND}", sign(rate))
}

/// A file-level value: the value where present; otherwise the estimate with its method, after `unknown`, where one
/// exists, since an estimate never stands alone; otherwise `unknown`.
pub(super) fn with_estimate(value: Option<String>, estimate: Option<(String, &EstimateMethod)>) -> String {
  match (value, estimate) {
    (Some(value), _) => value,
    (None, Some((estimate, method))) => {
      format!("{UNKNOWN}{LIST_SEPARATOR}{ESTIMATED} {estimate} ({})", method.as_str())
    }
    (None, None) => UNKNOWN.to_owned(),
  }
}

/// `numerator ÷ denominator` rounded to the nearest whole number, a half away from zero: the floor of
/// `(2 × numerator + denominator) ÷ (2 × denominator)`. A rational's denominator is never 0.
fn rounded(numerator: u128, denominator: u128) -> u128 {
  let doubled = denominator.saturating_add(denominator);
  numerator
    .saturating_add(numerator)
    .saturating_add(denominator)
    .checked_div(doubled)
    .unwrap_or_default()
}

/// The sign of a negative value, which the magnitude written after it lacks.
fn sign(value: Rational) -> &'static str {
  if value.numerator() < 0 { MINUS_SIGN } else { NO_SIGN }
}
