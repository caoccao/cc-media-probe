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
//! The least end of the fields of a structure that ends where a size or a record's known end states, as the fields read
//! show it: DTS's extension substream header and audio asset descriptors (ETSI TS 102 114 V1.6.1, sections 7.5.2 and
//! 7.5.3), and AC-4's decoder specific information and its presentations (ETSI TS 103 190-2 V1.3.1, annex E sections
//! E.6 and E.10 to E.12; ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to E.4b). A field that makes more bits due
//! than that end holds with those already due is malformed where it is read, whatever bytes follow (plan section 7.4;
//! the reviews of plan Phase 4, task 5, part 5c). The most end of the fields, each later field at its largest, can
//! bound them too, where a packet holds bytes that they must reach: a field that takes fewer bits than its largest
//! takes them from the most end where it is read, and a most end short of those bytes is malformed there (the third
//! review of part 5d).

use crate::codecs::reading::Stop;

/// The least end of a structure's fields, as the fields read show it, and the end that its size states, each in bits
/// from the bits' first byte; with the most end of the fields and the bytes that a packet holds for them, which the
/// most end must reach at its byte alignment, counted from the same byte.
pub(super) struct Due {
  end: u64,
  limit: u64,
  most: u64,
  held: u64,
}

impl Due {
  /// The fields of a structure from `position`, which take `least` bits at least and end at `limit` at the latest:
  /// malformed where the limit cannot hold them. Their most end bounds no bytes held until `reach` states them.
  pub(super) fn new(position: u64, least: u32, limit: u64) -> Result<Due, Stop> {
    let mut due = Due {
      end: position,
      limit,
      most: u64::MAX,
      held: 0,
    };
    due.promise(least)?;
    Ok(due)
  }

  /// Makes `width` bits more due, malformed where the size cannot hold them with those already due.
  pub(super) fn promise(&mut self, width: u32) -> Result<(), Stop> {
    self.end = self.end.saturating_add(u64::from(width));
    if self.end > self.limit {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// The end that the size states.
  pub(super) fn limit(&self) -> u64 {
    self.limit
  }

  /// Ends the fields at `most` bits at the latest, each later field at its largest, where a packet holds `held` bits
  /// for them: malformed where the most end, at its byte alignment, falls short of them.
  pub(super) fn reach(&mut self, most: u64, held: u64) -> Result<(), Stop> {
    self.most = most;
    self.held = held;
    self.reached()
  }

  /// Takes `width` bits from the most end, which a field read takes fewer than its largest, malformed where the most
  /// end then falls short of the bits held.
  pub(super) fn forgo(&mut self, width: u32) -> Result<(), Stop> {
    self.most = self.most.saturating_sub(u64::from(width));
    self.reached()
  }

  /// Whether the most end, at its byte alignment, reaches the bits held.
  fn reached(&self) -> Result<(), Stop> {
    let byte = u64::from(u8::BITS);
    if self.held > self.most.div_ceil(byte).saturating_mul(byte) {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }
}
