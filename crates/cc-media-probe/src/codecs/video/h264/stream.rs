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

//! ITU-T H.264, Annex B and section 7.4.1: the walk over a byte stream's NAL units to the first coded slice after its
//! first sequence parameter set. Each unit follows a start code prefix, `0x000001`, and ends before the next
//! byte-aligned `0x000000` or `0x000001`, or at the end of its packet or stream, less the zero bytes after it, and only
//! zero bytes follow it before the next start code; no unit holds `0x000002`, nor `0x000003` before a byte above
//! `0x03` (sections 7.4.1, B.1.1 and B.2), the rules of detection's runs too. A parameter set is held until its end
//! shows, its scan kept between calls so that no byte is examined twice, nor counted against a later call's allowance,
//! then read, its own bytes checked as its payload is read; a set within which `0x000002`, or `0x000003` before a
//! byte above `0x03`, shows keeps the fields before it and is malformed there, as soon as the scan meets it. Every
//! other unit is passed over as the search for the next start code examines it, a stream releasing what it passed. A
//! packet, an AVI chunk, holds zero bytes alone before its first start code, and one whose first coded slice comes
//! before any sequence parameter set holds no header, so that a later packet is read; a stream, which a transport or
//! program stream may begin anywhere, passes such slices over and counts them (the maintainer's choice at plan Phase 4,
//! task 8). The end of the data within a parameter set cuts it, in a packet as in a stream, and the set keeps the
//! fields that its bytes hold, since running out of bytes is never malformed; an end before the first coded slice keeps
//! the sets read and the slices counted, whether a set or another unit came last, and the next packet's walk starts
//! afresh (the review of revision 216 of plan Phase 4, task 8).

use super::constants::{
  EMULATION_PREVENTION, FORBIDDEN_AFTER_ZEROS, LARGEST_ESCAPED_BYTE, PREFIX_ONE, PREFIX_ZEROS, UNIT_END_ZEROS,
};
use super::parser::{H264Header, Stage};
use super::rbsp::{Ending, Halt};
use super::unit::{Kind, header};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::h264::Chroma;

