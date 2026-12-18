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
//! then each parameter set behind its 16-bit length, held whole before it is read, a whole NAL unit of the type that its
//! list names (ITU-T H.264, sections 7.3.1 and 7.4.1). A `configurationVersion` other than 1 stops the reader at once,
//! and a record of version 1 whose known end leaves fewer than its seven bytes at their fewest is malformed there, a
//! record whose end is not known waiting for them before its next field. The record's end is known, so a length or a
//! field that runs past it is malformed where it is read, and so is a count or a length that leaves fewer bytes than the
//! entries after it take at their fewest, each entry its length and a NAL unit of the fewest bits that its syntax takes,
//! and a length below the fewest bytes of its own NAL unit. Each length is read once the call is given both of its
//! bytes, judged at once and kept, and the unit's header byte is checked, its kind kept judged, before the entry waits
//! until the assembler holds the rest of the record at its fewest, so that no set is read that the end would show
//! malformed, whatever the deliveries. Every field is kept as it is read, its place kept first, so that a wait for the
//! next keeps it, and no later call examines or judges it again (plan section 7.4, "Malformed" and "Bound on repeated
//! work"; the reviews of revisions 215 to 219 of plan Phase 4, task 8). After the picture parameter sets, a record of
//! `AVCProfileIndication` 100, 110, 122 or 144 reads the High-profile extension where bytes remain, its sequence
//! parameter set extensions passed over; any other remainder, a legacy Matroska `mvcC` block, an extension after
//! another profile or trailing bytes, is passed over and counted, its length alone needed (the maintainer's choice at
//! plan Phase 4, task 8).

