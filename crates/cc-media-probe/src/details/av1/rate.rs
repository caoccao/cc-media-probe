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

//! The frame rate that an AV1 sequence header's timing information states (AV1 Bitstream & Decoding Process
//! Specification, sections 5.5.3 and 6.4.3; field guide section 5.2): `time_scale` ÷ (`num_units_in_display_tick` ×
//! (`num_ticks_per_picture_minus_1` + 1)) where `equal_picture_interval` is set, in lowest terms. The mapping gives it
//! as a rational within the exact range, and the details keep it as an exact value beyond it (R24), so the reader and
//! the rules of the details compute it alike.

use super::Av1Values;
use crate::utilities::greatest_common_divisor;

/// What the timing information states of the frame rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Timing {
  /// No constant rate: no timing information, a picture interval that is not equal, or a field not read.
  Unstated,
  /// A display tick or a time scale of 0, whatever the picture interval, or an equal picture interval of
  /// `(1 << 32) - 1` ticks, which section 6.4.3 does not allow.
  Forbidden,
  /// The rate in lowest terms.
  Rate {
    /// The numerator, from `time_scale`.
    numerator: u64,
    /// The denominator, from the display tick and the ticks between pictures.
    denominator: u64,
  },
}

/// The frame rate that `values` state: a forbidden value, as soon as it is read, before whether the picture interval
/// is equal (the review of revision 202 of plan Phase 4, task 6, part 6b).
pub(crate) fn timing(values: &Av1Values) -> Timing {
  let zero = [values.number_of_units_in_display_tick, values.time_scale].contains(&Some(0));
  let endless =
    values.equal_picture_interval == Some(true) && values.number_of_ticks_per_picture_minus_one == Some(u32::MAX);
  if zero || endless {
    return Timing::Forbidden;
  }
  let (Some(true), Some(units), Some(scale), Some(ticks)) = (
    values.equal_picture_interval,
    values.number_of_units_in_display_tick,
    values.time_scale,
    values.number_of_ticks_per_picture_minus_one,
  ) else {
    return Timing::Unstated;
  };
  let numerator = u64::from(scale);
  let denominator = u64::from(units).saturating_mul(u64::from(ticks).saturating_add(1));
  let divisor = greatest_common_divisor(numerator, denominator).max(1);
  Timing::Rate {
    numerator: numerator.checked_div(divisor).unwrap_or(numerator),
    denominator: denominator.checked_div(divisor).unwrap_or(denominator),
  }
}
