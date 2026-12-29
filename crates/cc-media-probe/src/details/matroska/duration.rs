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

//! The seconds of a duration in segment ticks (RFC 9559 sections 5.1.2.9, 5.1.2.10 and 11.1.2) and the bit rate over
//! them, which the walk states and which reading a report holds it to.

use crate::Limit;
use crate::constants::{BITS_PER_BYTE, NANOSECONDS_PER_SECOND};
use crate::input::Workspace;
use crate::utilities::ExactFraction;

/// The bits per second of `length` bytes over `duration` seconds, or none for no time.
pub(crate) fn rate_of_bytes(
  duration: &ExactFraction,
  length: u64,
  workspace: &mut Workspace<'_>,
) -> Result<Option<ExactFraction>, Limit> {
  let Some(bits) = ExactFraction::of_parts(false, u128::from(length).saturating_mul(BITS_PER_BYTE), 1, workspace)?
  else {
    return Ok(None);
  };
  let result = bits.quotient(duration, workspace);
  bits.release(workspace);
  result
}

/// Negative exponents need at most 117 bits for the product of significand and scale. Round that product
/// once to nanoseconds, half up. For a nonnegative exponent the product is integral but may need more bits.
pub(crate) fn seconds_of_ticks(
  parts: (i64, i64),
  scale: u64,
  workspace: &mut Workspace<'_>,
) -> Result<Option<ExactFraction>, Limit> {
  let denominator = u128::from(NANOSECONDS_PER_SECOND);
  if parts.1 < 0 {
    let product = u128::from(parts.0.unsigned_abs()).saturating_mul(u128::from(scale));
    let shift = u32::try_from(parts.1.unsigned_abs()).unwrap_or(u32::MAX);
    let whole = product.checked_shr(shift).unwrap_or_default();
    let round = product.checked_shr(shift.saturating_sub(1)).unwrap_or_default() & 1;
    return ExactFraction::of_parts(false, whole.saturating_add(round), denominator, workspace);
  }
  let Some(unit) = ExactFraction::of_parts(false, u128::from(scale), denominator, workspace)? else {
    return Ok(None);
  };
  let result = ExactFraction::of_binary(parts, workspace).and_then(|ticks| {
    let result = ticks.product(&unit, workspace);
    ticks.release(workspace);
    result
  });
  unit.release(workspace);
  result
}
