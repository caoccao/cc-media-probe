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

//! ETSI TS 103 190-2 V1.3.1, annex E section E.6, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4a and E.4b: the
//! most bytes that a presentation of the decoder specific information can take, every count and flag at its largest,
//! and the bits that a field takes from them where it is read, past which a packet's bytes show a surplus before the
//! fields that would take them (plan section 7.4; the second and third reviews of plan Phase 4, task 5, part 5d).

use super::constants::{ADDITIONAL_PRESENTATION_BYTES_BITS, PRESENTATION_BYTES_BITS, PRESENTATION_VERSION_BITS};
use crate::details::ac4::constants::{
  ADDITIONAL_EMDF_SUBSTREAMS_BITS, BIT_RATE_INDICATOR_BITS, CONFIGURATION_BITS, CONTENT_BITS, EMDF_CONFIGURATION,
  EMDF_SUBSTREAM_BITS, LANGUAGE_TAG_LENGTH_BITS, LARGEST_PRESENTATION_BYTES, PART_ONE_PRESENTATION_VERSION_BITS,
  PART_ONE_SUBSTREAM_BITS, PRESENTATION_IDENTIFIER_BITS, SKIP_BYTES_BITS, VARIABLE_CONFIGURATION,
  VERSION_ZERO_AUDIO_BITS,
};
use crate::details::ac4::least::{largest, listed_count};

/// The most bytes of a presentation of `ac4_dsi_v1()`: `presentation_version`, `pres_bytes` of 255 with
/// `add_pres_bytes`, and the largest size that they state (TS 103 190-2 section E.6), 65,794.
pub(super) fn presentation_bytes() -> usize {
  let head = PRESENTATION_VERSION_BITS
    .saturating_add(PRESENTATION_BYTES_BITS)
    .saturating_add(ADDITIONAL_PRESENTATION_BYTES_BITS)
    .div_ceil(u8::BITS);
  usize::try_from(head.saturating_add(LARGEST_PRESENTATION_BYTES)).unwrap_or(usize::MAX)
}

/// The most bytes of `ac4_presentation_v0_dsi()` in TS 103 190-1's `ac4_dsi()` (section E.4a.1), 443: those of its
/// largest configuration, three substreams, each of its largest, where `presentation_config` 3 or 4 states them, which
/// take more than the most bytes that `n_skip_bytes` passes over, up to its byte alignment.
pub(super) fn part_one_bytes() -> usize {
  let lead = CONFIGURATION_BITS.saturating_add(1);
  let configurations = 0..=u8::try_from(largest(CONFIGURATION_BITS)).unwrap_or(u8::MAX);
  let most = configurations
    .flat_map(|configuration| [false, true].map(|single| part_one_rest(configuration, single)))
    .max()
    .unwrap_or_default();
  usize::try_from(lead.saturating_add(most).div_ceil(u8::BITS)).unwrap_or(usize::MAX)
}

/// The most bits of `ac4_presentation_v0_dsi()` in TS 103 190-1's `ac4_dsi()` after its `presentation_config` of
/// `configuration`, a single substream where `single`, up to its byte alignment: `presentation_version`, then the EMDF
/// substreams alone, or the fields of its audio with `presentation_id`, its substreams at their largest or the most
/// bytes passed over in their place, and the EMDF substreams after them (TS 103 190-1 section E.4a.1).
pub(super) fn part_one_rest(configuration: u8, single: bool) -> u32 {
  let audio = if configuration == EMDF_CONFIGURATION {
    0
  } else {
    let listed = if single {
      part_one_substream_bits()
    } else {
      let count = if configuration == VARIABLE_CONFIGURATION {
        1
      } else {
        listed_count(configuration)
      };
      let substreams = if count == 0 {
        SKIP_BYTES_BITS.saturating_add(largest(SKIP_BYTES_BITS).saturating_mul(u8::BITS))
      } else {
        part_one_substream_bits().saturating_mul(u32::from(count))
      };
      // b_hsf_ext
      substreams.saturating_add(1)
    };
    VERSION_ZERO_AUDIO_BITS
      .saturating_add(PRESENTATION_IDENTIFIER_BITS)
      .saturating_add(listed)
  };
  PART_ONE_PRESENTATION_VERSION_BITS
    .saturating_add(audio)
    .saturating_add(emdf_bits())
}

/// The most bits of `n_add_emdf_substreams` with the EMDF substreams that it counts, which a clear
/// `b_add_emdf_substreams` takes from the most (TS 103 190-1 section E.4a.1).
pub(super) fn emdf_bits() -> u32 {
  let substreams = largest(ADDITIONAL_EMDF_SUBSTREAMS_BITS).saturating_mul(EMDF_SUBSTREAM_BITS);
  ADDITIONAL_EMDF_SUBSTREAMS_BITS.saturating_add(substreams)
}

/// The most bits of `content_classifier`, `b_language_indicator` and the language tag, which a clear `b_content_type`
/// takes from the most (TS 103 190-1 section E.4b.1).
pub(super) fn content_bits() -> u32 {
  CONTENT_BITS.saturating_add(language_bits())
}

/// The most bits of `n_language_tag_bytes` with the tag, which a clear `b_language_indicator` takes from the most.
pub(super) fn language_bits() -> u32 {
  let tag = largest(LANGUAGE_TAG_LENGTH_BITS).saturating_mul(u8::BITS);
  LANGUAGE_TAG_LENGTH_BITS.saturating_add(tag)
}

/// The bits that a count of `count` in a field of `width` bits takes from the most, each record that it leaves out of
/// the largest count taking `each` bits.
pub(super) fn spare(width: u32, count: u32, each: u32) -> u32 {
  largest(width).saturating_sub(count).saturating_mul(each)
}

/// The most bits of `ac4_substream_dsi()` (TS 103 190-1 section E.4b.1), 529: its fewest, with `add_ch_base`,
/// `substream_bitrate_indicator`, `content_classifier` with `b_language_indicator`, and the longest language tag.
fn part_one_substream_bits() -> u32 {
  PART_ONE_SUBSTREAM_BITS
    .saturating_add(1)
    .saturating_add(BIT_RATE_INDICATOR_BITS)
    .saturating_add(content_bits())
}

#[cfg(test)]
mod tests {
  #[test]
  fn counts_the_largest_fields_of_each_structure() {
    assert_eq!(super::presentation_bytes(), 65_794);
    assert_eq!(super::part_one_substream_bits(), 529);
    assert_eq!(super::part_one_bytes(), 443);
    // `presentation_version`, 127 EMDF substreams and their count; a single substream of its largest; and three.
    assert_eq!(super::part_one_rest(6, false), 1917);
    assert_eq!(super::part_one_rest(0, true), 2474);
    assert_eq!(super::part_one_rest(3, false), 3533);
    assert_eq!(super::part_one_rest(7, false), 2969);
    assert_eq!(
      (super::emdf_bits(), super::content_bits(), super::language_bits()),
      (1912, 514, 510)
    );
    assert_eq!((super::spare(7, 126, 15), super::spare(6, 63, 8)), (15, 0));
  }
}
