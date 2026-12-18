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

//! ITU-T H.264, sections 7.3.1 and Annex B, and the committed description of ISO/IEC 14496-15, sections 2 and 4: the
//! three representations of H.264 of plan section 4.3, and the state of the reader, which reads a configuration
//! record, or walks a stream's own data, length-prefixed NAL units or a start-code byte stream, to its first coded slice,
//! reading each parameter set before it. As the maintainer chose at plan Phase 4, task 8, the record is the header of a
//! stream that has one, and a byte stream's first access unit is its header, which starts after its first sequence
//! parameter set.

use super::constants::{CHARGE, UNIT_HEADER_BYTES};
use super::storage::Sets;
use super::unit::Kind;
use crate::Limit;
use crate::codecs::reading::{Fields, MapHeader, Mapped, Record, Stop};
use crate::codecs::{Assembled, CodecFinding, VideoHeader};
use crate::details::h264::Chroma;
use crate::details::h264::H264ConfigurationRecordValues;
use crate::input::Budget;

/// Whether the parameter sets that a stream's first picture can activate sit in its configuration record alone, by its
/// binding (`api.md` section 11.5; the maintainer's choice at plan Phase 4, task 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Binding {
  /// The sample entries `avc1` and `avc2`, whose samples hold no parameter set (W3C ISO BMFF byte stream format).
  RecordOnly,
  /// `avc3`, `avc4`, Matroska's `V_MPEG4/ISO/AVC` and FLV, whose frames may hold parameter sets too.
  SamplesToo,
}

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// The `AVCDecoderConfigurationRecord` of an `avcC` box, Matroska's private data or an FLV sequence header, of a
  /// stream of `Binding`.
  ConfigurationRecord(Binding),
  /// The length-prefixed NAL units of a sample, a Matroska frame or an FLV packet, each length of `length_size`
  /// bytes, 1, 2 or 4, beside the chroma formats of the record's sequence parameter sets.
  LengthPrefixed {
    /// The bytes of each NAL unit's length.
    length_size: u8,
    /// The chroma formats of the record's sequence parameter sets.
    record: Chroma,
  },
  /// A start-code byte stream (Annex B): an AVI chunk, a transport or program stream's payload, or a raw file.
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
  /// The record's sequence parameter sets.
  Sequences,
  /// The record's count of picture parameter sets.
  PictureCount,
  /// The record's picture parameter sets.
  Pictures,
  /// After the record's picture parameter sets: its High-profile extension or its end.
  Extension,
  /// The extension's sequence parameter set extensions, passed over.
  Extensions,
  /// The bytes after the record, passed over and counted.
  Remainder,
  /// At the start of a NAL unit of a stream's own data, or searching a byte stream for one.
  Between,
  /// Passing over the rest of a length-prefixed NAL unit.
  Passing,
  /// Reading a byte stream's NAL unit header after its start code.
  Header,
  /// Holding a byte stream's parameter set until its end shows.
  Holding,
  /// The header is read.
  Done,
  /// The reader stopped at a malformed field or at another version.
  Stopped,
}

/// Which list of the record a parameter set belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum List {
  /// The sequence parameter sets.
  Sequences,
  /// The picture parameter sets.
  Pictures,
}

/// What the reader of an H.264 header established, and where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct H264Header {
  /// The representation, which the mapping reads.
  pub(crate) format: Option<Format>,
  /// The configuration record's fields.
  pub(crate) record: H264ConfigurationRecordValues,
  /// The record's parameter sets read whole, of each list, which the details read again from its bytes.
  pub(crate) record_sequences: u8,
  /// The record's picture parameter sets read whole.
  pub(crate) record_pictures: u8,
  /// The list whose next parameter set is malformed, which the details keep the prefix of.
  pub(crate) failed: Option<List>,
  /// The parameter sets of the stream's own data.
  pub(crate) sets: Sets,
  /// The coded slices that a byte stream passed over before its first sequence parameter set.
  pub(crate) slices: u32,
  /// Where the reader is.
  pub(super) stage: Stage,
  /// The record's sequence parameter set extensions passed over whole.
  pub(super) extensions: u8,
  /// The bytes of the current unit still to pass over, or, while holding a byte stream's unit, the bytes of it scanned.
  pub(super) remaining: usize,
  /// The zero bytes just scanned of a byte stream: while holding a unit, at most the two of a start code prefix, and
  /// while searching, at most the three of `0x000000`, which ends a unit.
  pub(super) zeros: u8,
  /// Whether the last bytes that a byte stream's search scanned are `0x000003`, after which a byte above `0x03` is
  /// malformed (section 7.4.1).
  pub(super) escaped: bool,
  /// While holding a byte stream's unit, its bytes through its last byte other than 0 scanned so far.
  pub(super) unit_end: usize,
  /// Whether a byte stream's walk met its first start code.
  pub(super) started: bool,
  /// The kind of the NAL unit at the walk's place, whose header byte the walk judged before it waited for the unit's
  /// bytes: the next call passes over the byte unexamined and takes the unit's kind from here, judging it no more (the
  /// reviews of revisions 218 and 219 of plan Phase 4, task 8).
  pub(super) judged: Option<Kind>,
  /// In packet mode, where the walk resumes; a stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
}

