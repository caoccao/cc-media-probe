/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! AV1 Bitstream & Decoding Process Specification, sections 5.2, 5.3, 6.2 and 7.5, and the AV1 ISO binding, sections
//! 2.3.4 and 2.4: the walk over a temporal unit's OBUs, or over a configuration record's first OBU. Each OBU opens with
//! its header and, where `obu_has_size_field` is set, its `obu_size`; an OBU that does not hold the sequence header is
//! passed over by its size without being examined, and in a stream piece by piece, the rest carried in the
//! continuation, so that the stream holds none of it (plan section 7.4, "Bound on repeated work"). Either mode waits at
//! the start of an OBU whose header a delivery cut, a stream releasing the bytes before it, so that the next call reads
//! that header from its first byte with what the allowance then leaves; a call whose allowance cut its bytes, and which
//! passed an OBU over, stops at the next OBU's start, as DTS's walk does.
//!
//! An OBU that runs past a record's known end, a packet's or that of a stream that ended, is malformed at its
//! `obu_size`, before its bytes are passed over; so is a configuration record's first OBU, which the walk reads through
//! its `obu_size` whatever its type, before it ends. A packet's known end that cuts an OBU's header leaves the packet
//! without a sequence header, as a frame before it does, and a stream's that cuts it leaves the stream cut short, so
//! that a packet keeps what the stream cut at the same byte keeps (plan section 7.4, "Outcome").

use super::parser::{Av1Header, Format, Stage};
use super::unit::{Kind, UnitHeader};
use crate::codecs::reading::{Record, Stop};
use crate::utilities::BitRemainder;

impl Av1Header {
  /// The OBUs from the walk's place, to a temporal unit's first sequence header, or to a record's first OBU.
  pub(super) fn walk(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let mut passed = false;
    loop {
      match self.stage {
        Stage::Passing => {
          if record.beyond(record.position().saturating_add(self.remaining)) {
            return Err(Stop::Malformed);
          }
          let before = record.position();
          match record.skip_suffix(&mut self.remaining) {
            Err(Stop::Short(total)) => return Err(Stop::Resume(Some(total))),
            skipped => skipped?,
          }
          passed = passed || record.position() > before;
          self.resume = record.resume_offset();
          self.stage = Stage::Between;
        }
        Stage::Between => {
          if !record.has_more()? {
            return match format {
              // An empty packet holds no OBU to read, as an empty packet of another codec holds no field.
              Format::TemporalUnits if record.position() == 0 && !record.is_stream() => Err(Stop::Short(1)),
              // A temporal unit that ends without a sequence header holds none.
              Format::TemporalUnits => Err(Stop::Absent),
              // A record whose `configOBUs` are empty gives its fixed fields alone.
              Format::ConfigurationRecord => {
                self.finish();
                Ok(())
              }
            };
          }
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          self.unit(format, record)?;
        }
        Stage::Start | Stage::Done | Stage::Stopped => return Ok(()),
      }
    }
  }

  /// The OBU at the walk's place: the sequence header, read; an OBU to pass over, whose payload the walk passes next;
  /// or one that ends the search.
  fn unit(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let boundary = record.reader.clone();
    let mut unit = UnitHeader::default();
    let stream = record.is_stream();
    let result = record.bits(BitRemainder::default(), |bits| {
      unit.first(bits)?;
      match (format, unit.kind(), unit.sized) {
        // The low-overhead format and `configOBUs` give every OBU its size (section 5.2; binding 2.3.4).
        (Format::TemporalUnits, _, false) if stream => Err(Stop::Malformed),
        (Format::ConfigurationRecord, _, false) => Err(Stop::Malformed),
        // A packet's frame before any sequence header, or an OBU that fills the packet's rest, leaves the packet without
        // one (section 7.5; binding 2.4).
        (Format::TemporalUnits, Kind::Frame, _) | (Format::TemporalUnits, Kind::Other, false) if !stream => {
          Err(Stop::Absent)
        }
        _ => unit.rest(bits),
      }
    });
    match result {
      Err(Stop::Short(total)) => {
        if format == Format::TemporalUnits && !stream && record.beyond(total) {
          return Err(Stop::Absent);
        }
        return Err(record.wait_at(boundary, total));
      }
      other => other?,
    }
    match (format, unit.kind()) {
      // A record whose first OBU is not its sequence header holds none, the OBU within the record (binding 2.3.4).
      (Format::ConfigurationRecord, Kind::Other | Kind::Frame) => {
        unit.hold_payload(record, boundary)?;
        self.finish();
        Ok(())
      }
      (_, Kind::SequenceHeader) => self.sequence(&unit, record, boundary),
      _ => self.pass(&unit, record),
    }
  }

  /// The payload of an OBU that the walk passes over, which must fit the record's known end.
  fn pass(&mut self, unit: &UnitHeader, record: &Record<'_>) -> Result<(), Stop> {
    let size = unit.payload().unwrap_or_default();
    if record.beyond(record.position().saturating_add(size)) {
      return Err(Stop::Malformed);
    }
    self.remaining = size;
    self.resume = record.resume_offset();
    self.stage = Stage::Passing;
    Ok(())
  }
}
