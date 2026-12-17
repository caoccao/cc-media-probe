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

//! ITU-T T.81, sections B.1.1, B.2.1, B.2.2, B.2.4, B.3 and B.5: the reader of a JPEG image's markers to its frame
//! header. The image begins with SOI; the table-specification and miscellaneous segments before the frame header,
//! DQT, DHT, DAC, DRI, COM and the application segments, are passed over by their lengths, APP0's JFIF version (ITU-T
//! T.871 section 6.3) and OpenDML polarity (OpenDML section 7.0) aside, which are read in the APP0 segment that
//! follows SOI at once alone, as both place it (the review of revision 208); the frame header of a
//! non-differential frame, or the DHP segment that has its syntax in a hierarchical image, is read whole. EOI before
//! any frame ends an image of tables alone, which holds no header, and a marker reserved for JPEG extensions one of a
//! version that this version does not read; any other marker there, a byte that begins none, a length too short for
//! itself or other than its segment's syntax fixes, DRI's 4 (Table B.7), DAC's even 2 + 2 × n (Table B.6) and the
//! frame header's 8 + 3 × `Nf` (Table B.2), and a segment that the record's known end cuts are malformed (the
//! maintainer's choice at the review of revision 206 of plan Phase 4, task 7, and the review of revision 207). The
//! frame header's bytes are held, in a stream or a packet whose length comes late, before any field within it is read,
//! so that every delivery stops where the whole does (plan section 7.4). A packet's known length shows a segment past
//! it malformed at the segment's length, and a packet whose length comes late holds the segment, as it holds all its
//! bytes to pass them over (the review of revision 208); in a stream a segment passed over is not held, so that its
//! payload takes no storage: the known end that cuts it, or cuts the APP0 fields read within it, shows it malformed
//! where the walk reaches that end, whatever the deliveries (the review of revision 207).
//!
//! The walk passes a segment's bytes over without examining them, in a stream piece by piece, and a call whose
//! allowance cut its bytes, and which passed bytes over, stops at the next marker, so that the work units pay for the
//! bytes read alone (plan section 7.4, "Work units"; the review of revision 206 of plan Phase 4, task 7). The walk keeps
//! its place at each marker byte and fill byte; a marker's code and its segment's fields that a delivery cuts are read
//! again from the code, a stream releasing the bytes before it.

use super::constants::{
  APPLICATION_SEGMENTS, APPLICATION_ZERO, AVI1_IDENTIFIER, COMPONENT_LENGTH, DEFINE_CONDITIONING,
  DEFINE_RESTART_INTERVAL, END_OF_IMAGE, FIXED_FRAME_HEADER, IDENTIFIER_LENGTH, JFIF_IDENTIFIER, JFIF_PAYLOAD,
  LARGEST_FRAME_HEADER, LENGTH_FIELD, MARKER, PASSED_SEGMENTS, RESTART_INTERVAL_LENGTH, START_OF_IMAGE,
};
use super::parser::{Components, MotionJpegHeader, Stage};
use crate::codecs::reading::{Record, Stop};
use crate::details::motion_jpeg::MotionJpegValues;
use crate::details::motion_jpeg::constants::{EXTENSION, EXTENSIONS, FRAME_MARKERS, HIERARCHICAL_PROGRESSION};

impl MotionJpegHeader {
  /// The walk from its place over the image's markers, to its frame header, and the frame header.
  pub(super) fn walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let mut passed = false;
    loop {
      match self.stage {
        Stage::Passing => {
          if record.beyond(record.position().saturating_add(self.remaining)) {
            return Err(Stop::Malformed);
          }
          let passing = record.pass(&mut self.remaining);
          self.resume = record.resume_offset();
          passed = passing? || passed;
          self.stage = Stage::Between;
        }
        Stage::Between => {
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          if next(record)? != MARKER {
            return Err(Stop::Malformed);
          }
          (self.stage, self.resume) = (Stage::Marked, record.resume_offset());
        }
        Stage::Marked => {
          let start = record.reader.clone();
          let code = next(record)?;
          if code == MARKER {
            // A fill byte (section B.1.1.2).
            self.resume = record.resume_offset();
            continue;
          }
          match self.marker(code, record) {
            Err(Stop::Short(total)) => return Err(record.wait_at(start, total)),
            // The frame header's hold waits at its code, keeping the walk's place (the review of revision 207).
            Err(Stop::Hold(total)) => return Err(record.hold_at(start, total)),
            result => result?,
          }
        }
        Stage::Start | Stage::Done | Stage::Stopped => return Ok(()),
      }
    }
  }

  /// The marker of `code`, and the segment that it begins: SOI first, then the frame header or a segment to pass over.
  fn marker(&mut self, code: u8, record: &mut Record<'_>) -> Result<(), Stop> {
    if code == 0 || (!self.opened && code != START_OF_IMAGE) {
      return Err(Stop::Malformed);
    }
    if !self.opened {
      (self.opened, self.stage, self.resume) = (true, Stage::Between, record.resume_offset());
      return Ok(());
    }
    if code == HIERARCHICAL_PROGRESSION || FRAME_MARKERS.contains(&code) {
      self.values.frame_marker = Some(code);
      frame(self, record)?;
      self.end(Stage::Done);
      return Ok(());
    }
    if code == EXTENSION || EXTENSIONS.contains(&code) {
      self.values.frame_marker = Some(code);
      return Err(Stop::Version);
    }
    if code == END_OF_IMAGE {
      return Err(Stop::Absent);
    }
    if !PASSED_SEGMENTS.contains(&code) && !APPLICATION_SEGMENTS.contains(&code) {
      return Err(Stop::Malformed);
    }
    let end = segment(&mut self.values, code, !self.segmented, record)?;
    self.segmented = true;
    let remaining = end.saturating_sub(record.position());
    (self.stage, self.remaining, self.resume) = (Stage::Passing, remaining, record.resume_offset());
    Ok(())
  }
}

