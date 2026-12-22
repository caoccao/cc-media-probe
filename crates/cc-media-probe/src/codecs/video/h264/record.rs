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

//! The committed description of ISO/IEC 14496-15, section 2: the `AVCDecoderConfigurationRecord`, its fixed fields,
//! then each parameter set behind its 16-bit length, held whole before it is read, a whole NAL unit of the type that
//! its list names (ITU-T H.264, sections 7.3.1 and 7.4.1). A `configurationVersion` other than 1 stops the reader at
//! once, and a record of version 1 whose known end leaves fewer than its seven bytes at their fewest is malformed
//! there, a record whose end is not known waiting for them before its next field. The record's end is known, so a
//! length or a field that runs past it is malformed where it is read, and so is a count or a length that leaves fewer
//! bytes than the entries after it take at their fewest, each entry its length and a NAL unit of the fewest bits that
//! its syntax takes, and a length below the fewest bytes of its own NAL unit. Each length is read once the call is
//! given both of its bytes, judged at once and kept, and the unit's header byte is checked, its header kept judged,
//! before the entry waits until the assembler holds the rest of the record at its fewest, so that no set is read that
//! the end would show malformed, whatever the deliveries; the set is read from its payload after the header kept, which
//! no call reads again. Every field is kept as it is read, its place kept first, so that a wait for the next keeps it,
//! and no later call examines or judges it again (plan section 7.4, "Malformed" and "Bound on repeated work"; the
//! reviews of revisions 215 to 219 and 224 of plan Phase 4, task 8). After the picture parameter sets, a record of
//! `AVCProfileIndication` 100, 110, 122 or 144 reads the High-profile extension where bytes remain, its sequence
//! parameter set extensions passed over; any other remainder, a legacy Matroska `mvcC` block, an extension after
//! another profile or trailing bytes, is passed over and counted, its length alone needed (the maintainer's choice at
//! plan Phase 4, task 8).

use super::constants::{
  FEWEST_EXTENSION_BITS, PICTURE_COUNT_BYTES, PICTURE_PARAMETER_SET, RECORD_FIXED_BYTES, RECORD_LENGTH_BYTES,
  SEQUENCE_PARAMETER_SET, SEQUENCE_PARAMETER_SET_EXTENSION, UNIT_HEADER_BYTES,
};
use super::parser::{H264Header, List, Stage};
use super::picture::{Picture, fewest as fewest_picture};
use super::rbsp::Ending;
use super::sequence::{Sequence, fewest as fewest_sequence};
use super::unit::{UnitHeader, header, read_picture, read_sequence};
use crate::codecs::reading::{Record, Stop};
use crate::details::h264::constants::{PAIR_BITS, RECORD_VERSION, SET_COUNT_BITS};
use crate::utilities::ByteReader;

/// The next byte of the record: a short read past its known end is malformed, and any other waits at the byte, which
/// keeps what the walk read before it.
fn byte(record: &mut Record<'_>) -> Result<u8, Stop> {
  let boundary = record.reader.clone();
  match record.reader.byte() {
    Ok(value) => Ok(value),
    Err(error) => Err(waited(record, boundary, 0, Stop::from(error))),
  }
}

/// The byte of the record's next field, as `byte` reads it, its place kept first as the walk's `resume`, so that a
/// wait for it keeps the fields before it in the continuation (the review of revision 218 of plan Phase 4, task 8).
pub(super) fn field(record: &mut Record<'_>, resume: &mut usize) -> Result<u8, Stop> {
  *resume = record.resume_offset();
  byte(record)
}

/// `stop`, or malformed where it is a short read past the record's known end.
fn bounded(record: &Record<'_>, stop: Stop) -> Stop {
  match stop {
    Stop::Short(total) if record.beyond(total) => Stop::Malformed,
    other => other,
  }
}

/// The stop of a read of a structure that starts at `boundary`, after which this call passed over the first `passed`
/// bytes unexamined: malformed past the record's known end, or a wait there.
pub(super) fn waited<'bytes>(
  record: &mut Record<'bytes>,
  boundary: ByteReader<'bytes>,
  passed: usize,
  stop: Stop,
) -> Stop {
  match bounded(record, stop) {
    Stop::Short(total) => record.wait_after_skip(boundary, passed, total),
    other => other,
  }
}

