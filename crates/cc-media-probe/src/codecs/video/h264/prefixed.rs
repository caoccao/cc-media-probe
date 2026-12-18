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

//! The committed description of ISO/IEC 14496-15, section 4, and ITU-T H.264, sections 7.3.1 and 7.4.1.2.3: the walk
//! over a sample's length-prefixed NAL units to the first coded slice of its primary picture, each unit behind its
//! big-endian length of the size that the record states. A parameter set is held whole and read, the first 32 of
//! each kind kept and the others counted; any other unit is passed over by its length without being examined, and in a
//! stream piece by piece, as AV1's OBUs are (plan section 7.4, "Bound on repeated work"). A length of 0, or one that
//! runs past the record's known end, is malformed where it is read, and so is a sample whose known end leaves no room
//! for a length and a header byte, and a parameter set shorter than the fewest bytes of its syntax, at its header; each
//! length is read once the call is given all of its bytes and kept, and each header byte judged before a wait for its
//! unit's bytes keeps its unit's kind, so that no wait examines or judges either again (the reviews of revisions 217
//! to 219). A sample that ends before a coded slice keeps the sets that it read, as the end of a byte stream keeps
//! them, and holds no header where it read none; a later one is read from its first byte (the review of revision 216 of
//! plan Phase 4, task 8).

use super::constants::UNIT_HEADER_BYTES;
use super::parser::{H264Header, Stage};
use super::rbsp::{Ending, Halt};
use super::record::{Entry, fewest_unit, waited};
use super::unit::{Kind, header, read_picture, read_sequence};
use crate::codecs::reading::{Record, Stop};
use crate::details::h264::Chroma;

impl H264Header {
  /// The walk from its place to the first coded slice.
  pub(super) fn prefixed_walk(&mut self, record: &mut Record<'_>, length_size: u8, chroma: Chroma) -> Result<(), Stop> {
    let mut passed = false;
    loop {
      match self.stage {
        Stage::Passing => {
          if record.beyond(record.position().saturating_add(self.remaining)) {
            return Err(Stop::Malformed);
          }
          passed = record.pass(&mut self.remaining)? || passed;
          self.resume = record.resume_offset();
          self.stage = Stage::Between;
        }
        Stage::Between => {
          // A length read and kept is the unit's, whose end a later call may show past the record.
          if self.remaining == 0 && !record.has_more()? {
            return self.exhausted(record);
          }
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          self.prefixed_unit(record, length_size, chroma)?;
        }
        _ => return Ok(()),
      }
    }
  }

  /// The unit at the walk's place: a parameter set, read; the first coded slice, which ends the walk; or another,
  /// whose payload the walk passes over next. A known end before a length and a header byte holds no unit; the length is
  /// read once the call is given all of its bytes, judged at once and kept, so that a wait for the header byte or for
  /// the unit examines it no more; a parameter set shorter than the fewest bytes of its syntax is malformed at its
  /// header, before its bytes are held; and a header byte judged before a wait for the unit's bytes keeps the unit's
  /// kind, which the next call takes without examining or judging the byte again (the reviews of revisions 217 to 219 of
  /// plan Phase 4, task 8).
  fn prefixed_unit(&mut self, record: &mut Record<'_>, length_size: u8, chroma: Chroma) -> Result<(), Stop> {
    self.resume = record.resume_offset();
    if self.remaining == 0 {
      let boundary = record.reader.clone();
      let size = usize::from(length_size);
      if record.beyond(record.position().saturating_add(size).saturating_add(UNIT_HEADER_BYTES)) {
        return Err(Stop::Malformed);
      }
      // The NAL unit's length, of `lengthSizeMinusOne` + 1 bytes
      let bytes = match record.reader.take(size) {
        Ok(bytes) => bytes,
        Err(error) => return Err(waited(record, boundary, 0, Stop::from(error))),
      };
      let length = bytes.iter().fold(0, |length: usize, &byte| {
        length.wrapping_shl(u8::BITS) | usize::from(byte)
      });
      if length == 0 || record.beyond(record.position().saturating_add(length)) {
        return Err(Stop::Malformed);
      }
      (self.remaining, self.resume) = (length, record.resume_offset());
    }
    let (start, length) = (record.reader.clone(), self.remaining);
    let end = record.position().saturating_add(length);
    if record.beyond(end) {
      return Err(Stop::Malformed);
    }
    // A parameter set shorter than the fewest bytes of its syntax is malformed at its header.
    let judge = |first: u8| {
      let kind = header(first).map_err(|_| Stop::Malformed)?.kind;
      let fewest = match kind {
        Kind::SequenceParameterSet => fewest_unit(Entry::Sequence),
        Kind::PictureParameterSet => fewest_unit(Entry::Picture),
        Kind::FirstSlice | Kind::Other => 0,
      };
      if length < fewest {
        Err(Stop::Malformed)
      } else {
        Ok(kind)
      }
    };
    let (kind, passed) = self.header_byte(record, &start, judge)?;
    match kind {
      Kind::SequenceParameterSet | Kind::PictureParameterSet => {
        // The reader stays after the header, which counts as examined once if the call waits for the rest of the unit.
        let mut held = start.clone();
        let unit = match held.take(length) {
          Ok(unit) => unit,
          Err(error) => {
            self.judged = Some(kind);
            return Err(waited(record, start, passed, Stop::from(error)));
          }
        };
        record.reader = held;
        (self.remaining, self.judged) = (0, None);
        self
          .keep(unit, kind, Ending::Whole, chroma)
          .map_err(|_| Stop::Malformed)?;
        self.resume = record.resume_offset();
        Ok(())
      }
      Kind::FirstSlice => {
        // The slice's end, which a stream's end or a packet's late length could show past the record, decides the walk
        // before it ends there (plan section 7.4, "Needs more bytes").
        if let Err(Stop::Hold(total)) = record.hold_any(end) {
          self.judged = Some(kind);
          return Err(record.hold_after_skip(start, passed, total));
        }
        self.end(Stage::Done);
        Ok(())
      }
      Kind::Other => {
        self.remaining = length.saturating_sub(1);
        self.resume = record.resume_offset();
        self.stage = Stage::Passing;
        Ok(())
      }
    }
  }

  /// Reads the parameter set of `unit`, of `kind`, whose bytes end as `ending` says, and keeps it, or counts it where
  /// the storage is full; a malformed set is kept as read and stops the walk.
  pub(super) fn keep(&mut self, unit: &[u8], kind: Kind, ending: Ending, chroma: Chroma) -> Result<(), Halt> {
    if kind == Kind::SequenceParameterSet {
      let (fields, result) = read_sequence(unit, ending);
      self.sets.keep_sequence(&fields);
      result
    } else {
      let own = self.sets.chroma;
      let (fields, result) = read_picture(unit, ending, |identifier| {
        own.of(identifier).or_else(|| chroma.of(identifier))
      });
      self.sets.keep_picture(fields);
      result
    }
  }
}