/// The next byte, a wait for it keeping the walk's place.
fn next(record: &mut Record<'_>) -> Result<u8, Stop> {
  match record.reader.byte() {
    Ok(byte) => Ok(byte),
    Err(error) => match Stop::from(error) {
      Stop::Short(total) => Err(record.wait_at(record.reader.clone(), total)),
      stop => Err(stop),
    },
  }
}

/// The end of the segment whose length parameter comes next, from this call's first byte: a length too short for
/// itself, `shortest` at least, or one that `fits` refuses, is malformed.
fn extent(record: &mut Record<'_>, shortest: usize, fits: impl Fn(u16) -> bool) -> Result<(usize, u16), Stop> {
  let length: u16 = record.reader.big_endian()?; // Lp, Lq, Lh, La, Lr, Lc or Lf
  let end = usize::from(length)
    .checked_sub(LENGTH_FIELD)
    .map(|payload| record.position().saturating_add(payload));
  match end {
    Some(end) if usize::from(length) >= shortest && fits(length) => Ok((end, length)),
    _ => Err(Stop::Malformed),
  }
}

/// Reads a table-specification or miscellaneous segment's length, and in the `first` segment after SOI APP0's JFIF
/// version and OpenDML polarity, and gives the end of the segment, which the walk passes over to it.
fn segment(values: &mut MotionJpegValues, code: u8, first: bool, record: &mut Record<'_>) -> Result<usize, Stop> {
  let fits = |length: u16| match code {
    DEFINE_RESTART_INTERVAL => length == RESTART_INTERVAL_LENGTH,
    // An even length: 2 bytes of each conditioning table after the 2 of the length.
    DEFINE_CONDITIONING => length & 1 == 0,
    _ => true,
  };
  let (end, length) = extent(record, LENGTH_FIELD, fits)?;
  if !record.is_stream() {
    // A packet's known length shows a segment past it malformed at once, and a packet whose length comes late, whose
    // bytes it holds whole however the walk passes them over, waits for the segment's (the review of revision 208).
    if record.beyond(end) {
      return Err(Stop::Malformed);
    }
    record.hold_any(end)?;
  }
  if !first {
    return Ok(end);
  }
  match application_zero(values, code, length, record) {
    // The record's known end cuts the segment within the fields read.
    Err(Stop::Short(total)) if record.beyond(total) => Err(Stop::Malformed),
    result => result.map(|()| end),
  }
}

/// APP0's JFIF version and OpenDML polarity, where the segment of `code` and `length`, the first after SOI, is a JFIF
/// or an `AVI1` APP0 segment, which "shall immediately follow the SOI marker" (ITU-T T.871 section 6.3; OpenDML section
/// 7.0; the review of revision 208 of plan Phase 4, task 7).
fn application_zero(values: &mut MotionJpegValues, code: u8, length: u16, record: &mut Record<'_>) -> Result<(), Stop> {
  let payload = usize::from(length).saturating_sub(LENGTH_FIELD);
  if code == APPLICATION_ZERO && payload >= IDENTIFIER_LENGTH {
    let identifier = record.reader.array::<IDENTIFIER_LENGTH>()?; // identifier
    if identifier == AVI1_IDENTIFIER && payload > IDENTIFIER_LENGTH && values.field_polarity.is_none() {
      values.field_polarity = Some(record.reader.byte()?); // polarity
    } else if identifier == JFIF_IDENTIFIER
      && payload >= JFIF_PAYLOAD
      && values.interchange_format_version.is_none()
      && record.reader.byte()? == 0
    {
      values.interchange_format_version = Some(record.reader.big_endian()?); // version
    }
  }
  Ok(())
}

/// Reads a frame header, or a DHP segment, after its marker, each component specification whole, once the record holds
/// its bytes or shows its end: a length of no whole count of components, or past the largest of 255, is malformed at
/// once, as is a header past the record's known end (Table B.2; the review of revision 207).
fn frame(header: &mut MotionJpegHeader, record: &mut Record<'_>) -> Result<(), Stop> {
  let whole = |length: u16| {
    length <= LARGEST_FRAME_HEADER
      && usize::from(length)
        .checked_sub(FIXED_FRAME_HEADER)
        .is_some_and(|components| components.checked_rem(COMPONENT_LENGTH) == Some(0))
  };
  let (end, length) = extent(record, FIXED_FRAME_HEADER, whole)?;
  if record.beyond(end) {
    return Err(Stop::Malformed);
  }
  record.hold_any(end)?;
  let values = &mut header.values;
  values.sample_precision = Some(record.reader.byte()?); // P
  values.number_of_lines = Some(record.reader.big_endian()?); // Y
  values.samples_per_line = Some(record.reader.big_endian()?); // X
  let count = record.reader.byte()?; // Nf
  values.component_count = Some(count);
  if usize::from(length) != FIXED_FRAME_HEADER.saturating_add(COMPONENT_LENGTH.saturating_mul(usize::from(count))) {
    return Err(Stop::Malformed);
  }
  // A frame header that a delivery cut is read again from its first byte.
  let components = &mut header.components;
  *components = Components::default();
  for slot in components.entries.iter_mut().take(usize::from(count)) {
    *slot = record.reader.array::<COMPONENT_LENGTH>()?; // Ci, Hi and Vi, Tqi
    components.count = components.count.saturating_add(1);
  }
  Ok(())
}
