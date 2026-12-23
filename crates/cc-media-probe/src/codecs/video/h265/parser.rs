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

//! The committed description of ISO/IEC 14496-15, section 3: the representation of H.265 that part 9a reads, the
//! decoder configuration record, and the state of its reader. The record is the header of a stream that has one, as
//! H.264's is. The walk of a stream's own data is part 9b's.

use super::constants::CHARGE;
use super::unit::UnitHeader;
use crate::codecs::reading::{Fields, Record, Stop};
use crate::codecs::video::parameter_sets::record::{FieldBytes, UnitWalk};
use crate::codecs::video::parameter_sets::{built_from_sets, header_of_sets};
use crate::details::h265::H265ConfigurationRecordValues;

/// Whether the parameter sets that a stream's first picture can activate sit in its configuration record alone, by its
/// binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Binding {
  /// The sample entry `hvc1`, whose samples hold no parameter set (`mp4ra-sample-entries`).
  RecordOnly,
  /// `hev1`, Matroska's `V_MPEGH/ISO/HEVC` and FLV, whose frames may hold parameter sets too.
  SamplesToo,
}

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// The `HEVCDecoderConfigurationRecord` of an `hvcC` box, Matroska's private data or an FLV sequence header, of a
  /// stream of `Binding`.
  ConfigurationRecord(Binding),
}

/// Where the reader is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// The record's fixed fields after its version.
  Fixed,
  /// The header of the next array, to its count of units, or the end of the arrays.
  Array,
  /// The array's count of units.
  Count,
  /// The next NAL unit of the array.
  Unit,
  /// The bytes after the record, passed over and counted.
  Remainder,
  /// The header is read.
  Done,
  /// The reader stopped at a malformed field or at another version.
  Stopped,
}

/// What the reader of an H.265 header established, and where it is. The details and the mapping read the record's units
/// again from its bytes, so that the state keeps how many it read whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct H265Header {
  /// The representation, which the mapping reads.
  pub(super) format: Option<Format>,
  /// The configuration record's fields.
  pub(crate) record: H265ConfigurationRecordValues,
  /// The arrays whose headers were read.
  pub(super) arrays: u8,
  /// Whether the reserved bit of an array whose first byte was read, whole or not, is not 0.
  pub(super) reserved_array: bool,
  /// The NAL units read whole, of every array, in the record's order.
  pub(super) units: u32,
  /// Whether the unit after those read whole is a parameter set found malformed, whose fields before the fault the
  /// details keep.
  pub(super) failed: bool,
  /// The header of the unit after those read whole, where that is a parameter set too short for its syntax, which
  /// gives the header's warning and nothing more.
  pub(super) short: Option<UnitHeader>,
  /// The bytes after the record, passed over unread.
  pub(super) unread_bytes: u64,
  /// The `NAL_unit_type` of the array at the walk's place, and its units still to read.
  pub(super) array: (u8, u16),
  /// Where the reader is.
  pub(super) stage: Stage,
  /// The bytes of the unit at the walk's place, once its length is read; 0 before.
  pub(super) remaining: usize,
  /// The header of that unit, once the walk judged it before a wait for the unit's bytes.
  pub(super) judged: Option<UnitHeader>,
  /// The bytes read of an array's count of units, of a unit's length or of a unit's header at the walk's place, each
  /// judged as it came.
  pub(super) begun: FieldBytes,
  /// In packet mode, where the walk resumes; a stream releases what it read, so the place is 0 there.
  pub(super) resume: usize,
}

impl H265Header {
  /// The same state for `format`, which the mapping reads even where no call came.
  fn with_format(mut self, format: Format) -> Self {
    self.format = Some(format);
    self
  }

  /// `stop`, after which a malformed record, or one of another version, is read no more.
  fn stopped(&mut self, stop: Stop) -> Stop {
    if matches!(stop, Stop::Malformed | Stop::Version) {
      self.end(Stage::Stopped);
    }
    stop
  }

  /// Ends the reading at `stage`, keeping no place, so that a header keeps what it read whatever the deliveries were.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.resume) = (stage, 0, 0);
    (self.judged, self.array, self.begun) = (None, (0, 0), FieldBytes::default());
  }
}

impl Fields for H265Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn initial(format: Format) -> Self {
    Self::default().with_format(format)
  }

  fn has_fields(&self) -> bool {
    self.record != H265ConfigurationRecordValues::default()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    let ended = matches!(self.stage, Stage::Start | Stage::Done | Stage::Stopped);
    (!ended).then_some(self.resume)
  }

  /// The header of a unit judged before a wait for the unit's bytes, or its first byte judged before a wait for the
  /// second, which the next call passes over unexamined.
  fn held_examined(&self) -> usize {
    if self.judged.is_some() {
      Self::HEADER_BYTES
    } else if self.remaining > 0 {
      self.begun.count()
    } else {
      0
    }
  }

  /// The bytes after the record are counted, so that they need only their length.
  fn needs_only_length(&self, _available: usize) -> bool {
    self.stage == Stage::Remainder
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.format = Some(format);
    self.version(record)?;
    (self.stage, self.resume) = (Stage::Fixed, record.resume_offset());
    Ok(())
  }

  fn suffix(&mut self, _format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.record_walk(record).map_err(|stop| self.stopped(stop))
  }

  built_from_sets!(super::map::mapped);
}

header_of_sets!(H265Header, UnitHeader, super::constants::UNIT_HEADER_BYTES);