impl H264Header {
  /// The walk from its place to the first coded slice after a sequence parameter set.
  pub(super) fn stream_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match self.stage {
        Stage::Between => self.search(record)?,
        Stage::Header => self.stream_unit(record)?,
        Stage::Holding => self.hold(record)?,
        _ => return Ok(()),
      }
    }
  }

  /// The search for the next start code prefix, passing over what comes before it: the rest of a unit and the zero
  /// bytes after it, held to their rules once the walk met its first start code, since a stream may begin anywhere.
  fn search(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let packet = !record.is_stream();
    loop {
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record);
      };
      if self.zeros >= PREFIX_ZEROS && byte == PREFIX_ONE {
        (self.zeros, self.escaped, self.started, self.stage) = (0, false, true, Stage::Header);
        self.resume = record.resume_offset();
        return Ok(());
      }
      let forbidden = if self.started {
        // No unit holds 0x000002, nor 0x000003 before a byte above 0x03, and after 0x000000, which ends a unit, only
        // trailing_zero_8bits come before the next start code (sections 7.4.1, B.1.1 and B.2).
        (self.zeros >= PREFIX_ZEROS && byte == FORBIDDEN_AFTER_ZEROS)
          || (self.zeros >= UNIT_END_ZEROS && byte != 0)
          || (self.escaped && byte > LARGEST_ESCAPED_BYTE)
      } else {
        // leading_zero_8bits alone may come before a packet's first start code (section B.1.1).
        packet && byte != 0
      };
      if forbidden {
        return Err(Stop::Malformed);
      }
      self.escaped = self.zeros >= PREFIX_ZEROS && byte == EMULATION_PREVENTION;
      self.zeros = if byte == 0 {
        self.zeros.saturating_add(1).min(UNIT_END_ZEROS)
      } else {
        0
      };
    }
  }

  /// The end of the bytes that a call was given before the walk found what it seeks: a wait for more, or, at the end
  /// of the packet or the stream, a wait for bytes that cannot come where the walk established fields, the sets read
  /// or the slices counted, which the end keeps as it keeps a set that it cut, and no header otherwise (the review of
  /// revision 216 of plan Phase 4, task 8). The walk of length-prefixed NAL units shares it (R36).
  pub(super) fn exhausted(&mut self, record: &Record<'_>) -> Result<(), Stop> {
    self.resume = record.resume_offset();
    if record.has_more()? {
      return Err(Stop::Resume(None));
    }
    let position = record.position();
    if record.is_stream() {
      // A stream's end states no total: no byte comes after it.
      if self.has_fields() {
        Err(Stop::Resume(None))
      } else {
        Err(Stop::Absent)
      }
    } else if position == 0 || self.has_fields() {
      // An empty packet holds no unit to read, as an empty packet of another codec holds no field.
      Err(Stop::Short(position.saturating_add(1)))
    } else {
      Err(Stop::Absent)
    }
  }

  /// The NAL unit header after a start code, which decides whether the unit is held, ends the walk or is passed over.
  fn stream_unit(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let boundary = record.reader.clone();
    let Ok(first) = record.reader.byte() else {
      return self.exhausted(record);
    };
    let unit_header = header(first).map_err(|_| Stop::Malformed)?;
    match unit_header.kind {
      Kind::SequenceParameterSet | Kind::PictureParameterSet => {
        record.reader = boundary;
        self.resume = record.resume_offset();
        (self.stage, self.remaining, self.zeros, self.unit_end) = (Stage::Holding, 0, 0, 0);
        self.escaped = false;
      }
      Kind::FirstSlice if self.sets.sequence_count > 0 || self.sets.omitted_sequences > 0 => self.end(Stage::Done),
      Kind::FirstSlice if !record.is_stream() => return Err(Stop::Absent),
      Kind::FirstSlice => {
        self.slices = self.slices.saturating_add(1);
        self.stage = Stage::Between;
      }
      Kind::Other => self.stage = Stage::Between,
    }
    Ok(())
  }

  /// A parameter set held from its header byte, scanned for its end from where the last call stopped, and read once
  /// its end shows: a set within which `0x000002`, or `0x000003` before a byte above `0x03`, shows keeps the fields
  /// that its bytes before them hold, and is malformed.
  fn hold(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let boundary = record.reader.clone();
    let start = record.position();
    let scanned = self.remaining;
    record.skip(scanned)?;
    let (mut zeros, mut escaped) = (self.zeros, self.escaped);
    while let Ok(byte) = record.reader.byte() {
      let offset = record.position().saturating_sub(start);
      // 0x000000 or 0x000001 ends the unit (section B.2), and no unit holds 0x000002, nor 0x000003 before a byte above
      // 0x03 (section 7.4.1), either of which leaves the set malformed after the fields that its bytes before it hold.
      let ends = zeros >= PREFIX_ZEROS && byte <= FORBIDDEN_AFTER_ZEROS;
      if ends || (escaped && byte > LARGEST_ESCAPED_BYTE) {
        let ending = if ends && byte < FORBIDDEN_AFTER_ZEROS {
          Ending::Whole
        } else {
          Ending::Spoiled
        };
        let unit = boundary.clone().take(self.unit_end).map_err(Stop::from)?;
        self
          .keep(unit, unit_kind(unit), ending, Chroma::default())
          .map_err(|_| Stop::Malformed)?;
        let (zeros, stage) = if byte == PREFIX_ONE {
          (0, Stage::Header)
        } else {
          (UNIT_END_ZEROS, Stage::Between)
        };
        self.leave_unit(zeros, stage);
        self.resume = record.resume_offset();
        return Ok(());
      }
      escaped = zeros >= PREFIX_ZEROS && byte == EMULATION_PREVENTION;
      if byte == 0 {
        zeros = zeros.saturating_add(1).min(PREFIX_ZEROS);
      } else {
        zeros = 0;
        self.unit_end = offset;
      }
    }
    // The scan's place, the same whatever the deliveries were.
    (self.remaining, self.zeros, self.escaped) = (record.position().saturating_sub(start), zeros, escaped);
    if record.has_more().unwrap_or(true) {
      // The end has not shown: the next call scans on from here, the bytes scanned held unexamined.
      let total = record.position().saturating_add(1);
      return Err(record.wait_after_skip(boundary, scanned, total));
    }
    // The end of the data may have cut the unit, as it would cut a stream at the same byte: a set whose bytes end
    // within a field keeps the fields before it, and the walk ends as at the end of any other unit.
    let unit = boundary.clone().take(self.unit_end).map_err(Stop::from)?;
    if self.keep(unit, unit_kind(unit), Ending::Cut, Chroma::default()) == Err(Halt::Malformed) {
      return Err(Stop::Malformed);
    }
    self.leave_unit(0, Stage::Between);
    self.exhausted(record)
  }

  /// Leaves a held unit for `stage`, with `zeros` scanned after it, keeping no place of its scan, so that what the walk
  /// established is the same whatever the deliveries were.
  fn leave_unit(&mut self, zeros: u8, stage: Stage) {
    (self.stage, self.remaining, self.unit_end, self.zeros, self.escaped) = (stage, 0, 0, zeros, false);
  }
}

/// The kind of a held unit, whose header the walk read.
fn unit_kind(unit: &[u8]) -> Kind {
  unit
    .first()
    .and_then(|&byte| header(byte).ok())
    .map_or(Kind::Other, |unit_header| unit_header.kind)
}
