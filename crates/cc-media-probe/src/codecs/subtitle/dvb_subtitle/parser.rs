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

//! ETSI EN 300 743 V1.6.1, sections 4.8, 6.2, 7.2.0.1, 7.2.1 and 7.2.2: the reader of the first page composition
//! segment of a DVB subtitle stream, with the display definition segment ahead of it. A display set holds the
//! display definition first, where it has one, and the page composition next (section 4.8), so that a composition
//! without one means the default display and no picture is read (the maintainer's choice at plan Phase 4, task 10).
//!
//! Every other segment is passed over, "Segment types that are not recognized or supported shall be ignored", and so
//! are those of a page that the container does not name for the service, where it names any. An end of display set
//! segment ends what the display definition before it stood for. A display definition whose packet ends before the
//! composition stands for the next packet. The segments that change the fields read before them are held to their ends
//! first, so that one that runs past the end of a stream, malformed there, leaves the fields as they were, however the
//! bytes came. A segment longer than its fields is read as far as they go, since later
//! versions may extend a structure (section 7.2.0.2); one too short for them is malformed.

use super::constants::{
  CHARGE, COMPOSITION_LENGTH, DATA_IDENTIFIER, DEFINITION_LENGTH, DISPLAY_DEFINITION, END_OF_DATA_FIELD,
  END_OF_DISPLAY_SET, PAGE_COMPOSITION, PAGE_STATE_MASK, PAGE_STATE_SHIFT, SUBTITLE_STREAM_IDENTIFIER,
  SYNCHRONIZATION_BYTE, VERSION_SHIFT, WINDOW_FLAG, WINDOWED_DEFINITION_LENGTH,
};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::subtitle::segments::{Next, SegmentFields, SegmentHeader};
use crate::details::dvb_subtitle::DvbSubtitleValues;

/// The pages of the subtitle service that a stream's container names, in Matroska's private data or a transport
/// stream's subtitling descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pages {
  /// `composition_page_id`, the page of the service's own segments.
  pub(crate) composition: u16,
  /// `ancillary_page_id`, the page of the segments that services share.
  pub(crate) ancillary: u16,
}

/// How a container delivers the segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Framed {
  /// The segments alone, as a Matroska block holds them (`ietf-draft-cellar-codec`, section 5.7.2).
  Segments,
  /// `PES_data_field()`, as a transport stream's PES packet holds them (section 6.2).
  DataField,
}

/// The representation of a DVB subtitle stream (plan section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Format {
  /// How the container delivers the segments.
  pub(crate) framed: Framed,
  /// The pages of the service, where the container names them.
  pub(crate) pages: Option<Pages>,
}

impl Format {
  /// Whether a page composition segment of `page` is the service's.
  fn composes(self, page: u16) -> bool {
    self.pages.is_none_or(|pages| page == pages.composition)
  }

  /// Whether a segment of `page` belongs to the service, its own or shared with others.
  fn serves(self, page: u16) -> bool {
    self.composes(page) || self.pages.is_some_and(|pages| page == pages.ancillary)
  }
}

/// The fields of the first two segments of a DVB subtitle stream that give its header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Composition(pub(crate) DvbSubtitleValues);

/// What the reader of a DVB subtitle stream established.
pub(crate) type DvbSubtitleHeader = SegmentHeader<Composition>;

impl Composition {
  /// Whether the display definition segment was read whole.
  pub(super) fn has_definition(&self) -> bool {
    let Composition(values) = self;
    values.display_window_flag.is_some_and(|window| {
      values.display_height.is_some() && (!window || values.display_window_vertical_position_maximum.is_some())
    })
  }

  /// The fields of the display definition segment alone.
  fn definition(&self) -> Self {
    let Composition(values) = *self;
    Composition(DvbSubtitleValues {
      composition_page_identifier: None,
      page_time_out: None,
      page_version_number: None,
      page_state: None,
      ..values
    })
  }

  /// Reads the data of a display definition segment of `length` bytes.
  fn display(&mut self, length: usize, record: &mut Record<'_>) -> Result<(), Stop> {
    let Composition(values) = self;
    let reader = &mut record.reader;
    let packed = reader.byte()?;
    let window = packed & WINDOW_FLAG != 0;
    values.display_definition_version_number = Some(packed >> VERSION_SHIFT); // dds_version_number
    values.display_window_flag = Some(window); // display_window_flag
    if window && length < WINDOWED_DEFINITION_LENGTH {
      return Err(Stop::Malformed);
    }
    values.display_width = Some(reader.big_endian()?); // display_width
    values.display_height = Some(reader.big_endian()?); // display_height
    if window {
      // display_window_horizontal_position_minimum and the three after it
      values.display_window_horizontal_position_minimum = Some(reader.big_endian()?);
      values.display_window_horizontal_position_maximum = Some(reader.big_endian()?);
      values.display_window_vertical_position_minimum = Some(reader.big_endian()?);
      values.display_window_vertical_position_maximum = Some(reader.big_endian()?);
    }
    Ok(())
  }

  /// Reads the data of a page composition segment of `page`, before its regions.
  fn page(&mut self, page: u16, record: &mut Record<'_>) -> Result<(), Stop> {
    let Composition(values) = self;
    values.composition_page_identifier = Some(page); // page_id
    values.page_time_out = Some(record.reader.byte()?); // page_time_out
    let packed = record.reader.byte()?;
    values.page_version_number = Some(packed >> VERSION_SHIFT); // page_version_number
    values.page_state = Some((packed >> PAGE_STATE_SHIFT) & PAGE_STATE_MASK); // page_state
    Ok(())
  }
}

impl SegmentFields for Composition {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn open(format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    if format.framed == Framed::DataField {
      record.require(&[DATA_IDENTIFIER, SUBTITLE_STREAM_IDENTIFIER])?; // data_identifier, subtitle_stream_id
    }
    Ok(())
  }

  fn segment(&mut self, format: Format, record: &mut Record<'_>) -> Result<Next, Stop> {
    *self = self.definition();
    let first = record.reader.byte()?; // sync_byte, or end_of_PES_data_field_marker
    if first == END_OF_DATA_FIELD && format.framed == Framed::DataField {
      return Ok(Next::Ended);
    }
    if first != SYNCHRONIZATION_BYTE {
      return Err(Stop::Malformed);
    }
    let kind = record.reader.byte()?; // segment_type
    let page = record.reader.big_endian()?; // page_id
    let length = usize::from(record.reader.big_endian::<u16>()?); // segment_length
    let end = record.position().saturating_add(length);
    if record.beyond(end) {
      return Err(Stop::Malformed);
    }
    match kind {
      DISPLAY_DEFINITION if format.serves(page) => {
        if length < DEFINITION_LENGTH {
          return Err(Stop::Malformed);
        }
        record.hold_any(end)?;
        *self = Self::default();
        self.display(length, record)?;
      }
      PAGE_COMPOSITION if format.composes(page) => {
        if length < COMPOSITION_LENGTH {
          return Err(Stop::Malformed);
        }
        record.hold_any(end)?;
        self.page(page, record)?;
        return Ok(Next::Done);
      }
      END_OF_DISPLAY_SET if format.serves(page) => {
        record.hold_any(end)?;
        *self = Self::default();
      }
      _ => {}
    }
    Ok(Next::Pass(end.saturating_sub(record.position())))
  }

  /// A display definition read whole stands for the composition that follows it, in whichever packet it comes.
  fn carried(&self) -> Self {
    if self.has_definition() {
      self.definition()
    } else {
      Self::default()
    }
  }
}
