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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.10.1 and E.11.1: the fields of `ac4_presentation_v1_dsi()` that the
//! details do not keep and whose widths vary, all read before the indicators: the EMDF substreams, `filter_data`,
//! `skip_data`, and each substream's `substream_bitrate_indicator` and `n_dmx_objects_minus1`. The indicators follow
//! where the fields end before the presentation's last byte, so where no values of these fields end them there, a
//! presentation read whole holds the indicators (the second review of plan Phase 4, task 5, part 5d).

use super::constants::{
  ADDITIONAL_EMDF_SUBSTREAMS_BITS, BIT_RATE_INDICATOR_BITS, DOWNMIX_OBJECTS_BITS, EMDF_SUBSTREAM_BITS,
  FILTER_BYTES_BITS, SKIP_BYTES_BITS,
};
use super::least::largest;

/// How a presentation states its EMDF substreams, whose count the details do not keep.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Emdf {
  /// None that the walk reached.
  #[default]
  Absent,
  /// `n_add_emdf_substreams` of a presentation of EMDF substreams alone, which it always reads.
  Counted,
  /// `b_add_emdf_substreams`, which states `n_add_emdf_substreams` where it is set.
  Flagged,
}

/// The fields of a presentation that the details do not keep and whose widths vary.
#[derive(Default)]
pub(super) struct Unkept {
  /// The most whole bytes that `filter_data` and `skip_data` pass over.
  bytes: u64,
  /// The substreams, each of which a set `b_substream_bitrate_indicator` gives 5 bits more.
  pub(super) indicators: u64,
  /// The substreams coded with A-JOC, each of which a clear `b_static_dmx` gives 4 bits more.
  pub(super) downmixes: u64,
  pub(super) emdf: Emdf,
}

impl Unkept {
  /// The bytes that a count of `width` bits passes over at most: `n_filter_bytes` or `n_skip_bytes`.
  fn pass(&mut self, width: u32) {
    self.bytes = self.bytes.saturating_add(u64::from(largest(width)));
  }

  /// The `filter_data` of a set `b_presentation_filter`.
  pub(super) fn filter(&mut self) {
    self.pass(FILTER_BYTES_BITS);
  }

  /// The `skip_data` of a `presentation_config_v1` above 6 but 31.
  pub(super) fn skip(&mut self) {
    self.pass(SKIP_BYTES_BITS);
  }

  /// Whether these fields can end the fields at `limit`, the presentation's last bit, so that no indicator follows:
  /// with none of them, the fields end `unaligned` bits from the first, then `after` bits after a byte alignment, and a
  /// last byte alignment ends them.
  pub(super) fn end_at(&self, unaligned: u64, after: u64, limit: u64) -> bool {
    let byte = u64::from(u8::BITS);
    // The last alignment ends the fields at `limit` where the first ends them at the last byte boundary that leaves
    // `after` bits before it, which the fields before the first reach from the byte before that boundary on.
    let Some(room) = limit.checked_sub(after) else {
      return false;
    };
    let boundary = room.checked_div(byte).unwrap_or_default().saturating_mul(byte);
    let Some(high) = boundary.checked_sub(unaligned) else {
      return false;
    };
    let low = boundary
      .saturating_add(1)
      .saturating_sub(byte)
      .saturating_sub(unaligned);
    self.adds(low, high)
  }

  /// Whether the bits that these fields add can come to `low..=high`, a span of a byte at most.
  fn adds(&self, low: u64, high: u64) -> bool {
    // Each whole byte moves the sum by a byte, so that a sum of the other fields reaches the span with them where it
    // does not pass its high end and the bytes can bring it to its low end.
    let low = low.saturating_sub(self.bytes.saturating_mul(u64::from(u8::BITS)));
    let downmix = u64::from(DOWNMIX_OBJECTS_BITS);
    let indicator = u64::from(BIT_RATE_INDICATOR_BITS);
    self.emdf_widths().any(|emdf| {
      let Some(high) = high.checked_sub(emdf) else {
        return false;
      };
      let low = low.saturating_sub(emdf);
      (0..=self.downmixes)
        .map(|count| count.saturating_mul(downmix))
        .take_while(|bits| *bits <= high)
        .any(|bits| {
          // The fewest indicators that bring the sum to the span, which must not pass its high end.
          let count = low.saturating_sub(bits).div_ceil(indicator);
          count <= self.indicators && count.saturating_mul(indicator) <= high.saturating_sub(bits)
        })
    })
  }

  /// The bits that the EMDF substreams can take, for each count of them.
  fn emdf_widths(&self) -> impl Iterator<Item = u64> {
    let none = self.emdf != Emdf::Counted;
    let counted = self.emdf != Emdf::Absent;
    let lead = if self.emdf == Emdf::Flagged {
      u64::from(ADDITIONAL_EMDF_SUBSTREAMS_BITS)
    } else {
      0
    };
    let each = u64::from(EMDF_SUBSTREAM_BITS);
    std::iter::once(0).filter(move |_| none).chain(
      (0..=u64::from(largest(ADDITIONAL_EMDF_SUBSTREAMS_BITS)))
        .filter(move |_| counted)
        .map(move |count| lead.saturating_add(count.saturating_mul(each))),
    )
  }
}