/// What an entry of the record holds, and what a parameter set of a sample is.
#[derive(Clone, Copy)]
pub(super) enum Entry {
  /// A sequence parameter set.
  Sequence,
  /// A picture parameter set.
  Picture,
  /// A sequence parameter set extension.
  Extension,
}

/// The fewest bytes of a NAL unit that holds `entry`: its header, then the fewest bytes of its payload, the fewest bits
/// that its syntax takes and the stop bit (ITU-T H.264, sections 7.3.2.1.1, 7.3.2.1.2, 7.3.2.2 and 7.3.2.11;
/// `details::h264::layout`). A sample's walk shares it (R36).
pub(super) fn fewest_unit(entry: Entry) -> usize {
  let bits = match entry {
    Entry::Sequence => fewest_sequence(&Sequence::default()),
    Entry::Picture => fewest_picture(&Picture::default(), false),
    Entry::Extension => FEWEST_EXTENSION_BITS,
  };
  // The payload's bits, then its rbsp_stop_one_bit, in whole bytes.
  let payload = bits.saturating_add(1).div_ceil(u64::from(u8::BITS));
  usize::try_from(payload)
    .unwrap_or(usize::MAX)
    .saturating_add(UNIT_HEADER_BYTES)
}

/// The fewest bytes of an entry that holds `entry`: its 16-bit length, then the fewest bytes of its NAL unit.
fn fewest_entry(entry: Entry) -> usize {
  fewest_unit(entry).saturating_add(RECORD_LENGTH_BYTES)
}

/// The fewest bytes of the record after its entry at `read` of the `count` of `entry`: the entries after it, then the
/// `tail` of fields after the last of them.
pub(super) fn rest(entry: Entry, count: Option<u8>, read: u8, tail: usize) -> usize {
  let left = count.unwrap_or(0).saturating_sub(read).saturating_sub(1);
  usize::from(left)
    .saturating_mul(fewest_entry(entry))
    .saturating_add(tail)
}

/// Claims the bytes through `total` from the start of the call, which the rest of the record takes at its fewest from
/// the structure at `boundary`, after which this call passed over the first `passed` bytes unexamined: malformed where
/// the record's known end comes before them, and while the end is not known, a wait at the structure until the
/// assembler holds them.
pub(super) fn claim<'bytes>(
  record: &mut Record<'bytes>,
  boundary: ByteReader<'bytes>,
  passed: usize,
  total: usize,
) -> Result<(), Stop> {
  if record.beyond(total) {
    return Err(Stop::Malformed);
  }
  match record.hold_any(total) {
    Err(Stop::Hold(total)) => Err(record.hold_after_skip(boundary, passed, total)),
    other => other,
  }
}

/// The low `width` bits of `value`.
pub(super) fn low(value: u8, width: u32) -> u8 {
  value & 1_u8.checked_shl(width).map_or(u8::MAX, |power| power.wrapping_sub(1))
}

impl H264Header {
  /// The record's `configurationVersion`, which must be 1.
  pub(super) fn version(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if !record.has_more()? {
      // An empty record holds no field to read, as an empty packet of another codec holds none.
      return Err(Stop::Short(1));
    }
    let version = byte(record)?; // configurationVersion
    self.record.configuration_version = Some(version);
    if version == RECORD_VERSION {
      Ok(())
    } else {
      Err(Stop::Version)
    }
  }

  /// The record's fixed fields after its version, `AVCProfileIndication` to `numOfSequenceParameterSets`, each kept as
  /// it is read.
  fn fixed(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let (fields, resume) = (&mut self.record, &mut self.resume);
    if fields.profile_indication.is_none() {
      // The five fixed bytes after the version and numOfPictureParameterSets, which a record of version 1 holds at its
      // fewest, without a set: a known end before them is malformed after the version, and while the end is not known,
      // the record waits for them after the version, so that no field after it is read that the end would show
      // malformed, whatever the deliveries.
      let rest = RECORD_FIXED_BYTES.saturating_sub(1).saturating_add(PICTURE_COUNT_BYTES);
      let (after, total) = (record.reader.clone(), record.position().saturating_add(rest));
      claim(record, after, 0, total)?;
      fields.profile_indication = Some(field(record, resume)?); // AVCProfileIndication
    }
    if fields.profile_compatibility.is_none() {
      fields.profile_compatibility = Some(field(record, resume)?); // profile_compatibility
    }
    if fields.level_indication.is_none() {
      fields.level_indication = Some(field(record, resume)?); // AVCLevelIndication
    }
    if fields.length_size_minus_one.is_none() {
      let sizes = field(record, resume)?; // reserved, then lengthSizeMinusOne
      fields.reserved_before_length_size = Some(sizes.wrapping_shr(PAIR_BITS));
      fields.length_size_minus_one = Some(low(sizes, PAIR_BITS));
    }
    let counts = field(record, resume)?; // reserved, then numOfSequenceParameterSets
    fields.reserved_before_sequence_parameter_set_count = Some(counts.wrapping_shr(SET_COUNT_BITS));
    fields.number_of_sequence_parameter_sets = Some(low(counts, SET_COUNT_BITS));
    self.stage = Stage::Sequences;
    Ok(())
  }

