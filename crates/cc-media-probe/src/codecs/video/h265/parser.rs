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

//! The committed description of ISO/IEC 14496-15, sections 3 and 4, and ITU-T H.265, Annex B: the three representations
//! of H.265 of plan section 4.3, and the state of the reader, which reads a decoder configuration record, or walks a
//! stream's own data, length-prefixed NAL units or a start-code byte stream, to its first coded slice, reading each
//! parameter set before it (`walk`). The record is the header of a stream that has one, as H.264's is, with the first
//! picture's activation once the container has a sample to read it from (`parameter_sets::combine`), and a byte
//! stream's first access unit is its header, which starts after its first sequence parameter set, or after the end of
//! a bitstream.

use super::access_unit::AccessUnit;
use super::activation::Activation;
use super::constants::CHARGE;
use super::slice::SliceFields;
use super::storage::Sets;
use super::unit::UnitHeader;
use crate::codecs::reading::{Fields, Record, Stop};
use crate::codecs::video::parameter_sets::data_walk::{Beginning, ByteStream};
use crate::codecs::video::parameter_sets::message::{Messages, ScannedMessages};
use crate::codecs::video::parameter_sets::record::{FieldBytes, UnitWalk};
use crate::codecs::video::parameter_sets::source::FromSets;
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
  /// The length-prefixed NAL units of a sample, a Matroska frame or an FLV packet, each length of `length_size` bytes,
  /// 1, 2 or 4.
  LengthPrefixed {
    /// The bytes of each NAL unit's length.
    length_size: u8,
  },
  /// A start-code byte stream (Annex B): a transport or program stream's payload, or a raw file.
  ByteStream,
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
  /// At the start of a NAL unit of a stream's own data, or searching a byte stream for one.
  Between,
  /// Passing over the rest of a sample's NAL unit.
  Passing,
  /// Scanning the messages of a sample's prefix SEI NAL unit.
  Message,
  /// Reading a byte stream's NAL unit header after its start code.
  Header,
  /// Holding a byte stream's parameter set until its end shows, or its first coded slice until the first fields of its
  /// header hold.
  Holding,
  /// Reading the first coded slice of a sample byte by byte, after its header, to the first fields of its own.
  Slice,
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
  /// The parameter sets of the stream's own data.
  pub(super) sets: Sets,
  /// The coded slices that a byte stream passed over before its first sequence parameter set, none of a bitstream that
  /// follows the end of another.
  pub(super) slices: u32,
  /// What the walk read of the first picture's activation.
  pub(super) activation: Activation,
  /// The two messages of the stream's own prefix SEI NAL units, since the last end of the pictures that such messages
  /// describe, with the scan of the unit at the walk's place.
  pub(super) messages: ScannedMessages,
  /// Those before the first such end, where one came: they describe the same pictures as the configuration record's,
  /// with which the details compare them, and like those count no more (the reviews of revisions 260 and 263 of plan
  /// Phase 4, task 9).
  pub(super) ended_messages: Option<Messages>,
  /// The reading of the first coded slice's header, kept between calls, so that no byte is read twice.
  pub(super) slice: SliceFields,
  /// Where the walk is within its access unit.
  pub(super) unit: AccessUnit,
  /// Where the scan of a byte stream is.
  pub(super) stream: ByteStream,
  /// What a byte stream's walk established of the bytes before its own, a coded picture before its first sequence
  /// parameter set, of whatever type and layer, among them.
  pub(super) beginning: Beginning,
  /// The header of the unit that a sample's walk passes over or scans, whose findings stand once the unit lies whole
  /// within the sample, or that of the prefix SEI NAL unit that a byte stream's walk scans, until the next start code.
  pub(super) passing: Option<UnitHeader>,
  /// The `NAL_unit_type` of the array at the walk's place, and its units still to read.
  pub(super) array: (u8, u16),
  /// Where the reader is.
  pub(super) stage: Stage,
  /// The bytes of the unit at the walk's place, once its length is read, or those of it still to read; 0 before; or,
  /// while holding a byte stream's unit, the bytes of its payload scanned.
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
    (self.passing, self.slice) = (None, SliceFields::default());
    self.messages.leave();
    (self.unit, self.stream) = (AccessUnit::default(), ByteStream::default());
    self.beginning.anchored = false;
  }
}

impl Fields for H265Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn initial(format: Format) -> Self {
    Self::default().with_format(format)
  }

  /// The details' fields: the record's, the sets kept or counted, the messages, the coded slices that a byte stream
  /// passed over, and the activation.
  fn has_fields(&self) -> bool {
    self.record != H265ConfigurationRecordValues::default()
      || !self.read_no_set()
      || !self.messages.kept.is_empty()
      || self.slices > 0
      || self.activation.picture.is_some()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    let ended = matches!(self.stage, Stage::Start | Stage::Done | Stage::Stopped);
    (!ended).then_some(self.resume)
  }

  /// A byte stream's unit held while its end is searched for, whose bytes scanned the next call passes over unexamined;
  /// or the header of a unit judged before a wait for the unit's bytes, or its first byte judged before a wait for the
  /// second.
  fn held_examined(&self) -> usize {
    if self.stage == Stage::Holding {
      self.remaining
    } else if self.judged.is_some() {
      Self::HEADER_BYTES
    } else if self.remaining > 0 {
      self.begun.count()
    } else {
      0
    }
  }

  /// The bytes after the record are counted, so that they need only their length, and so does a unit that the walk
  /// passes over while it holds no byte after the unit.
  fn needs_only_length(&self, available: usize) -> bool {
    match self.stage {
      Stage::Remainder => true,
      Stage::Passing => available <= self.resume.saturating_add(self.remaining),
      _ => false,
    }
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.format = Some(format);
    self.stage = match format {
      Format::ConfigurationRecord(_) => {
        self.version(record)?;
        Stage::Fixed
      }
      Format::LengthPrefixed { .. } => {
        self.unit = AccessUnit::started();
        Stage::Between
      }
      Format::ByteStream => Stage::Between,
    };
    self.resume = record.resume_offset();
    Ok(())
  }

  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match format {
      Format::ConfigurationRecord(_) => self.record_walk(record),
      Format::LengthPrefixed { length_size } => self.sample_walk(record, length_size),
      Format::ByteStream => self.stream_walk(record),
    };
    result.map_err(|stop| self.stopped(stop))
  }

  built_from_sets!();
}

header_of_sets!(
  H265Header,
  UnitHeader,
  super::constants::UNIT_HEADER_BYTES,
  crate::codecs::video::parameter_sets::source::mapped
);
