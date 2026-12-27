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

//! `widen` and `narrow`, which convert between `usize` and `u64` without a cast, saturating where a value does not
//! fit, as the input layer's positions and counts need.

/// A size or a count of bytes as a position, saturated to `u64::MAX` where it does not fit.
pub(crate) fn widen(value: usize) -> u64 {
  u64::try_from(value).unwrap_or(u64::MAX)
}

/// A position or a count of bytes as a size, saturated to `usize::MAX` where it does not fit.
pub(crate) fn narrow(value: u64) -> usize {
  usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
  use super::{narrow, widen};

  #[test]
  fn converts_exactly_where_a_value_fits() {
    assert_eq!(widen(7), 7);
    assert_eq!(widen(usize::MAX), u64::try_from(usize::MAX).unwrap_or(u64::MAX));
    assert_eq!(narrow(9), 9);
    assert_eq!(narrow(u64::MAX), usize::try_from(u64::MAX).unwrap_or(usize::MAX));
  }
}
