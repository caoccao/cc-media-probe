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

//! The instants of the values' target, against the count's total in nanoseconds from 1970-01-01T00:00:00Z, with the
//! days before each epoch and each end of the years 0 to 9999 counted year by year by the leap rule of the Gregorian
//! calendar, rather than taken from the library's stated numbers.

use super::checked::outcome;
use super::constants::{
  DAYS_PER_YEAR, EPOCH_YEARS, EPOCHS, FIRST_YEAR, LEAP_YEAR_CYCLES, NANOSECONDS_PER_SECOND, SECONDS_PER_DAY,
  TIME_UNITS, UNIT_NANOSECONDS, UNIX_EPOCH_YEAR, YEAR_AFTER_LAST,
};
use crate::model::{Epoch, TimeUnit, UtcTime};
use crate::utilities::ByteReader;

/// Whether `year` is a leap year: divisible by 4, but not by 100 unless by 400.
fn is_leap(year: i64) -> bool {
  let [four, hundred, four_hundred] = LEAP_YEAR_CYCLES;
  let divides = |cycle: i64| year.rem_euclid(cycle) == 0;
  divides(four) && (!divides(hundred) || divides(four_hundred))
}

/// The nanoseconds from 1970-01-01T00:00:00Z to January 1 of `year`, negative before it.
fn nanoseconds_to(year: i64) -> i128 {
  let days = |years: std::ops::Range<i64>| {
    years
      .map(|year| DAYS_PER_YEAR.saturating_add(i64::from(is_leap(year))))
      .fold(0_i64, i64::saturating_add)
  };
  let days = if year >= UNIX_EPOCH_YEAR {
    days(UNIX_EPOCH_YEAR..year)
  } else {
    days(year..UNIX_EPOCH_YEAR).saturating_neg()
  };
  i128::from(days.saturating_mul(SECONDS_PER_DAY)).saturating_mul(NANOSECONDS_PER_SECOND)
}

/// The outcome of `data`, a byte that chooses the epoch, a byte that chooses the unit, each modulo their number, and a
/// count, a signed 64-bit integer, big-endian, or `None` for too few bytes.
pub(super) fn instant(data: &[u8]) -> Option<&'static str> {
  let mut reader = ByteReader::new(data);
  let epoch_index = usize::from(reader.byte().ok()?).checked_rem(EPOCHS)?;
  let unit_index = usize::from(reader.byte().ok()?).checked_rem(TIME_UNITS)?;
  let count = reader.big_endian::<i64>().ok()?;
  let epoch = *[Epoch::Year1601, Epoch::Year1904, Epoch::Year2001].get(epoch_index)?;
  let unit = *[TimeUnit::Seconds, TimeUnit::Intervals, TimeUnit::Nanoseconds].get(unit_index)?;
  let total = nanoseconds_to(*EPOCH_YEARS.get(epoch_index)?)
    .saturating_add(i128::from(count).saturating_mul(*UNIT_NANOSECONDS.get(unit_index)?));
  let within = (nanoseconds_to(FIRST_YEAR)..nanoseconds_to(YEAR_AFTER_LAST)).contains(&total);
  let instant = UtcTime::after(epoch, i128::from(count), unit);
  let held = instant.is_some() == within
    && instant.is_none_or(|instant| {
      let seconds = i128::from(instant.seconds_since_unix_epoch()).saturating_mul(NANOSECONDS_PER_SECOND);
      seconds.saturating_add(i128::from(instant.nanoseconds())) == total
        && i128::from(instant.nanoseconds()) < NANOSECONDS_PER_SECOND
    });
  Some(outcome(instant.is_some(), held))
}
