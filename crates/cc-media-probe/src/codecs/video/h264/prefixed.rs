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
//! big-endian length of the size that the record states. A parameter set is held whole and read, the first 32 of each
//! kind kept and the others counted, and so is the access unit's first SEI NAL unit, whose first message is its
//! buffering-period message where it has one, once its end is held, as the slice's is, its header judged, and its bytes
//! scanned as they come, each once, its first message's fields and payload, then the bytes after it, so that a message
//! that the unit's length leaves no room for, whose syntax the bytes read leave no continuation, or after which the
//! unit's length leaves two bytes, or the stop bit's byte after an emulation prevention byte, is malformed as soon as
//! the bytes read show it, with the header's warning, however the bytes came (the reviews of revisions 226 to 229), the
//! message as far as the bytes read hold it, a buffering-period message from its identifier on, standing beside a
//! malformation, the one that its last byte shows among them, or a cut after them (the reviews of revisions 231 to
//! 233); the first slice's header is read to its `pic_parameter_set_id` byte by byte as its bytes come, each once,
//! until a bit of 1 follows it (part 8b; the review of revision 223), and is malformed as soon as the bytes read show
//! that its length leaves too few bits for the rest of those fields (the review of revision 224); any other unit is
//! passed over by its length without being examined, and in a stream piece by piece, as AV1's OBUs are (plan section
//! 7.4, "Bound on repeated work"). An access unit delimiter, or the end of a sequence or of the stream, before any unit
//! that Table 7-1 classes VCL starts the access unit again, so that an SEI NAL unit after it is its first, and after
//! the access unit's first SEI NAL unit with no such unit since is malformed, the message standing; once such a unit
//! came since the access unit began, whether or not an SEI NAL unit came before it, the delimiter or the end ends the
//! walk, once passed over whole, with its header's warning, any message standing, and so does any other unit that
//! starts an access unit, and after a unit of types 20 to 23, or after a slice of an auxiliary coded picture that
//! follows such a unit, a coded slice, a parameter set, an SEI NAL unit or a slice passed over whole, unread, among
//! them (`activation`; the maintainer's choices at the reviews of revisions 234, 235, 237 and 238; the reviews of
//! revisions 239 and 240). A unit whose header shows it misplaced, after that SEI NAL unit with no such unit since, or
//! a sequence parameter set extension that is not the next unit after a sequence parameter set, the sample's first unit
//! among them, is malformed at its header, before its body, without its header's warning, which a unit gives only once
//! it lies within the sample, so that the outcome and the warnings are the same however the bytes come and whatever its
//! length (section 7.4.1.2.3; the review of revision 240; the maintainer's choice there). A length of 0, or one that
//! runs past the record's known end, is malformed where it is read, and so is a sample whose known end leaves no room
//! for a length and a header byte, and a unit shorter than the fewest bytes of what the walk reads of it, once its end
//! is held, with its header's warning (the review of revision 228); each byte of a length is judged as it comes,
//! malformed as soon as the least length that it lets the unit have runs past the known end (the review of revision 247
//! of plan Phase 4, task 9), and kept, and each header byte judged before a wait for its unit's bytes keeps its unit's
//! header, which the unit's reading takes, so that no wait examines or judges either again (the reviews of revisions
//! 217 to 219 and 224). Each header's `nal_ref_idc` is judged once its unit lies within the sample, held whole, its end
//! held, or passed over whole, so that a length that runs past the sample's end, which a stream may show only after the
//! header, leaves no warning however the bytes came (the review of revision 225; the fuzz run of revision 226). A
//! sample that ends before a coded slice keeps the sets that it read, as the end of a byte stream keeps them, and holds
//! no header where it read none; a later one is read from its first byte (the review of revision 216 of plan Phase 4,
//! task 8).

