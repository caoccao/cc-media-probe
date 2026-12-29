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

//! Decimal text held at exactly its length: a number that the report keeps as text, which the retained data charges
//! at that length (plan section 7.5).

#[cfg(any(fuzzing, cc_media_probe_repository))]
use std::fmt::Write;

/// The digits of `value` in decimal.
pub(crate) fn decimal_length(value: u64) -> usize {
  value
    .checked_ilog10()
    .and_then(|logarithm| usize::try_from(logarithm).ok())
    .map_or(1, |logarithm| logarithm.saturating_add(1))
}

/// `value` in decimal, held at exactly its length.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) fn decimal(value: u64) -> String {
  let mut text = String::with_capacity(decimal_length(value));
  let _ = write!(text, "{value}");
  text
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[cfg(test)]
mod tests {
  use super::{decimal, decimal_length};

  #[test]
  fn writes_decimal_text_at_exactly_its_length() {
    for (value, text) in [
      (0, "0"),
      (9, "9"),
      (10, "10"),
      (255, "255"),
      (u64::MAX, "18446744073709551615"),
    ] {
      assert_eq!(decimal_length(value), text.len());
      let written = decimal(value);
      assert_eq!((written.as_str(), written.capacity()), (text, text.len()));
    }
  }
}
