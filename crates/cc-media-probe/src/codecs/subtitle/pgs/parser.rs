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

//! `thescorpius-pgs`, the introduction and "Presentation Composition Segment": the reader of the first presentation
//! composition segment of a PGS stream, which begins a display set and gives every field that the field guide lists
//! (the maintainer's choice at plan Phase 4, task 10). The segments before it, those of a set that a stream was joined
//! in, are passed over. A segment of a type that the description does not list, a composition too short for its fields
//! and one whose length its composition objects cannot fill are malformed. In Matroska a block holds the segments
//! without the header that a file gives each (`ietf-draft-cellar-codec`, section 5.5.2).

use super::constants::{
  CHARGE, COMPOSITION_LENGTH, CROPPED_OBJECT_LENGTH, END_OF_DISPLAY_SET, MAGIC, OBJECT_LENGTH,
  PRESENTATION_COMPOSITION, SEGMENT_TYPES, TIMESTAMPS,
};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::subtitle::segments::{Next, SegmentFields, SegmentHeader};
use crate::details::pgs::PgsValues;

/// The representation of a PGS stream (plan section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// Segments from their type: a Matroska block, or a packet of a transport stream.
  Segments,
  /// Segments from their magic number, with their timestamps, as a file holds them.
  File,
}

/// The fields of the first presentation composition segment of a PGS stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Composition(pub(crate) PgsValues);

/// What the reader of a PGS stream established.
pub(crate) type PgsHeader = SegmentHeader<Composition>;

impl SegmentFields for Composition {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn segment(&mut self, format: Format, record: &mut Record<'_>) -> Result<Next, Stop> {
    let Composition(values) = self;
    *values = PgsValues::default();
    if format == Format::File {
      record.require(MAGIC)?; // Magic Number
      record.reader.array::<TIMESTAMPS>()?; // PTS, DTS
    }
    let kind = record.reader.byte()?; // Segment Type
    if !SEGMENT_TYPES.contains(&kind) {
      return Err(Stop::Malformed);
    }
    let size = usize::from(record.reader.big_endian::<u16>()?); // Segment Size
    let end = record.position().saturating_add(size);
    if record.beyond(end) || (kind == END_OF_DISPLAY_SET && size != 0) {
      return Err(Stop::Malformed);
    }
    if kind != PRESENTATION_COMPOSITION {
      return Ok(Next::Pass(size));
    }
    let objects = size.checked_sub(COMPOSITION_LENGTH).ok_or(Stop::Malformed)?;
    record.hold_any(end)?;
    let reader = &mut record.reader;
    values.video_width = Some(reader.big_endian()?); // Width
    values.video_height = Some(reader.big_endian()?); // Height
    values.frame_rate_code = Some(reader.byte()?); // Frame Rate
    values.composition_number = Some(reader.big_endian()?); // Composition Number
    values.composition_state = Some(reader.byte()?); // Composition State
    values.palette_update_flag = Some(reader.byte()?); // Palette Update Flag
    values.palette_identifier = Some(reader.byte()?); // Palette ID
    let count = reader.byte()?; // Number of Composition Objects
    values.composition_object_count = Some(count);
    // Each object takes 8 bytes, and 8 more where it is cropped.
    let holds = |length: usize| length.saturating_mul(usize::from(count));
    let whole = objects.is_multiple_of(OBJECT_LENGTH);
    if whole && (holds(OBJECT_LENGTH)..=holds(CROPPED_OBJECT_LENGTH)).contains(&objects) {
      Ok(Next::Done)
    } else {
      Err(Stop::Malformed)
    }
  }
}
