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

//! The committed description of ISO/IEC 14496-15, sections 2 and 3: the bytes and the NAL units of an AVC or HEVC
//! configuration record, which its readers read alike (R36). A field waits for its byte with those before it kept, and
//! is malformed past the record's known end. Each NAL unit stands behind its 16-bit length; the bytes of that length,
//! and those of the unit's header, are judged one by one as they come and kept, so that a contradiction that the first
//! of them shows is no limit's or wait's to hide (the review of revision 247 of plan Phase 4, task 9), the header
//! before the unit's bytes are held, and no wait examines or judges any of them again; and the unit is held whole once
//! the record holds it and what must come after it at its fewest, so that no unit is read that the end would show
//! malformed, whatever the deliveries (plan section 7.4, "Malformed" and "Bound on repeated work"; the reviews of
//! revisions 215 to 219 and 224 of plan Phase 4, task 8).

use super::constants::MOST_FIELD_BYTES;
use crate::codecs::reading::{Record, Stop};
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
pub(crate) fn field(record: &mut Record<'_>, resume: &mut usize) -> Result<u8, Stop> {
  *resume = record.resume_offset();
  byte(record)
}

/// Reads a record's `configurationVersion` into `kept`, which must be `known`, the one that its reader knows.
pub(crate) fn version(record: &mut Record<'_>, kept: &mut Option<u8>, known: u8) -> Result<(), Stop> {
  if !record.has_more()? {
    // An empty record holds no field to read, as an empty packet of another codec holds none.
    return Err(Stop::Short(1));
  }
  let version = byte(record)?; // configurationVersion
  *kept = Some(version);
  if version == known { Ok(()) } else { Err(Stop::Version) }
}

/// The big-endian integer of the record's next field, of `width` bytes, as `field` reads a byte.
pub(crate) fn integer(record: &mut Record<'_>, resume: &mut usize, width: usize) -> Result<u64, Stop> {
  *resume = record.resume_offset();
  let boundary = record.reader.clone();
  match record.reader.take(width) {
    Ok(bytes) => Ok(
      bytes
        .iter()
        .fold(0, |value: u64, &byte| value.wrapping_shl(u8::BITS) | u64::from(byte)),
    ),
    Err(error) => Err(waited(record, boundary, 0, Stop::from(error))),
  }
}

/// The bytes read so far of the field at the walk's place that takes several and that its first ones can already show
/// malformed: a unit's length, an array's count of units or a unit's header. The walk keeps them, so that each is
/// examined and judged once, as it comes (the review of revision 247 of plan Phase 4, task 9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FieldBytes {
  /// The bytes, those not read 0.
  bytes: [u8; MOST_FIELD_BYTES],
  /// How many were read.
  count: u8,
}

impl FieldBytes {
  /// How many bytes were read.
  pub(crate) fn count(self) -> usize {
    usize::from(self.count)
  }

  /// The bytes read.
  pub(crate) fn read(&self) -> &[u8] {
    self.bytes.get(..self.count()).unwrap_or_default()
  }

  /// Keeps `byte` after those read.
  pub(crate) fn push(&mut self, byte: u8) {
    let place = self.count();
    if let Some(slot) = self.bytes.get_mut(place) {
      *slot = byte;
      self.count = self.count.saturating_add(1);
    }
  }

