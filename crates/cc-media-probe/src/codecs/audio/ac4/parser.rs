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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.5 to E.12, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to
//! E.4b: the AC-4 specific box `dac4`, whose decoder specific information fills it to its end. The parser keeps the
//! header's fields, what the presentations that a decoder may select agree on, and the byte where it stopped reading
//! the box, through which the details' builder reads it again for its lists (the maintainer's choices at plan Phase
//! 4, task 5, part 5d). The box is read from its first byte in either mode, and must end with its fields: a packet
//! whose box holds more keeps no field, as the AC-3 and MLP specific boxes (the maintainer's choice at the third
//! review of plan Phase 4, task 5, part 5b).

use super::constants::CHARGE;
use super::summary::{Summarizing, Summary};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::ac4::Ac4Values;

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// The AC-4 specific box after its header (TS 103 190-2 section E.5).
  ConfigurationBox,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ac4Header {
  /// The header's fields, which the details keep.
  pub(super) values: Ac4Values,
  /// What the presentations agree on, what the map warns of, and the records begun.
  pub(super) summary: Summary,
  /// The bytes of the box from its first through the byte where the parser stopped reading, which the details' builder
  /// reads again: the same whatever the deliveries were.
  pub(super) end: usize,
  /// Whether the decoder specific information was read whole.
  pub(super) read: bool,
  /// In packet mode, where the box's end is checked: after its fields. A stream releases what it read.
  resume: usize,
}

impl Ac4Header {
  /// The decoder specific information, from the box's first byte. A call keeps the header's fields and the summary of
  /// the records that it read, each call reading them again.
  fn configuration(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    self.values = Ac4Values::default();
    self.summary = Summary::default();
    let mut sink = Summarizing::new(&mut self.values, &mut self.summary);
    let result = super::syntax::information(record, &mut sink);
    sink.settle();
    self.end = record.position();
    result?;
    self.read = true;
    self.resume = record.resume_offset();
    Ok(())
  }
}

impl Fields for Ac4Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.values != Ac4Values::default()
  }

  fn needs_prefix(&self) -> bool {
    !self.read
  }

  fn packet_offset(&self) -> Option<usize> {
    self.read.then_some(self.resume)
  }

  /// The information read whole needs only the bytes' length: whether the box ends after it.
  fn needs_only_length(&self, _available: usize) -> bool {
    self.read
  }

  /// A packet whose fields show that it does not hold the box exactly keeps no field, whatever the deliveries and the
  /// work allowed (the maintainer's choice at the third review of plan Phase 4, task 5, part 5b).
  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match format {
      Format::ConfigurationBox => self.configuration(record),
    };
    record.settle_packet(result, self, Self::default())
  }

  /// The box's end, which its fields must reach: a box read whole keeps no place, whatever its framing.
  fn suffix(&mut self, _: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = record.exact_end();
    if result.is_ok() {
      self.resume = 0;
    }
    record.settle_packet(result, self, Self::default())
  }
}
