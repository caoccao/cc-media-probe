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

//! The epochs from which formats count an instant, and the `UtcTime` that a count from one gives. A count is of whole
//! seconds, 100-nanosecond intervals or nanoseconds, and each day has 86,400 seconds, as an RFC 3339 time and the
//! definition of each epoch's count have them: RFC 8794 section 7.6 counts "nanoseconds from the precise beginning of
//! the third millennium", whose own stated range, from 1708-09-11T00:12:44.854775808 to
//! 2293-04-11T11:47:16.854775807, disagrees with that count, which gives 1708-09-22T00:12:43.145224192 and
//! 2293-04-11T23:47:16.854775807, so the count is followed. An instant outside the years 0 to 9999 is implausible:
//! the normalized time is absent, and the details keep the stored count (`api.md` section 7, "Instants").

use super::UtcTime;
use super::constants::{EARLIEST_UTC_SECOND, NANOSECONDS_PER_SECOND, UTC_SECONDS_END, YEAR_2001_EPOCH};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::{NANOSECONDS_PER_INTERVAL, YEAR_1601_EPOCH, YEAR_1904_EPOCH};

/// The instant from which a format counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Epoch {
  /// 1601-01-01T00:00:00Z, of an ASF file's Creation Date (`microsoft-asf-specification` section 3.2).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Year1601,
  /// Midnight, Jan. 1, 1904, in UTC, of an ISO base media file's `creation_time` and `modification_time`
  /// (ISO/IEC 14496-12:2015, 8.2.2.3).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Year1904,
  /// 2001-01-01T00:00:00.000000000 UTC, of an EBML Date Element (RFC 8794 section 7.6).
  Year2001,
}

/// The unit of a count from an epoch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimeUnit {
  /// Whole seconds.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Seconds,
  /// Intervals of 100 nanoseconds.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Intervals,
  /// Nanoseconds.
  Nanoseconds,
}

impl Epoch {
  /// The epoch in seconds from 1970-01-01T00:00:00Z.
  fn seconds_since_unix_epoch(self) -> i64 {
    match self {
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Epoch::Year1601 => YEAR_1601_EPOCH,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Epoch::Year1904 => YEAR_1904_EPOCH,
      Epoch::Year2001 => YEAR_2001_EPOCH,
    }
  }
}

impl TimeUnit {
  /// The nanoseconds of the unit.
  fn nanoseconds(self) -> i128 {
    match self {
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      TimeUnit::Seconds => i128::from(NANOSECONDS_PER_SECOND),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      TimeUnit::Intervals => NANOSECONDS_PER_INTERVAL,
      TimeUnit::Nanoseconds => 1,
    }
  }
}

impl UtcTime {
  /// The instant `count` units after `epoch`, before it for a negative count, or `None` for an instant outside the
  /// years 0 to 9999.
  pub(crate) fn after(epoch: Epoch, count: i128, unit: TimeUnit) -> Option<UtcTime> {
    let second = i128::from(NANOSECONDS_PER_SECOND);
    let nanoseconds = i128::from(epoch.seconds_since_unix_epoch())
      .checked_mul(second)?
      .checked_add(count.checked_mul(unit.nanoseconds())?)?;
    let seconds = i64::try_from(nanoseconds.div_euclid(second)).ok()?;
    let fraction = u32::try_from(nanoseconds.rem_euclid(second)).ok()?;
    (EARLIEST_UTC_SECOND..UTC_SECONDS_END)
      .contains(&seconds)
      .then(|| UtcTime::from_parts(seconds, fraction))
      .flatten()
  }
}

#[cfg(test)]
mod tests {
  use super::{Epoch, TimeUnit};
  use crate::model::UtcTime;

  fn parts(time: Option<UtcTime>) -> Option<(i64, u32)> {
    time.map(|time| (time.seconds_since_unix_epoch(), time.nanoseconds()))
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  #[test]
  fn counts_from_each_epoch() {
    // Each epoch itself, and 1970-01-01 from each: 11,644,473,600 seconds after 1601, 2,082,844,800 after 1904, and
    // 978,307,200 before 2001.
    for (epoch, seconds) in [
      (Epoch::Year1601, -11_644_473_600),
      (Epoch::Year1904, -2_082_844_800),
      (Epoch::Year2001, 978_307_200),
    ] {
      assert_eq!(parts(UtcTime::after(epoch, 0, TimeUnit::Seconds)), Some((seconds, 0)));
      assert_eq!(
        parts(UtcTime::after(epoch, -i128::from(seconds), TimeUnit::Seconds)),
        Some((0, 0))
      );
    }
    assert_eq!(
      parts(UtcTime::after(
        Epoch::Year1601,
        116_444_736_010_000_005,
        TimeUnit::Intervals
      )),
      Some((1, 500))
    );
  }

  #[test]
  fn gives_the_whole_range_of_an_ebml_date() {
    // The extremes of a signed 64-bit count of nanoseconds from 2001: 1708-09-22T00:12:43.145224192Z and
    // 2293-04-11T23:47:16.854775807Z, which the nanoseconds below a second keep.
    let earliest = UtcTime::after(Epoch::Year2001, i128::from(i64::MIN), TimeUnit::Nanoseconds);
    let latest = UtcTime::after(Epoch::Year2001, i128::from(i64::MAX), TimeUnit::Nanoseconds);
    assert_eq!(parts(earliest), Some((-8_245_064_837, 145_224_192)));
    assert_eq!(parts(latest), Some((10_201_679_236, 854_775_807)));
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  #[test]
  fn leaves_out_an_instant_outside_the_years_0_to_9999() {
    // 2^64 - 1 seconds after 1904 lies far beyond year 9999; the last nanosecond of 9999 and the first of year 0 do
    // not.
    assert_eq!(
      UtcTime::after(Epoch::Year1904, i128::from(u64::MAX), TimeUnit::Seconds),
      None
    );
    let last = UtcTime::after(
      Epoch::Year2001,
      253_402_300_800_i128 * 1_000_000_000 - 978_307_200_000_000_001,
      TimeUnit::Nanoseconds,
    );
    assert_eq!(parts(last), Some((253_402_300_799, 999_999_999)));
    let after = UtcTime::after(
      Epoch::Year2001,
      253_402_300_800_i128 * 1_000_000_000 - 978_307_200_000_000_000,
      TimeUnit::Nanoseconds,
    );
    assert_eq!(after, None);
    assert_eq!(
      parts(UtcTime::after(Epoch::Year1904, -60_084_374_400, TimeUnit::Seconds)),
      Some((-62_167_219_200, 0))
    );
    assert_eq!(
      UtcTime::after(Epoch::Year1904, -60_084_374_401, TimeUnit::Seconds),
      None
    );
    assert_eq!(UtcTime::after(Epoch::Year1601, i128::MAX, TimeUnit::Intervals), None);
  }
}
