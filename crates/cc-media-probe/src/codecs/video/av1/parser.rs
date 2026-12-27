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

//! AV1 Bitstream & Decoding Process Specification, version 1.0.0 with Errata 1, sections 5.2, 5.3, 5.5 and 7.5, and
//! the AV1 Codec ISO Media File Format Binding v1.3.0, sections 2.3 and 2.4: the reader of AV1's two representations
//! of plan section 4.3. A temporal unit of low-overhead OBUs, a Matroska block, an ISO sample or an IVF frame, is read
//! from its first OBU to its first sequence header, passing temporal delimiters, metadata, padding and reserved OBUs
//! over unread by their sizes; a frame, a frame header or a tile group before it means that the packet holds none, and
//! a later packet is read, while a raw stream of them, whose OBUs all state their sizes, passes that temporal unit's
//! frames over too and walks on to a later sequence header (the maintainer's choices at plan Phase 4, task 6). The
//! configuration record is read through its four fixed bytes, then the sequence header that is the first OBU of its
//! `configOBUs`, where there is one; the OBUs after it are not read.

use super::constants::CHARGE;
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::av1::constants::MOST_OPERATING_POINTS;
use crate::details::av1::{Av1CodecConfigurationValues, Av1OperatingPointValues, Av1Values};

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// Temporal units of OBUs in the low-overhead format, one in each packet, or a raw stream of them (sections 5.2 and
  /// 7.5; `aom-av1-isobmff` 2.4; `ietf-draft-cellar-codec` 3.3.1).
  TemporalUnits,
  /// The `AV1CodecConfigurationRecord`: an `av1C` box after its header, or Matroska's `V_AV1` private data
  /// (`aom-av1-isobmff` 2.3).
  ConfigurationRecord,
}

/// The fields that the details keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kept {
  /// The sequence header's fields with its OBU header's.
  pub(crate) values: Av1Values,
  /// The sequence header's operating points, in order.
  pub(crate) points: [Av1OperatingPointValues; MOST_OPERATING_POINTS],
  /// The configuration record's fixed fields.
  pub(crate) configuration: Av1CodecConfigurationValues,
}

/// Where the walk over the OBUs is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// Passing over the rest of an OBU.
  Passing,
  /// At the start of an OBU, or at the end of the packet or the record.
  Between,
  /// The sequence header is read, or the record holds none.
  Done,
  /// The walk stopped at a malformed field or at another version, before its end.
  Stopped,
}

/// What the reader of a sequence header established, and where its walk is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Av1Header {
  /// The fields that the details keep.
  pub(crate) kept: Kept,
  /// Where the walk is.
  pub(super) stage: Stage,
  /// The bytes of the current OBU still to pass over.
  pub(super) remaining: usize,
  /// In packet mode, where the walk resumes: after an OBU's header whose payload it passes over, or at the next OBU's
  /// start. A stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
}

impl Av1Header {
  /// Ends the walk, which keeps no place once it has ended, whatever the deliveries were.
  pub(super) fn finish(&mut self) {
    self.end(Stage::Done);
  }

  /// Ends the walk at `stage`, keeping no place.
  fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.resume) = (stage, 0, 0);
  }
}

impl Fields for Av1Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.kept != Kept::default()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    match self.stage {
      Stage::Passing | Stage::Between => Some(self.resume),
      Stage::Start | Stage::Done | Stage::Stopped => None,
    }
  }

  /// A walk that passes an OBU over needs only the bytes' length while it holds no byte after the OBU.
  fn needs_only_length(&self, available: usize) -> bool {
    self.stage == Stage::Passing && available <= self.resume.saturating_add(self.remaining)
  }

  /// The configuration record's fixed fields, or nothing for a temporal unit, whose walk starts at its first byte.
  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    if format == Format::ConfigurationRecord {
      let configuration = &mut self.kept.configuration;
      record.bits(crate::utilities::BitRemainder::default(), |bits| {
        super::configuration::record(configuration, bits)
      })?;
    }
    self.stage = Stage::Between;
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The walk over the OBUs to the first sequence header, or to the record's first OBU.
  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = self.walk(format, record);
    if matches!(result, Err(Stop::Malformed | Stop::Version)) {
      self.end(Stage::Stopped);
    }
    result
  }
}