  /// The big-endian integer of the record's next field, of `width` bytes, each read as `field` reads it, after which
  /// the walk resumes: before each, `judge` judges the end of the field, from the start of the call, and the least
  /// value that the bytes read let the field have, those to come at 0, and stops the walk where the two cannot stand.
  pub(crate) fn integer(
    &mut self,
    record: &mut Record<'_>,
    resume: &mut usize,
    width: usize,
    judge: impl Fn(&mut Record<'_>, usize, usize) -> Result<(), Stop>,
  ) -> Result<usize, Stop> {
    while self.count() < width {
      *resume = record.resume_offset();
      let left = width.saturating_sub(self.count());
      let end = record.position().saturating_add(left);
      judge(record, end, self.value(width))?;
      self.push(field(record, resume)?);
    }
    Ok(std::mem::take(self).value(width))
  }

  /// The big-endian integer of `width` bytes that starts with those read, the others 0.
  fn value(self, width: usize) -> usize {
    self.bytes.iter().take(width).fold(0, |value: usize, &byte| {
      value.wrapping_shl(u8::BITS) | usize::from(byte)
    })
  }
}

/// The bytes after a record, passed over and counted once its end shows: those that this call passes, and how it ends.
/// A stream passes those that it holds as they come.
pub(crate) fn remainder(record: &mut Record<'_>, resume: &mut usize) -> (usize, Result<(), Stop>) {
  let before = record.position();
  if let Some(end) = record.known_end() {
    return (end.saturating_sub(before), Ok(()));
  }
  if !record.is_stream() {
    // A packet whose length comes with its last piece waits for it, holding the bytes that it was given.
    *resume = record.resume_offset();
    return (0, Err(Stop::Resume(None)));
  }
  let mut passing = usize::MAX;
  let result = record.skip_suffix(&mut passing);
  let passed = record.position().saturating_sub(before);
  *resume = record.resume_offset();
  (passed, result)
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
pub(crate) fn waited<'bytes>(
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

/// Malformed where the record's known end comes before `total` bytes from the start of the call, which a unit of the
/// least length that the bytes read of it allow takes with what must come after it.
pub(crate) fn within(record: &Record<'_>, total: usize) -> Result<(), Stop> {
  if record.beyond(total) {
    Err(Stop::Malformed)
  } else {
    Ok(())
  }
}

/// Claims the bytes through `total` from the start of the call, which the rest of the record takes at its fewest from
/// the structure at `boundary`, after which this call passed over the first `passed` bytes unexamined: malformed where
/// the record's known end comes before them, and while the end is not known, a wait at the structure until the
/// assembler holds them.
pub(crate) fn claim<'bytes>(
  record: &mut Record<'bytes>,
  boundary: ByteReader<'bytes>,
  passed: usize,
  total: usize,
) -> Result<(), Stop> {
  within(record, total)?;
  match record.hold_any(total) {
    Err(Stop::Hold(total)) => Err(record.hold_after_skip(boundary, passed, total)),
    other => other,
  }
}

/// The low `width` bits of `value`.
pub(crate) fn low(value: u8, width: u32) -> u8 {
  value & 1_u8.checked_shl(width).map_or(u8::MAX, |power| power.wrapping_sub(1))
}

/// Where a walk is among the NAL units that lie behind their lengths.
pub(crate) struct Place<'walk, Header> {
  /// The bytes of the current unit, once its length is read; 0 before.
  pub(crate) remaining: &'walk mut usize,
  /// The current unit's header, once the walk judged it before a wait for the unit's bytes.
  pub(crate) judged: &'walk mut Option<Header>,
  /// The bytes read of the current unit's length, or, once that is read, of its header.
  pub(crate) begun: &'walk mut FieldBytes,
  /// In packet mode, where the walk resumes.
  pub(crate) resume: &'walk mut usize,
}

/// A NAL unit at the walk's place, once its header is judged.
pub(crate) struct Unit<'bytes, Header> {
  /// The reader at the unit's first byte.
  pub(crate) boundary: ByteReader<'bytes>,
  /// Where the unit starts, from the start of the call.
  pub(crate) start: usize,
  /// The unit's bytes, its header among them.
  pub(crate) length: usize,
  /// Its header.
  pub(crate) header: Header,
  /// The bytes of the header that the call passed over, since an earlier one judged them.
  pub(crate) passed: usize,
}

/// The walk over NAL units behind their lengths, which the walker of a codec keeps the place of.
pub(crate) trait UnitWalk {
  /// The header of a NAL unit of the codec.
  type Header: Copy;
  /// The bytes of that header.
  const HEADER_BYTES: usize;

  /// The walk's place.
  fn place(&mut self) -> Place<'_, Self::Header>;