use super::constants::{FEWEST_MESSAGE_BYTES, FEWEST_SLICE_BYTES, UNIT_HEADER_BYTES};
use super::links::MessageScan;
use super::message::Message;
use super::parser::{H264Header, Stage};
use super::record::{Entry, fewest_unit};
use super::unit::{Kind, UnitHeader, read_picture, read_sequence, unit_header};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, content};
use crate::codecs::video::parameter_sets::record::{UnitWalk, waited, within};
use crate::details::h264::Chroma;
use crate::utilities::ByteReader;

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
          if let Some(unit_header) = self.passing.take() {
            self.sets.warnings.header(unit_header);
            // A unit that ends the walk's access unit ends the walk (`activation`).
            if self.activation.pass(unit_header)? {
              self.end(Stage::Done);
              return Ok(());
            }
          }
          self.resume = record.resume_offset();
          self.stage = Stage::Between;
        }
        Stage::Between => {
          // A length read and kept, whole or in part, is the unit's, whose end a later call may show past the record.
          if self.remaining == 0 && self.begun.count() == 0 && !record.has_more()? {
            return self.exhausted(record);
          }
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          self.prefixed_unit(record, length_size, chroma)?;
        }
        Stage::Slice => self.slice_walk(record)?,
        _ => return Ok(()),
      }
    }
  }

  /// The unit at the walk's place: a parameter set or the access unit's first SEI NAL unit, read; the first coded
  /// slice, whose header's first fields end the walk; or another, whose payload the walk passes over next. A known end
  /// before a length and a header byte holds no unit; each byte of the length is judged as it comes and kept, so that a
  /// wait for the next, for the header byte or for the unit examines it no more; a unit shorter than the fewest bytes
  /// of what the walk reads of it is malformed at its header, once its end is held, with the header's warning (the
  /// review of revision 228); and a header byte judged before a wait for the unit's bytes keeps the unit's header,
  /// which the next call takes without examining or judging the byte again (the reviews of revisions 217 to 219 and 224
  /// of plan Phase 4, task 8).
  fn prefixed_unit(&mut self, record: &mut Record<'_>, length_size: u8, chroma: Chroma) -> Result<(), Stop> {
    self.resume = record.resume_offset();
    if self.remaining == 0 {
      // The NAL unit's length, of `lengthSizeMinusOne` + 1 bytes
      let size = usize::from(length_size);
      let length = self
        .begun
        .integer(record, &mut self.resume, size, |record, end, length| {
          within(record, end.saturating_add(length.max(UNIT_HEADER_BYTES)))
        })?;
      if length == 0 {
        return Err(Stop::Malformed);
      }
      (self.remaining, self.resume) = (length, record.resume_offset());
    }
    let (start, length) = (record.reader.clone(), self.remaining);
    let end = record.position().saturating_add(length);
    within(record, end)?;
    // The access unit's first SEI NAL unit, or that unit again after a wait within it, whose first message the walk may
    // have noted as far as it read it (the reviews of revisions 231 and 232 of plan Phase 4, task 8).
    let read_message = !self.activation.supplemental_read() || self.message.scanned() > 0;
    let judge = |bytes: &[u8]| unit_header(bytes).map(Some).map_err(|_| Stop::Malformed);
    let (unit_header, passed) = self.unit_header(record, &start, judge)?;
    if passed == 0 {
      // A unit whose header shows it misplaced is malformed there, before its body, which neither the header storage
      // nor a limit then keeps from the judgment, and without its header's warning, which a unit gives only once it
      // lies within the sample, so that the outcome and the warnings are the same however the bytes come and whatever
      // its length (plan section 7.4, "Malformed"; the review of revision 240 of plan Phase 4, task 8).
      self.follow(unit_header)?;
      self.activation.judge(unit_header)?;
    }
    // A parameter set, an SEI NAL unit or a coded slice that ends the walk's access unit is passed over whole, after
    // which the walk ends there, so that no message of another access unit is read as the first picture's
    // (`Activation::ended_by`; the maintainer's choices at the reviews of revisions 237 and 238; the review of revision
    // 239).
    let read = !self.activation.ended_by(unit_header)
      && match unit_header.kind {
        Kind::SequenceParameterSet | Kind::PictureParameterSet | Kind::FirstSlice => true,
        Kind::Supplemental => read_message,
        Kind::Delimiter | Kind::Other => false,
      };
    // A unit shorter than the fewest bytes of what the walk reads of it is malformed at its header, whose warning
    // stands once the unit lies within the sample, as a unit read does (the review of revision 228), or in the last
    // call, so that no limit or other end hides the fault (the review of revision 252 of plan Phase 4, task 9).
    if length < fewest_read(unit_header.kind, read) {
      self.hold_end(record, (&start, end), passed, unit_header)?;
      self.sets.warnings.header(unit_header);
      return Err(Stop::Malformed);
    }
    match unit_header.kind {
      Kind::SequenceParameterSet | Kind::PictureParameterSet if read => {
        self.sample_unit(record, start, passed, unit_header, chroma)
      }
      Kind::Supplemental if read => self.message_unit(record, (start, end), passed, unit_header, chroma),
      Kind::FirstSlice if read => {
        self.hold_end(record, (&start, end), passed, unit_header)?;
        // The slice header's first fields, read byte by byte as the bytes come, so that a wait reads no byte again and
        // waits for no byte after them (plan section 7.4, "Bound on repeated work"; the review of revision 223).
        (self.stage, self.remaining, self.judged) = (Stage::Slice, length.saturating_sub(UNIT_HEADER_BYTES), None);
        self.sets.warnings.header(unit_header);
        self.start_slice(unit_header);
        self.resume = record.resume_offset();
        Ok(())
      }
      _ => {
        self.passing = Some(unit_header);
        self.remaining = length.saturating_sub(1);
        self.resume = record.resume_offset();
        self.stage = Stage::Passing;
        Ok(())
      }
    }
  }

  /// The first coded slice's payload after its header byte, read byte by byte from where the last call stopped, each
  /// byte once, until a bit of 1 follows the first fields of its header, which ends the walk: a slice that ends first
  /// has its stop bit within them, or before them, and is malformed, as soon as the bytes read show that the bytes that
  /// its length leaves cannot hold the rest of them and that bit at their fewest (plan section 7.4, "Malformed"; the
  /// reviews of revisions 223 and 224 of plan Phase 4, task 8).
  fn slice_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    while self.remaining > 0 {
      let bits = u64::try_from(self.remaining)
        .unwrap_or(u64::MAX)
        .saturating_mul(u64::from(u8::BITS));
      if self.slice.fewest_bits() > bits {
        return Err(Stop::Malformed);
      }
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record);
      };
      self.remaining = self.remaining.saturating_sub(1);
      if self.slice_byte(byte)?.is_some() {
        self.end(Stage::Done);
        return Ok(());
      }
    }
    Err(Stop::Malformed)
  }

  /// Waits until the record holds `end`, the end of the unit at `start` of `unit_header`, its header byte judged and
  /// the first `passed` bytes passed over: the unit's end, which a stream's end or a packet's late length could show
  /// past the record, decides the walk before its header's warning and any field within the unit, so that the unit lies
  /// within the sample whatever the deliveries (plan section 7.4, "Needs more bytes").
  fn hold_end<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    (start, end): (&ByteReader<'bytes>, usize),
    passed: usize,
    unit_header: UnitHeader,
  ) -> Result<(), Stop> {
    if let Err(Stop::Hold(total)) = record.hold_any(end) {
      self.judged = Some(unit_header);
      return Err(record.hold_after_skip(start.clone(), passed, total));
    }
    Ok(())
  }

  /// The access unit's first SEI NAL unit at `start` of `unit`, which ends at `end`, of `unit_header`, its header byte
  /// judged and the first `passed` bytes passed over: once the unit's end is held, its header's `nal_ref_idc` judged
  /// and its bytes scanned from where the last call stopped, each byte once, its first message's fields and payload, a
  /// buffering-period message judged beside the sets after each byte of it, then the bytes after the message, malformed
  /// as soon as the bytes read show it, then held whole and read (plan section 7.4, "Malformed"; the reviews of
  /// revisions 226 to 229 of plan Phase 4, task 8).
  fn message_unit<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    (start, end): (ByteReader<'bytes>, usize),
    passed: usize,
    unit_header: UnitHeader,
    chroma: Chroma,
  ) -> Result<(), Stop> {
    self.hold_end(record, (&start, end), passed, unit_header)?;
    self.sets.warnings.header(unit_header);
    // The bytes that an earlier call scanned, which this one passes over unexamined (`held_examined`).
    let scanned = self.message.scanned();
    record.skip(scanned)?;
    let passed = passed.saturating_add(scanned);
    let payload = self.remaining.saturating_sub(UNIT_HEADER_BYTES);
    while self.message.scanned() < payload {
      let byte = match record.reader.byte() {
        Ok(byte) => byte,
        Err(error) => {
          self.judged = Some(unit_header);
          return Err(waited(record, start, passed, Stop::from(error)));
        }
      };
      let read = self.message.read(byte);
      let scan = self.message;
      self
        .judge_byte(&scan, read, Some(payload))
        .map_err(|_| Stop::Malformed)?;
      if !scan.fits(payload) {
        return Err(Stop::Malformed);
      }
    }
    self.sample_unit(record, start, passed, unit_header, chroma)
  }

  /// Holds the unit at `start` of `unit_header`, a parameter set or the access unit's first SEI NAL unit, whole, its
  /// header byte judged and the first `passed` bytes passed over, and reads it.
  fn sample_unit<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    start: ByteReader<'bytes>,
    passed: usize,
    unit_header: UnitHeader,
    chroma: Chroma,
  ) -> Result<(), Stop> {
    // The reader stays after the header, which counts as examined once if the call waits for the rest of the unit.
    let mut held = start.clone();
    let unit = match held.take(self.remaining) {
      Ok(unit) => unit,
      Err(error) => {
        self.judged = Some(unit_header);
        return Err(waited(record, start, passed, Stop::from(error)));
      }
    };
    record.reader = held;
    (self.remaining, self.judged) = (0, None);
    self.sets.warnings.header(unit_header);
    self
      .keep(unit, unit_header, Ending::Whole, chroma)
      .map_err(|_| Stop::Malformed)?;
    (self.message, self.resume) = (MessageScan::default(), record.resume_offset());
    Ok(())
  }

  /// Reads `unit`, whose header the walk judged, `unit_header`, from its payload after that header, which it reads no
  /// more, its bytes ending as `ending` says: a parameter set, which it keeps with a sequence parameter set's RBSP, or
  /// counts where the storage is full, a sequence parameter set after the buffering-period message compared then, once
  /// (`Activation::compare`), a malformed set kept as read and stopping the walk; or the access unit's first SEI NAL
  /// unit, scanned on after the bytes that a sample's walk scanned, whose first message the walk judges and the
  /// activation notes.
  pub(super) fn keep(
    &mut self,
    unit: &[u8],
    unit_header: UnitHeader,
    ending: Ending,
    chroma: Chroma,
  ) -> Result<(), Halt> {
    let payload = unit.get(UNIT_HEADER_BYTES..).unwrap_or_default();
    let reference = unit_header.reference;
    if unit_header.kind == Kind::SequenceParameterSet {
      let (fields, result) = read_sequence(payload, reference, ending);
      let kept = self.sets.keep_sequence(&fields, content(payload), ending);
      let identifier = fields.sequence_parameter_set_identifier.map(|identifier| identifier.0);
      let content = (content(payload), ending != Ending::Whole);
      self.activation.compare(identifier, kept, content, &mut self.sets);
      result
    } else if unit_header.kind == Kind::Supplemental {
      let mut scan = self.message;
      let message = first_message(payload, ending, &mut scan, |scan, read| {
        self.judge_byte(scan, read, None)
      })?;
      self.activation.note(message, &self.sets);
      Ok(())
    } else {
      let own = self.sets.chroma;
      let (fields, result) = read_picture(payload, reference, ending, |identifier| {
        own.of(identifier).or_else(|| chroma.of(identifier))
      });
      self.sets.keep_picture(fields);
      result
    }
  }
}