use super::constants::{
  FEWEST_EXTENSION_BITS, FORBIDDEN_BIT, PICTURE_COUNT_BYTES, PICTURE_PARAMETER_SET, RECORD_FIXED_BYTES,
  RECORD_LENGTH_BYTES, SEQUENCE_PARAMETER_SET, SEQUENCE_PARAMETER_SET_EXTENSION, UNIT_HEADER_BYTES, UNIT_TYPE_MASK,
};
use super::parser::{H264Header, List, Stage};
use super::picture::{Picture, fewest as fewest_picture};
use super::rbsp::Ending;
use super::sequence::{Sequence, fewest as fewest_sequence};
use super::unit::{Kind, read_picture, read_sequence};
use crate::codecs::reading::{Record, Stop};
use crate::details::h264::Decimal;
use crate::details::h264::constants::{
  EXTENSION_PROFILES, PAIR_BITS, RECORD_DEPTH_BITS, RECORD_VERSION, SET_COUNT_BITS,
};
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
fn field(record: &mut Record<'_>, resume: &mut usize) -> Result<u8, Stop> {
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
fn rest(entry: Entry, count: Option<u8>, read: u8, tail: usize) -> usize {
  let left = count.unwrap_or(0).saturating_sub(read).saturating_sub(1);
  usize::from(left)
    .saturating_mul(fewest_entry(entry))
    .saturating_add(tail)
}

/// Claims the bytes through `total` from the start of the call, which the rest of the record takes at its fewest from
/// the structure at `boundary`, after which this call passed over the first `passed` bytes unexamined: malformed where
/// the record's known end comes before them, and while the end is not known, a wait at the structure until the
/// assembler holds them.
fn claim<'bytes>(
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
fn low(value: u8, width: u32) -> u8 {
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
        Stage::Passing => {
          if record.beyond(record.position().saturating_add(self.remaining)) {
            return Err(Stop::Malformed);
          }
          record.pass(&mut self.remaining)?;
          self.extensions = self.extensions.saturating_add(1);
          self.resume = record.resume_offset();
          self.stage = Stage::Extensions;
        }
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
    let unit = self.held_unit(record, entry, rest(entry, count, read, tail))?;
    let result = match list {
      List::Sequences => {
        let (fields, result) = read_sequence(unit, Ending::Whole);
        self.sets.chroma.note(&fields);
        result
      }
      List::Pictures => {
        let chroma = self.sets.chroma;
        read_picture(unit, Ending::Whole, |identifier| chroma.of(identifier)).1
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

  /// The NAL unit of the entry at the walk's place, of `entry`, behind its 16-bit length, once the record holds it whole
  /// and the `rest` of the record after it at its fewest: a wait for them keeps the unit's header byte judged.
  fn held_unit<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    entry: Entry,
    rest: usize,
  ) -> Result<&'bytes [u8], Stop> {
    let (unit, start, length, (kind, passed)) = self.entry_header(record, entry, rest)?;
    self.judged = Some(kind);
    claim(
      record,
      unit.clone(),
      passed,
      start.saturating_add(length).saturating_add(rest),
    )?;
    // The reader stays after the unit's header, which counts as examined once if the call waits for the rest of the unit.
    let mut held = unit.clone();
    match held.take(length) {
      Ok(bytes) => {
        record.reader = held;
        (self.remaining, self.judged) = (0, None);
        Ok(bytes)
      }
      Err(error) => Err(waited(record, unit, passed, Stop::from(error))),
    }
  }

  /// The NAL unit of the entry at the walk's place, of `entry`: its place, where it starts, its length, and its kind
  /// with the bytes passed over to it, once its header byte shows its type. A known end before the entry and the `rest` of the record
  /// after it at their fewest is malformed before its length; the length is read once the call is given both of its
  /// bytes and judged at once, malformed below the fewest bytes of the entry's unit or where it leaves fewer bytes than
  /// the rest takes, and kept, so that a wait for the header byte or for the unit examines it no more (the reviews of
  /// revisions 216 and 217 of plan Phase 4, task 8).
  fn entry_header<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    entry: Entry,
    rest: usize,
  ) -> Result<(ByteReader<'bytes>, usize, usize, (Kind, usize)), Stop> {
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
    let header = self.unit_type(record, &unit, entry)?;
    Ok((unit, start, length, header))
  }

  /// The kind of the NAL unit at `unit`, where the reader is, and the bytes passed over to it: the first time, its
  /// header byte read and judged by `judge`, which gives the kind or stops the walk; and once the walk judged it before
  /// a wait for the unit's bytes, the byte passed over unexamined and its kind taken from the walk's continuation, since
  /// the walk holds the byte (`held_examined`), so that no wait examines or judges it again (plan section 7.4, "Bound on
  /// repeated work"; the reviews of revisions 218 and 219 of plan Phase 4, task 8). The walk of length-prefixed NAL
  /// units shares it (R36).
  pub(super) fn header_byte<'bytes>(
    &self,
    record: &mut Record<'bytes>,
    unit: &ByteReader<'bytes>,
    judge: impl FnOnce(u8) -> Result<Kind, Stop>,
  ) -> Result<(Kind, usize), Stop> {
    if let Some(kind) = self.judged {
      record.skip(UNIT_HEADER_BYTES)?;
      return Ok((kind, UNIT_HEADER_BYTES));
    }
    match record.reader.byte() {
      Ok(first) => Ok((judge(first)?, 0)),
      Err(error) => Err(waited(record, unit.clone(), 0, Stop::from(error))),
    }
  }

  /// The kind of the entry's unit at `unit`, and the bytes passed over to it, whose header must name the type of
  /// `entry`: a unit of another type, or with `forbidden_zero_bit` set, is malformed at its header, before its bytes are
  /// held. A sequence parameter set extension is of the kind of any other unit that the walk passes over.
  fn unit_type<'bytes>(
    &self,
    record: &mut Record<'bytes>,
    unit: &ByteReader<'bytes>,
    entry: Entry,
  ) -> Result<(Kind, usize), Stop> {
    let (expected, kind) = match entry {
      Entry::Sequence => (SEQUENCE_PARAMETER_SET, Kind::SequenceParameterSet),
      Entry::Picture => (PICTURE_PARAMETER_SET, Kind::PictureParameterSet),
      Entry::Extension => (SEQUENCE_PARAMETER_SET_EXTENSION, Kind::Other),
    };
    let judge = |first: u8| {
      if first & FORBIDDEN_BIT != 0 || first & UNIT_TYPE_MASK != expected {
        Err(Stop::Malformed)
      } else {
        Ok(kind)
      }
    };
    self.header_byte(record, unit, judge)
  }

  /// The extension's fixed fields where bytes remain after the picture parameter sets of a profile that has one, each
  /// kept as it is read, so that a wait, the work or the end that cuts one keeps those before it. The remainder after
  /// another profile needs only its length, so it is reached before any wait for a byte after the lists (the review of
  /// revision 219 of plan Phase 4, task 8).
  fn extension(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if self.record.chroma_format.is_none() {
      self.resume = record.resume_offset();
      let profile = self.record.profile_indication.unwrap_or_default();
      if !EXTENSION_PROFILES.contains(&profile) {
        self.stage = Stage::Remainder;
        return Ok(());
      }
      if !record.has_more()? {
        self.end(Stage::Done);
        return Ok(());
      }
    }
    let (fields, resume) = (&mut self.record, &mut self.resume);
    if fields.chroma_format.is_none() {
      let chroma = field(record, resume)?; // reserved, then chroma_format
      fields.reserved_before_chroma_format = Some(chroma.wrapping_shr(PAIR_BITS));
      fields.chroma_format = Some(low(chroma, PAIR_BITS));
    }
    if fields.bit_depth_luma_minus_eight.is_none() {
      let luma = field(record, resume)?; // reserved, then bit_depth_luma_minus8
      fields.reserved_before_bit_depth_luma = Some(luma.wrapping_shr(RECORD_DEPTH_BITS));
      fields.bit_depth_luma_minus_eight = Some(low(luma, RECORD_DEPTH_BITS));
    }
    if fields.bit_depth_chroma_minus_eight.is_none() {
      let depth = field(record, resume)?; // reserved, then bit_depth_chroma_minus8
      fields.reserved_before_bit_depth_chroma = Some(depth.wrapping_shr(RECORD_DEPTH_BITS));
      fields.bit_depth_chroma_minus_eight = Some(low(depth, RECORD_DEPTH_BITS));
    }
    fields.number_of_sequence_parameter_set_extensions = Some(field(record, resume)?); // numOfSequenceParameterSetExt
    self.stage = Stage::Extensions;
    self.resume = record.resume_offset();
    Ok(())
  }

  /// One sequence parameter set extension, passed over whole by its length, and counted once passed, or the remainder
  /// after the last.
  fn extension_entry(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let count = self.record.number_of_sequence_parameter_set_extensions;
    if self.extensions >= count.unwrap_or(0) {
      self.stage = Stage::Remainder;
      return Ok(());
    }
    let rest = rest(Entry::Extension, count, self.extensions, 0);
    // The extension's payload is passed over unexamined, after its header.
    let (_, _, length, _) = self.entry_header(record, Entry::Extension, rest)?;
    self.remaining = length.saturating_sub(UNIT_HEADER_BYTES);
    self.stage = Stage::Passing;
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The bytes after the record, counted once its end shows: a stream passes those that it holds as they come.
  fn remainder(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let before = record.position();
    if let Some(end) = record.known_end() {
      self.unread(end.saturating_sub(before));
      return Ok(());
    }
    if !record.is_stream() {
      // A packet whose length comes with its last piece waits for it, holding the bytes that it was given.
      self.resume = record.resume_offset();
      return Err(Stop::Resume(None));
    }
    let mut passing = usize::MAX;
    let result = record.skip_suffix(&mut passing);
    self.unread(record.position().saturating_sub(before));
    self.resume = record.resume_offset();
    result
  }

  /// Adds `count` bytes to the record's bytes passed over unread.
  fn unread(&mut self, count: usize) {
    let count = u64::try_from(count).unwrap_or(u64::MAX);
    let total = self
      .record
      .unread_bytes
      .map_or(0, |unread| unread.0)
      .saturating_add(count);
    self.record.unread_bytes = (total > 0).then_some(Decimal(total));
  }
}