  /// The header of the NAL unit at `unit`, where the reader is, and the bytes passed over to it: the first time, its
  /// bytes read one by one, the bytes read so far judged by `judge` after each, which gives the header once it is whole
  /// or stops the walk as soon as they contradict it (the review of revision 247 of plan Phase 4, task 9); those that
  /// an earlier call read passed over unexamined; and once the walk judged the header before a wait for the unit's
  /// bytes, all of them, the header taken from the continuation, since the walk holds them (`Fields::held_examined`),
  /// so that no wait examines or judges them again (plan section 7.4, "Bound on repeated work"; the reviews of
  /// revisions 218 and 219 of plan Phase 4, task 8). The walk of length-prefixed NAL units shares it (R36).
  fn unit_header<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    unit: &ByteReader<'bytes>,
    judge: impl Fn(&[u8]) -> Result<Option<Self::Header>, Stop>,
  ) -> Result<(Self::Header, usize), Stop> {
    if let Some(header) = *self.place().judged {
      record.skip(Self::HEADER_BYTES)?;
      return Ok((header, Self::HEADER_BYTES));
    }
    let begun = self.place().begun;
    let passed = begun.count();
    record.skip(passed)?;
    loop {
      match record.reader.byte() {
        Ok(byte) => begun.push(byte),
        Err(error) => return Err(waited(record, unit.clone(), passed, Stop::from(error))),
      }
      if let Some(header) = judge(begun.read())? {
        *begun = FieldBytes::default();
        return Ok((header, passed));
      }
    }
  }

  /// The NAL unit at the walk's place, behind its length of `width` bytes, of at least `fewest` bytes, before the
  /// `rest` of the record at its fewest, none in a sample, once `judge` judged its header. A known end before the entry
  /// and the rest is malformed before the entry's length; each byte of the length is judged as it comes, malformed
  /// where the least length that it lets the unit have leaves fewer bytes than the rest takes, or, the length whole,
  /// below `fewest`, and kept, so that a wait for the header or for the unit examines it no more (the reviews of
  /// revisions 216 and 217 of plan Phase 4, task 8; the review of revision 247 of task 9).
  fn unit_entry<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    width: usize,
    (fewest, rest): (usize, usize),
    judge: impl Fn(&[u8]) -> Result<Option<Self::Header>, Stop>,
  ) -> Result<Unit<'bytes, Self::Header>, Stop> {
    *self.place().resume = record.resume_offset();
    if *self.place().remaining == 0 {
      let place = self.place();
      // sequenceParameterSetLength, pictureParameterSetLength, sequenceParameterSetExtLength, nalUnitLength, or a
      // sample's NAL unit length
      let length = place
        .begun
        .integer(record, place.resume, width, |record, end, length| {
          within(record, end.saturating_add(length.max(fewest)).saturating_add(rest))
        })?;
      if length < fewest {
        return Err(Stop::Malformed);
      }
      (*place.remaining, *place.resume) = (length, record.resume_offset());
    }
    let (boundary, start, length) = (record.reader.clone(), record.position(), *self.place().remaining);
    within(record, start.saturating_add(length).saturating_add(rest))?;
    let (header, passed) = self.unit_header(record, &boundary, judge)?;
    Ok(Unit {
      boundary,
      start,
      length,
      header,
      passed,
    })
  }

  /// Claims `unit` and the `rest` of the record after it at its fewest: a wait for them keeps the unit's header judged.
  fn claim_unit<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    unit: &Unit<'bytes, Self::Header>,
    rest: usize,
  ) -> Result<(), Stop> {
    *self.place().judged = Some(unit.header);
    let end = unit.start.saturating_add(unit.length);
    claim(record, unit.boundary.clone(), unit.passed, end.saturating_add(rest))
  }

  /// The payload after its header of `unit`, held whole once the record holds it and the `rest` of the record after it
  /// at its fewest.
  fn held_payload<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    unit: Unit<'bytes, Self::Header>,
    rest: usize,
  ) -> Result<&'bytes [u8], Stop> {
    self.claim_unit(record, &unit, rest)?;
    // The reader stays after the unit's header, which counts as examined once if the call waits for the rest of the
    // unit.
    let mut held = unit.boundary.clone();
    match held.take(unit.length) {
      Ok(bytes) => {
        record.reader = held;
        let place = self.place();
        (*place.remaining, *place.judged) = (0, None);
        Ok(bytes.get(Self::HEADER_BYTES..).unwrap_or_default())
      }
      Err(error) => Err(waited(record, unit.boundary, unit.passed, Stop::from(error))),
    }
  }
}
