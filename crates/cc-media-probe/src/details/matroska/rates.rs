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

//! The quantities of a segment's time that stand nowhere in a report which is read (JSON guide section 8). A probe
//! computes the duration wherever the segment stores a time, and the bit rate wherever it knows the size, which it does
//! once it walked the segment to its end. So the storage alone keeps either from the report, for a reason of the
//! timing. And a warning says that a rate is beyond the exact range only where some size that the segment can have
//! gives one.
//!
//! The review of plan revision 317 read reports in which an omitted warning, or an omitted reason of discovery, stood
//! for that reason, and one that warned of a rate for which the input was too short.

use super::MatroskaDetails;
use super::accounts::Account;
use super::constants::SIZES_IN_A_ROW;
use super::discovery::names_the_storage;
use super::timing::{SegmentSize, Timing};
use crate::MediaReport;
use crate::completeness::{Part, PartReason, TimingStatus};
use crate::constants::{BEYOND_EXACT_RANGE_CODE, BITS_PER_BYTE, LARGEST_EXACT};
use crate::diagnostics::Diagnostic;
use crate::utilities::{ExactFraction, greatest_common_divisor, widen};

/// The seconds of a segment, a reduced fraction above 0.
#[derive(Clone, Copy, Debug)]
pub(super) struct Time {
  /// The numerator, or nothing where it has more than 128 bits.
  numerator: Option<u128>,
  denominator: u128,
}

impl Time {
  /// That of `seconds`, or nothing where they are none.
  pub(super) fn of(seconds: &ExactFraction) -> Option<Time> {
    let numerator = seconds.numerator().to_u128();
    let denominator = seconds.denominator().to_u128()?;
    (numerator != Some(0)).then_some(Time { numerator, denominator })
  }

  /// Whether some segment of `least` to `most` bytes has a bit rate over this time that is beyond the exact range.
  pub(super) fn has_a_rate_beyond(self, least: u64, most: u64) -> bool {
    let Some(numerator) = self.numerator else {
      // The bits of a segment have too few factors to bring such a one into the range.
      return least <= most;
    };
    let sizes = (0..SIZES_IN_A_ROW).map_while(|back| most.checked_sub(back).filter(|bytes| *bytes >= least));
    let is_beyond = |part: u128, divisor: u128| {
      let reduced = part.checked_div(divisor);
      reduced.is_some_and(|part| part > u128::from(LARGEST_EXACT))
    };
    sizes
      .map(|bytes| {
        let bits = u128::from(bytes).saturating_mul(BITS_PER_BYTE);
        bits.saturating_mul(self.denominator)
      })
      .any(|bits| {
        let divisor = greatest_common_divisor(bits, numerator);
        is_beyond(bits, divisor) || is_beyond(numerator, divisor)
      })
  }
}

/// How many warnings of `report` are of its duration or its bit rate.
fn warned_times(report: &MediaReport) -> u64 {
  let is_of_a_time = |own: &&Diagnostic| own.warns_of(BEYOND_EXACT_RANGE_CODE) && own.offset() != Some(0);
  widen(report.diagnostics().iter().filter(is_of_a_time).count())
}

/// Whether `report` warns of a bit rate that stands nowhere in it.
pub(super) fn warns_of_a_missing_rate(timing: &Timing, report: &MediaReport) -> bool {
  warned_times(report) > timing.known_warnings
}

impl MatroskaDetails {
  /// Whether the report lacks the duration or the bit rate of its segment, by this `account` of it, and no reason of
  /// the timing says that the storage refused one. Both are of the whole segment, so the reason names no stream (the
  /// review of plan revision 318).
  pub(super) fn lacks_a_refused_time(&self, account: Account, timing: &Timing, report: &MediaReport) -> bool {
    let lacks_the_rate = !matches!(timing.size, SegmentSize::Stated(_))
      && timing.time.is_some()
      && (self.has_ended_by(account, report) || warns_of_a_missing_rate(timing, report));
    let completeness = report.completeness();
    let mut given = completeness
      .reasons()
      .iter()
      .chain(completeness.record().first_reasons());
    let is_refusal = |own: &PartReason| {
      let is_of_the_segment = own.part() == &Part::Timing && own.stream().is_none();
      is_of_the_segment && (names_the_storage(own.reason()) || own.reason().is_of_a_newer_kind())
    };
    (timing.lacks_the_duration || lacks_the_rate)
      && !matches!(completeness.timing(), TimingStatus::Unrecognized(_))
      && !given.any(is_refusal)
  }
}

#[cfg(test)]
mod tests {
  use super::super::duration::rate_of_bytes;
  use super::Time;
  use crate::input::{Budget, NoOptionalMemory, Workspace};
  use crate::utilities::ExactFraction;
  use crate::{Limits, Rational};

  /// What a search finds that computes the rate of each size.
  #[test]
  fn a_rate_beyond_the_range_is_found_where_a_size_has_one() {
    const NANOSECONDS: u128 = 1_000_000_000;
    let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    let largest = 1_u128 << 53;
    let mut found = [0, 0];
    for numerator in [
      1,
      NANOSECONDS,
      1_500_500_000,
      largest - 1,
      largest,
      largest + 1,
      (largest - 111) * 8,
      (largest + 1) * 8,
      3 * 5 * 7 * 11 * 13 * 17 * 19 * 23 * 29 * 31 * 37 * 41,
      u128::from(u64::MAX) * 1_000_000_007,
    ] {
      for denominator in [1, NANOSECONDS] {
        let seconds = ExactFraction::of_parts(false, numerator, denominator, workspace)
          .unwrap()
          .unwrap();
        let time = Time::of(&seconds).unwrap();
        for (least, most) in [
          (5, 5),
          (5, 116),
          (30, 60),
          (1_125_000, 1_126_000),
          (140_737_488, 140_738_000),
        ] {
          let is_there = (least..=most).any(|bytes| {
            let rate = rate_of_bytes(&seconds, bytes, workspace).unwrap().unwrap();
            Rational::of_fraction(&rate).is_none()
          });
          assert_eq!(
            time.has_a_rate_beyond(least, most),
            is_there,
            "{numerator} {denominator} {least} {most}"
          );
          found[usize::from(is_there)] += 1;
        }
        assert!(!time.has_a_rate_beyond(6, 5));
      }
    }
    assert!(found.iter().all(|count| *count > 20), "{found:?}");
  }

  #[test]
  fn no_time_has_no_rate_and_a_long_one_is_beyond_the_range() {
    let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    let nothing = ExactFraction::of_parts(false, 0, 1, workspace).unwrap().unwrap();
    assert!(Time::of(&nothing).is_none());
    let long = ExactFraction::of_binary((1, 200), workspace).unwrap();
    let time = Time::of(&long).unwrap();
    assert!(time.has_a_rate_beyond(5, 5) && !time.has_a_rate_beyond(6, 5));
  }
}