impl H264Header {
  /// The same state for `format`, which the mapping reads even where no call came, so that a stream that the end of
  /// the input left without a call keeps what one call would have kept.
  fn with_format(mut self, format: Format) -> Self {
    self.format = Some(format);
    self
  }

  /// Ends the reading at `stage`, keeping no place, so that a header keeps what it read whatever the deliveries were.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.zeros, self.unit_end, self.resume) = (stage, 0, 0, 0, 0);
    (self.escaped, self.extensions, self.judged) = (false, 0, None);
  }
}

impl Fields for H264Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn initial(format: Format) -> Self {
    Self::default().with_format(format)
  }

  /// The details' fields: the record's, the sets kept or counted, and the coded slices that a byte stream passed over,
  /// which the details give too (the review of revision 215 of plan Phase 4, task 8).
  fn has_fields(&self) -> bool {
    self.record != H264ConfigurationRecordValues::default()
      || self.sets.sequence_count > 0
      || self.sets.picture_count > 0
      || self.sets.omitted_sequences > 0
      || self.sets.omitted_pictures > 0
      || self.slices > 0
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    match self.stage {
      Stage::Start | Stage::Done | Stage::Stopped => None,
      _ => Some(self.resume),
    }
  }

  /// A byte stream's parameter set held while its end is searched for: the bytes of it scanned, which the next call
  /// passes over unexamined; or the header byte of a unit judged before a wait for the unit's bytes.
  fn held_examined(&self) -> usize {
    if self.stage == Stage::Holding {
      self.remaining
    } else if self.judged.is_some() {
      UNIT_HEADER_BYTES
    } else {
      0
    }
  }

  /// A packet's walk starts afresh from its first byte, whatever the last packet left, as a parameter set that its end
  /// cut, since units are never concatenated across packets (the review of revision 216 of plan Phase 4, task 8).
  fn next_packet(&self) -> Self {
    self.format.map_or(*self, Self::initial)
  }

  /// A walk that passes a unit over needs only the bytes' length while it holds no byte after the unit, and the bytes
  /// after the record, which are passed over and counted, need only their length (the review of revision 219 of plan
  /// Phase 4, task 8).
  fn needs_only_length(&self, available: usize) -> bool {
    match self.stage {
      Stage::Passing => available <= self.resume.saturating_add(self.remaining),
      Stage::Remainder => true,
      _ => false,
    }
  }

  /// The record's version, whose fixed fields its walk reads, or nothing for a stream's own data, whose walk starts at
  /// its first byte.
  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.format = Some(format);
    if matches!(format, Format::ConfigurationRecord(_)) {
      self.version(record)?;
      self.stage = Stage::Fixed;
    } else {
      self.stage = Stage::Between;
    }
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The record's parameter sets and its end, or the walk to the first coded slice.
  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = match format {
      Format::ConfigurationRecord(_) => self.record_walk(record),
      Format::LengthPrefixed {
        length_size,
        record: chroma,
      } => self.prefixed_walk(record, length_size, chroma),
      Format::ByteStream => self.stream_walk(record),
    };
    if matches!(result, Err(Stop::Malformed | Stop::Version)) {
      self.end(Stage::Stopped);
    }
    result
  }

  /// The details first, read again from the record's bytes where the header came from one, then the fields that they
  /// give: the mapping needs the record's parameter sets, which the parser does not keep.
  fn build(
    &self,
    ending: &Assembled<Self, ()>,
    bytes: &[u8],
    budget: &mut Budget,
    stream: usize,
  ) -> Result<Mapped, Limit> {
    super::map::mapped(self, ending, bytes, budget, stream)
  }
}

impl MapHeader for H264Header {
  type Output = VideoHeader;

  /// The fields of a header mapped without its details: none, since they come from the parameter sets that the
  /// details read again, through `build`.
  fn map(
    &self,
    _complete: bool,
    _findings: &mut Vec<CodecFinding>,
    _budget: Option<&mut Budget>,
  ) -> Result<VideoHeader, Limit> {
    Ok(VideoHeader::default())
  }
}
