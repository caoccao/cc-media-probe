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

//! AC-3 syncframe sizes and rates (ETSI TS 102 366, tables 4.1 and 4.13, annex F table F.4.1).

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
use super::constants::WORD_BYTES;
use super::constants::{AC3_FRAME_WORDS, AC3_ODD_RATE};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::{HALF_RATE_BSID, LARGEST_AC3_BSID, NOMINAL_KILOBITS, RATE_DIVISORS, SAMPLE_RATES};

/// The 16-bit words of an AC-3 syncframe of the sample rate code `rate` and the frame size code `code` (table 4.13);
/// none for the reserved rate or a code past the table.
pub(crate) fn frame_words(rate: u32, code: u32) -> Option<u32> {
  let row = usize::try_from(code.checked_shr(1)?).ok()?;
  let column = usize::try_from(rate).ok()?;
  let odd = u32::from(rate == AC3_ODD_RATE) & code;
  AC3_FRAME_WORDS.get(row)?.get(column)?.checked_add(odd)
}

/// The bytes of an AC-3 syncframe of `rate` and `code` (table 4.13).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) fn frame_bytes(rate: u32, code: u32) -> Option<u32> {
  frame_words(rate, code)?.checked_mul(u32::try_from(WORD_BYTES).ok()?)
}

/// The nominal bit rate in kilobits per second of a row of table 4.13, half a `frmsizecod`, or of a `bit_rate_code`
/// (table F.4.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) fn nominal_kilobits(row: u32) -> Option<u32> {
  NOMINAL_KILOBITS.get(usize::try_from(row).ok()?).copied()
}

/// The sample rate in hertz of `fscod` `rate` in a syncframe of `bsid`: table 4.1, halved for `bsid` 9 and quartered
/// for 10 (`ietf-draft-cellar-codec` sections 3.4.12 and 3.4.13); none for the reserved rate or another `bsid` above 8.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) fn sample_rate(rate: u32, bsid: u32) -> Option<u32> {
  let hertz = *SAMPLE_RATES.get(usize::try_from(rate).ok()?)?;
  if bsid < HALF_RATE_BSID {
    return Some(hertz);
  }
  if bsid > LARGEST_AC3_BSID {
    return None;
  }
  let divisor = RATE_DIVISORS.get(usize::try_from(bsid.checked_sub(HALF_RATE_BSID)?).ok()?)?;
  hertz.checked_div(*divisor)
}

#[cfg(test)]
mod tests {
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  use super::frame_bytes;
  use super::frame_words;
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  use super::{nominal_kilobits, sample_rate};

  #[test]
  fn sizes_a_syncframe_from_its_rate_and_code() {
    assert_eq!(frame_words(0, 0), Some(64));
    assert_eq!(frame_words(1, 1), Some(70));
    assert_eq!(frame_words(2, 37), Some(1920));
    assert_eq!(frame_words(3, 0), None);
    assert_eq!(frame_words(0, 38), None);
    #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
    assert_eq!(frame_bytes(0, 18), Some(640));
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  #[test]
  fn rates_follow_the_bit_stream_identification() {
    assert_eq!(sample_rate(0, 8), Some(48_000));
    assert_eq!(sample_rate(1, 9), Some(22_050));
    assert_eq!(sample_rate(2, 10), Some(8_000));
    assert_eq!(sample_rate(0, 11), None);
    assert_eq!(sample_rate(3, 8), None);
    assert_eq!(nominal_kilobits(18), Some(640));
    assert_eq!(nominal_kilobits(19), None);
  }
}
