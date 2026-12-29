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

//! What a report that is read says of its size, its duration and its bit rate (JSON guide sections 5.5 and 8): the last
//! two follow from the stored duration, the scale and the bytes of the `Segment`'s data, and an exact value names what
//! it follows from, so that each is computed again here (the reviews of plan revisions 307 and 308).

use super::MatroskaDetails;
use super::duration::{rate_of_bytes, seconds_of_ticks};
use crate::completeness::TimingStatus;
use crate::constants::{
  BIT_RATE_FIELD, BITS_PER_BYTE, DURATION_FIELD, DURATION_INPUT, LENGTH_INPUT, SCALE_INPUT, SEGMENT_INPUT, SIZE_FIELD,
};
use crate::details::{ExactInput, ExactValue, SharedDetails};
use crate::form::canonical;
use crate::input::{Budget, NoOptionalMemory, Workspace};
use crate::model::FloatingPointWidth;
use crate::utilities::ExactFraction;
use crate::{Limits, MediaReport, Rational};

/// What the timing of a report says of the bytes of the first segment's data, which give its bit rate.
pub(super) enum SegmentSize {
  /// The bytes that give the rate.
  Stated(u64),
  /// No rate, though a segment whose end is known has one over that duration.
  Missing,
  /// Nothing that a rate would follow from.
  Open,
}

impl MatroskaDetails {
  /// The exact value of the whole report's `field`, which has one at most (`check_exact_fields`).
  pub(super) fn exact(&self, field: &str) -> Option<&ExactValue> {
    let mut values = self.exact_values().iter();
    values.find(|value| value.owner().is_none() && value.field() == field)
  }

  /// The length of the input, where the report has it in either form.
  pub(super) fn input_length(&self, report: &MediaReport) -> Option<u64> {
    let exact = || canonical(self.exact(SIZE_FIELD)?.numerator());
    report.size().or_else(exact)
  }

  /// An exact size is the length that it names.
  pub(super) fn has_its_size(&self) -> bool {
    self.exact(SIZE_FIELD).is_none_or(|size| {
      let length = size.numerator();
      canonical::<u64>(length).is_some() && comes_from(size, &[(LENGTH_INPUT, length)])
    })
  }

  /// What the timing says of the segment's size, or nothing where it is not that of the details: the duration in
  /// seconds is that of the stored ticks, the bit rate is that of the segment's bytes over it, and the timing is
  /// established where the ticks give a duration.
  pub(super) fn segment_size(&self, report: &MediaReport) -> Option<SegmentSize> {
    let timing = report.completeness().timing();
    let (exact_duration, exact_rate) = (self.exact(DURATION_FIELD), self.exact(BIT_RATE_FIELD));
    let has_duration = report.duration().is_some() || exact_duration.is_some();
    let has_none = !has_duration && report.bit_rate().is_none() && exact_rate.is_none();
    let open_where = |agrees: bool| agrees.then_some(SegmentSize::Open);
    let Some(stored) = self.stored_duration() else {
      return open_where(has_none && !matches!(timing, TimingStatus::Established | TimingStatus::NotApplicable));
    };
    let gives_no_time =
      || open_where(has_none && matches!(timing, TimingStatus::CutShort | TimingStatus::Unrecognized(_)));
    // Without a scale that a segment can have, ticks of no width give a time (the review of plan revision 313).
    let Some(scale) = self.timestamp_scale().filter(|scale| *scale.value() > 0) else {
      return gives_no_time();
    };
    if matches!(stored.width(), FloatingPointWidth::Unrecognized(_)) {
      return Some(SegmentSize::Open);
    }
    let Some(ticks) = stored.binary_parts().filter(|(ticks, _)| *ticks > 0) else {
      return gives_no_time();
    };
    let is_settled = match timing {
      TimingStatus::Established => has_duration,
      TimingStatus::CutShort | TimingStatus::Unrecognized(_) => true,
      _ => false,
    };
    let (mut budget, mut room) = (Budget::new(&Limits::new()), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    let Some(seconds) = seconds_of_ticks(ticks, *scale.value(), workspace).ok().flatten() else {
      return open_where(has_none && is_settled);
    };
    let inputs = [
      (DURATION_INPUT, stored.bits().to_string()),
      (SCALE_INPUT, scale.value().to_string()),
    ];
    let [ticks, scale] = inputs.each_ref().map(|(name, value)| (*name, value.as_str()));
    let is_of_the_ticks = report
      .duration()
      .is_none_or(|duration| Some(duration.as_rational()) == Rational::of_fraction(&seconds))
      && exact_duration.is_none_or(|value| comes_from(value, &[ticks, scale]) && states(value, &seconds, workspace));
    let mut segment = |value: &ExactValue| {
      let given = value.inputs().iter().find(|input| input.name() == SEGMENT_INPUT);
      let bytes = canonical(given.map(ExactInput::value)?)?;
      let rate = rate_of_bytes(&seconds, bytes, workspace).ok()??;
      let own = [ticks, scale, (SEGMENT_INPUT, given?.value())];
      (comes_from(value, &own) && states(value, &rate, workspace)).then_some(bytes)
    };
    if !is_settled || !is_of_the_ticks {
      return None;
    }
    if let Some(exact) = exact_rate {
      return segment(exact).map(SegmentSize::Stated);
    }
    if let Some(rate) = report.bit_rate() {
      return bytes_at(rate, &seconds, workspace).map(SegmentSize::Stated);
    }
    // No time has a rate, and a storage limit that keeps one from the report cuts the timing short.
    let has_a_rate = timing == &TimingStatus::Established && seconds.numerator().to_u128() != Some(0);
    Some(if has_a_rate {
      SegmentSize::Missing
    } else {
      SegmentSize::Open
    })
  }
}

/// Whether `value` names each of `inputs`, by its name and its number, and nothing else.
fn comes_from(value: &ExactValue, inputs: &[(&str, &str)]) -> bool {
  let given = value.inputs();
  given.len() == inputs.len()
    && inputs
      .iter()
      .all(|input| given.iter().any(|given| (given.name(), given.value()) == *input))
}

/// Whether `value` is `fraction`.
fn states(value: &ExactValue, fraction: &ExactFraction, workspace: &mut Workspace<'_>) -> bool {
  fraction.texts(workspace).is_ok_and(|(numerator, denominator)| {
    value.numerator() == numerator && value.denominator() == Some(denominator.as_str())
  })
}

/// The bytes that give `rate` bits a second over `seconds`, where they are a whole number of them.
fn bytes_at(rate: Rational, seconds: &ExactFraction, workspace: &mut Workspace<'_>) -> Option<u64> {
  let numerator = u128::from(u64::try_from(rate.numerator()).ok()?);
  let denominator = u128::from(rate.denominator()).saturating_mul(BITS_PER_BYTE);
  let speed = ExactFraction::of_parts(false, numerator, denominator, workspace).ok()??;
  let bytes = speed.product(seconds, workspace).ok()??;
  let whole = bytes
    .numerator()
    .to_u128()
    .filter(|_| bytes.denominator().to_u128() == Some(1))?;
  u64::try_from(whole).ok()
}