/// The fewest bytes of a unit of `kind` that the walk reads, where `read` says that it reads it: a parameter set's
/// syntax, the first message of the access unit's first SEI NAL unit, or the first fields of a slice header; none of a
/// unit passed over.
fn fewest_read(kind: Kind, read: bool) -> usize {
  match kind {
    _ if !read => 0,
    Kind::SequenceParameterSet => fewest_unit(Entry::Sequence),
    Kind::PictureParameterSet => fewest_unit(Entry::Picture),
    Kind::Supplemental => FEWEST_MESSAGE_BYTES,
    Kind::FirstSlice => FEWEST_SLICE_BYTES,
    Kind::Delimiter | Kind::Other => 0,
  }
}

/// The first message of the SEI NAL unit whose payload, `payload`, ends as `ending` says, scanned on by `scan` after
/// the bytes that the walk scanned, each byte once, and `judge` judging the scan after each byte with the byte's
/// reading: a unit whose stop bit does not end the message or leave room for another before it, or that the scan or the
/// judgment finds malformed, is malformed.
pub(super) fn first_message(
  payload: &[u8],
  ending: Ending,
  scan: &mut MessageScan,
  mut judge: impl FnMut(&MessageScan, Result<bool, Halt>) -> Result<(), Halt>,
) -> Result<Message, Halt> {
  for &byte in payload.get(scan.scanned()..).unwrap_or_default() {
    let read = scan.read(byte);
    judge(scan, read)?;
    read?;
  }
  let message = scan.message(ending, None)?;
  // sei_message( ) is followed by more messages, while more_rbsp_data( ), or by rbsp_trailing_bits( ) (section
  // 7.3.2.3).
  scan.close(ending)?;
  Ok(message)
}
