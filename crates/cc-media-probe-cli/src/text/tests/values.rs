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

//! The values that the tool writes in its own form (`docs/design/cli.md` section 8.1): a duration rounded to the
//! nearest millisecond and a bit rate to the nearest whole bit per second, each with ties away from zero, hours that
//! grow past two digits, and a label of 13 characters or more followed by one space.

use cc_media_probe::{Rational, Seconds};
use serde_json::json;

use crate::text::lines::labeled;
use crate::text::values::{bit_rate, duration};

/// The seconds of `numerator ÷ denominator`.
fn seconds(numerator: i64, denominator: u64) -> Seconds {
  serde_json::from_value(json!({ "numerator": numerator, "denominator": denominator })).unwrap()
}

#[test]
fn a_duration_is_rounded_to_the_millisecond_with_ties_away_from_zero() {
  let cases = [
    (seconds(0, 1), "00:00:00.000"),
    (seconds(1, 3), "00:00:00.333"),
    (seconds(2, 3), "00:00:00.667"),
    (seconds(1, 2000), "00:00:00.001"),
    (seconds(1, 2001), "00:00:00.000"),
    (seconds(-1, 2000), "-00:00:00.001"),
    (seconds(5399, 1), "01:29:59.000"),
    (seconds(360_000, 1), "100:00:00.000"),
    (seconds(359_999_999, 1000), "99:59:59.999"),
    (seconds(1_799_999_999, 5000), "100:00:00.000"),
    (seconds(3_599_999_999_999, 1_000_000), "1000:00:00.000"),
  ];
  for (value, expected) in cases {
    assert_eq!(duration(value), expected, "{value:?}");
  }
}

#[test]
fn a_bit_rate_is_rounded_to_the_whole_bit_with_ties_away_from_zero() {
  let cases = [
    ((1, 2), "1 bit/s"),
    ((3, 2), "2 bit/s"),
    ((5, 4), "1 bit/s"),
    ((-3, 2), "-2 bit/s"),
    ((7, 1), "7 bit/s"),
  ];
  for ((numerator, denominator), expected) in cases {
    assert_eq!(bit_rate(Rational::new(numerator, denominator).unwrap()), expected);
  }
}

#[test]
fn a_label_is_padded_to_13_characters_or_followed_by_one_space() {
  assert_eq!(labeled("bytes needed", "8"), "  bytes needed 8");
  assert_eq!(
    labeled("stream 1234567", "video: H.264"),
    "  stream 1234567 video: H.264"
  );
  assert_eq!(labeled("size", "48 bytes"), "  size         48 bytes");
}