  /// The record's parameter sets, its extension and its end.
  pub(super) fn record_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match self.stage {
        Stage::Fixed => self.fixed(record)?,
        Stage::Sequences if self.record_sequences < self.record.number_of_sequence_parameter_sets.unwrap_or(0) => {
          self.entry(record, List::Sequences)?;
        }
        Stage::Sequences => self.stage = Stage::PictureCount,
        Stage::PictureCount => {
          let count = field(record, &mut self.resume)?; // numOfPictureParameterSets
          self.record.number_of_picture_parameter_sets = Some(count);
          self.stage = Stage::Pictures;
          self.resume = record.resume_offset();
        }
        Stage::Pictures if self.record_pictures < self.record.number_of_picture_parameter_sets.unwrap_or(0) => {
          self.entry(record, List::Pictures)?;
        }
        Stage::Pictures => self.stage = Stage::Extension,
        Stage::Extension => self.extension(record)?,
        Stage::Extensions => self.extension_entry(record)?,
        Stage::Passing => self.passed_extension(record)?,
        Stage::Remainder => {
          self.remainder(record)?;
          self.end(Stage::Done);
        }
        _ => return Ok(()),
      }
    }
  }

  /// One parameter set of `list`: its length, then its NAL unit, held whole, of the type that the list names, and read.
  fn entry(&mut self, record: &mut Record<'_>, list: List) -> Result<(), Stop> {
    let (entry, count, read, tail) = match list {
      List::Sequences => (
        Entry::Sequence,
        self.record.number_of_sequence_parameter_sets,
        self.record_sequences,
        PICTURE_COUNT_BYTES,
      ),
      List::Pictures => (
        Entry::Picture,
        self.record.number_of_picture_parameter_sets,
        self.record_pictures,
        0,
      ),
    };
    let (unit_header, payload) = self.held_unit(record, entry, rest(entry, count, read, tail))?;
    let reference = unit_header.reference;
    let result = match list {
      List::Sequences => {
        let (fields, result) = read_sequence(payload, reference, Ending::Whole);
        let mut chroma = self.sets.chroma;
        self.note_chroma(&mut chroma, &fields);
        self.sets.chroma = chroma;
        result
      }
      List::Pictures => {
        let chroma = self.sets.chroma;
        read_picture(payload, reference, Ending::Whole, |identifier| chroma.of(identifier)).1
      }
    };
    if result.is_err() {
      self.failed = Some(list);
      return Err(Stop::Malformed);
    }
    match list {
      List::Sequences => self.record_sequences = self.record_sequences.saturating_add(1),
      List::Pictures => self.record_pictures = self.record_pictures.saturating_add(1),
    }
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The header and the payload of the NAL unit of the entry at the walk's place, of `entry`, behind its 16-bit length,
  /// once the record holds it whole and the `rest` of the record after it at its fewest: a wait for them keeps the
  /// unit's header byte judged.
  fn held_unit<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    entry: Entry,
    rest: usize,
  ) -> Result<(UnitHeader, &'bytes [u8]), Stop> {
    let (unit, start, length, (unit_header, passed)) = self.entry_header(record, entry, rest)?;
    self.judged = Some(unit_header);
    claim(
      record,
      unit.clone(),
      passed,
      start.saturating_add(length).saturating_add(rest),
    )?;
    // The reader stays after the unit's header, which counts as examined once if the call waits for the rest of the
    // unit.
    let mut held = unit.clone();
    match held.take(length) {
      Ok(bytes) => {
        record.reader = held;
        (self.remaining, self.judged) = (0, None);
        Ok((unit_header, bytes.get(UNIT_HEADER_BYTES..).unwrap_or_default()))
      }
      Err(error) => Err(waited(record, unit, passed, Stop::from(error))),
    }
  }

  /// The NAL unit of the entry at the walk's place, of `entry`: its place, where it starts, its length, and its header
  /// with the bytes passed over to it, once its header byte shows its type. A known end before the entry and the `rest`
  /// of the record after it at their fewest is malformed before its length; the length is read once the call is given
  /// both of its bytes and judged at once, malformed below the fewest bytes of the entry's unit or where it leaves
  /// fewer bytes than the rest takes, and kept, so that a wait for the header byte or for the unit examines it no more
  /// (the reviews of revisions 216 and 217 of plan Phase 4, task 8).
  pub(super) fn entry_header<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    entry: Entry,
    rest: usize,
  ) -> Result<(ByteReader<'bytes>, usize, usize, (UnitHeader, usize)), Stop> {
    self.resume = record.resume_offset();
    if self.remaining == 0 {
      let boundary = record.reader.clone();
      if record.beyond(
        record
          .position()
          .saturating_add(fewest_entry(entry))
          .saturating_add(rest),
      ) {
        return Err(Stop::Malformed);
      }
      // sequenceParameterSetLength, pictureParameterSetLength or sequenceParameterSetExtLength
      let length = match record.reader.big_endian::<u16>() {
        Ok(length) => usize::from(length),
        Err(error) => return Err(waited(record, boundary, 0, Stop::from(error))),
      };
      if length < fewest_unit(entry) {
        return Err(Stop::Malformed);
      }
      (self.remaining, self.resume) = (length, record.resume_offset());
    }
    let (unit, start, length) = (record.reader.clone(), record.position(), self.remaining);
    if record.beyond(start.saturating_add(length).saturating_add(rest)) {
      return Err(Stop::Malformed);
    }
    let unit_header = self.unit_type(record, &unit, entry)?;
    Ok((unit, start, length, unit_header))
  }

  /// The header of the NAL unit at `unit`, where the reader is, and the bytes passed over to it: the first time, its
  /// header byte read and judged by `judge`, which gives the header or stops the walk; and once the walk judged it
  /// before a wait for the unit's bytes, the byte passed over unexamined and its header taken from the continuation,
  /// since the walk holds the byte (`held_examined`), so that no wait examines or judges it again (plan section 7.4,
  /// "Bound on repeated work"; the reviews of revisions 218 and 219 of plan Phase 4, task 8). The walk of
  /// length-prefixed NAL units shares it (R36).
  pub(super) fn header_byte<'bytes>(
    &self,
    record: &mut Record<'bytes>,
    unit: &ByteReader<'bytes>,
    judge: impl FnOnce(u8) -> Result<UnitHeader, Stop>,
  ) -> Result<(UnitHeader, usize), Stop> {
    if let Some(unit_header) = self.judged {
      record.skip(UNIT_HEADER_BYTES)?;
      return Ok((unit_header, UNIT_HEADER_BYTES));
    }
    match record.reader.byte() {
      Ok(first) => Ok((judge(first)?, 0)),
      Err(error) => Err(waited(record, unit.clone(), 0, Stop::from(error))),
    }
  }

  /// The header of the entry's unit at `unit`, and the bytes passed over to it, which must name the type of `entry`: a
  /// unit of another type, or with `forbidden_zero_bit` set, is malformed at its header, before its bytes are held. A
  /// sequence parameter set extension is of the kind of any other unit that the walk passes over.
  fn unit_type<'bytes>(
    &self,
    record: &mut Record<'bytes>,
    unit: &ByteReader<'bytes>,
    entry: Entry,
  ) -> Result<(UnitHeader, usize), Stop> {
    let expected = match entry {
      Entry::Sequence => SEQUENCE_PARAMETER_SET,
      Entry::Picture => PICTURE_PARAMETER_SET,
      Entry::Extension => SEQUENCE_PARAMETER_SET_EXTENSION,
    };
    let judge = |first: u8| match header(first) {
      Ok(unit_header) if unit_header.unit_type == expected => Ok(unit_header),
      _ => Err(Stop::Malformed),
    };
    self.header_byte(record, unit, judge)
  }
}
