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

//! ITU-T T.81, Annex B: the representation of a JPEG image that a container hands over, a Motion JPEG frame or an
//! attached picture, and the header state of its reader, which keeps every component specification of the frame header
//! in place, with the place of its walk over the image's markers.

use super::constants::{CHARGE, COMPONENT_LENGTH, MARKER, MOST_COMPONENTS};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::motion_jpeg::constants::SAMPLING_FACTOR_BITS;
use crate::details::motion_jpeg::{MotionJpegComponentValues, MotionJpegValues};

/// The representation of a JPEG image (plan section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// One JPEG image from its SOI marker: a Matroska block, an ISO or QuickTime sample, or an AVI chunk, which may
  /// hold a second image after the first, or an attached picture.
  Image,
}

/// The component specifications of a frame header as read: `Ci`, `Hi` and `Vi` together, and `Tqi`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Components {
  /// The specifications read whole.
  pub(crate) count: u8,
  /// The specifications, the first `count` of them read.
  pub(crate) entries: [[u8; COMPONENT_LENGTH]; MOST_COMPONENTS],
}

impl Default for Components {
  fn default() -> Self {
    Self {
      count: 0,
      entries: [[0; COMPONENT_LENGTH]; MOST_COMPONENTS],
    }
  }
}

impl Components {
  /// The specifications read, in order.
  pub(crate) fn read(&self) -> &[[u8; COMPONENT_LENGTH]] {
    self.entries.get(..usize::from(self.count)).unwrap_or_default()
  }

  /// The fields of the details of a specification as read.
  pub(crate) fn values([identifier, factors, selector]: [u8; COMPONENT_LENGTH]) -> MotionJpegComponentValues {
    let (horizontal, vertical) = Self::factors(factors);
    MotionJpegComponentValues {
      identifier: Some(identifier),
      horizontal_sampling_factor: Some(horizontal),
      vertical_sampling_factor: Some(vertical),
      quantization_table_selector: Some(selector),
    }
  }

  /// The horizontal and the vertical sampling factor of a specification's byte of both, `Hi` and `Vi`.
  pub(crate) fn factors(factors: u8) -> (u8, u8) {
    let mask = (1 << SAMPLING_FACTOR_BITS) - 1;
    (factors >> SAMPLING_FACTOR_BITS, factors & mask)
  }
}

/// Where the walk over the image's markers is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// At a marker's first byte, X'FF'.
  Between,
  /// After a marker's X'FF', at a fill byte or at the marker's code.
  Marked,
  /// Passing over the rest of a segment.
  Passing,
  /// The frame header is read.
  Done,
  /// The walk stopped at a malformed field, at another version or before an image of tables alone.
  Stopped,
}

/// What the reader of a JPEG image established, and where its walk is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct JpegHeader {
  /// The fields read.
  pub(crate) values: MotionJpegValues,
  /// The component specifications read.
  pub(crate) components: Components,
  /// Where the walk is.
  pub(super) stage: Stage,
  /// Whether the walk read SOI.
  pub(super) opened: bool,
  /// Whether the walk passed a segment over after SOI, after which no APP0 segment is JFIF's or `AVI1`'s, which follow
  /// SOI at once.
  pub(super) segmented: bool,
  /// The bytes of the current segment still to pass over.
  pub(super) remaining: usize,
  /// In packet mode, where the walk resumes; a stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
}

impl JpegHeader {
  /// Whether the image's SOI marker was read, without which no byte shows a JPEG image.
  pub(crate) fn has_start(&self) -> bool {
    self.opened
  }

  /// Ends the walk where it is, at a malformed field, at another version or before an image of tables alone.
  pub(crate) fn stop(&mut self) {
    self.end(Stage::Stopped);
  }

  /// Ends the walk at `stage`, keeping no place.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.resume) = (stage, 0, 0);
  }
}

impl Fields for JpegHeader {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.values != MotionJpegValues::default() || self.components.count > 0
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    matches!(self.stage, Stage::Between | Stage::Marked | Stage::Passing).then_some(self.resume)
  }

  /// A walk that passes a segment over needs only the bytes' length while it holds no byte after the segment.
  fn needs_only_length(&self, available: usize) -> bool {
    self.stage == Stage::Passing && available <= self.resume.saturating_add(self.remaining)
  }

  /// The image's first byte, the X'FF' of its first marker, which an empty record does not hold, so that the walk keeps
  /// no place before it reads a byte.
  fn read(&mut self, _format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    if record.reader.byte()? != MARKER {
      return Err(Stop::Malformed);
    }
    (self.stage, self.resume) = (Stage::Marked, record.resume_offset());
    Ok(())
  }

  /// The walk over the markers to the frame header, and the frame header.
  fn suffix(&mut self, _format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = self.walk(record);
    // A stream of images states no boundary between them, so an image in one that holds no frame leaves no later image
    // to read: the stream is malformed, and keeps nothing of the image, as a VP8 stream's interframe is.
    if record.is_stream() && matches!(result, Err(Stop::Absent)) {
      *self = Self::default();
      self.stop();
      return Err(Stop::Malformed);
    }
    if matches!(result, Err(Stop::Malformed | Stop::Version)) {
      self.end(Stage::Stopped);
    }
    result
  }
}
