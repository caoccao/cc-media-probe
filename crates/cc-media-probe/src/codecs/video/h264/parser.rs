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
//! three representations of H.264 of plan section 4.3, and the state of the reader, which reads a configuration record,
//! or walks a stream's own data, length-prefixed NAL units or a start-code byte stream, to its first coded slice,
//! reading each parameter set before it. As the maintainer chose at plan Phase 4, task 8, the record is the header of a
//! stream that has one, with the first picture's activation once the container has a sample to read it from
//! (`combine`), and a byte stream's first access unit is its header, which starts after its first sequence parameter
//! set.

use super::activation::Activation;
use super::constants::{CHARGE, SEQUENCE_PARAMETER_SET, UNIT_HEADER_BYTES};
use super::links::MessageScan;
use super::sequence::Sequence;
use super::slice::SliceFields;
use super::storage::Sets;
use super::unit::UnitHeader;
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
  /// Any sample entry of a track that may link a parameter-set track whose sets the probe did not read, or whose
  /// references it did not read in full (`api.md` section 11.5, "A linked parameter-set track"): a set of that track
  /// may replace the record's of its identifier, or answer a link that no set read answers (the review of revision
  /// 241).
  LinkedTrack,
}

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// The `AVCDecoderConfigurationRecord` of an `avcC` box, Matroska's private data or an FLV sequence header, of a
  /// stream of `Binding`.
  ConfigurationRecord(Binding),
  /// The length-prefixed NAL units of a sample, a Matroska frame or an FLV packet, each length of `length_size`
  /// bytes, 1, 2 or 4, beside the chroma formats of the record's sequence parameter sets, as the record's reader noted
  /// them (`H264Header::note_chroma`).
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
  /// Holding a byte stream's parameter set or first SEI NAL unit until its end shows, or its first coded slice until
  /// the first fields of its header are read.
  Holding,
  /// Reading the first coded slice of length-prefixed NAL units byte by byte, after its header byte, to the first
  /// fields of its header.
  Slice,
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

/// What a byte stream's walk established of the bytes before its own (`api.md` section 11.5; the reviews of revisions
/// 227, 230 and 232 of plan Phase 4, task 8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Beginning {
  /// Whether the stream's first start code follows other bytes than zero bytes, or its first unit is one that section
  /// 7.4.1.2.3 places after another, of its access unit or its sequence parameter set, which came before the walk's
  /// bytes: the walk began within a unit or an access unit, after sets that it could not read, so that its own sets
  /// need not be every candidate of the first picture.
  pub(super) within: bool,
  /// Whether the walk met a unit other than those that section 7.4.1.2.3 places after the first VCL NAL unit of the
  /// primary coded picture of their access unit, so that the unit that a later one follows lies within the walk's
  /// bytes, where the stream conforms, and the later one shows nothing of the bytes before them.
  pub(super) anchored: bool,
}

/// What the reader of an H.264 header established, and where it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
  /// What the walk read of the first picture's activation (part 8b).
  pub(crate) activation: Activation,
  /// The reading of the first coded slice's header, kept between calls, so that no byte is read twice (the review of
  /// revision 223 of plan Phase 4, task 8).
  pub(super) slice: SliceFields,
  /// The scan of the first message's `payloadType` and `payloadSize` of a sample's first SEI NAL unit, kept between
  /// calls, so that no byte is read twice (the review of revision 226 of plan Phase 4, task 8).
  pub(super) message: MessageScan,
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
  /// What a byte stream's walk established of the bytes before its own.
  pub(super) beginning: Beginning,
  /// The header of the NAL unit at the walk's place, whose byte the walk judged before it waited for the unit's bytes:
  /// the next call passes over the byte unexamined and takes the unit's header from here, judging it no more, and so
  /// does a byte stream's walk that holds the unit, and the reading of a parameter set or an SEI NAL unit, which reads
  /// its payload after it (the reviews of revisions 218, 219, 223 and 224 of plan Phase 4, task 8).
  pub(super) judged: Option<UnitHeader>,
  /// The header of the unit that a sample's walk passes over, or a record's walk at a sequence parameter set extension,
  /// which counts once the unit is passed whole, its length lying within the sample or the record: its `nal_ref_idc`
  /// is judged then, and an access unit delimiter starts the access unit again, so that a length that runs past the
  /// end, which a stream may show only later, leaves both as they were, however the bytes came (the fuzz runs of
  /// revisions 223 and 226 of plan Phase 4, task 8; the review of revision 226).
  pub(super) passing: Option<UnitHeader>,
  /// In packet mode, where the walk resumes; a stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
  /// The `nal_unit_type` of the last unit whose header the walk judged, which a sequence parameter set extension must
  /// be the next unit after, where it is a sequence parameter set (section 7.4.1.2.3; the maintainer's choice at the
  /// review of revision 240 of plan Phase 4, task 8).
  pub(super) previous: Option<u8>,
}

impl H264Header {
  /// The same state for `format`, which the mapping reads even where no call came, so that a stream that the end of
  /// the input left without a call keeps what one call would have kept.
  fn with_format(mut self, format: Format) -> Self {
    self.format = Some(format);
    self
  }

  /// Whether the header is a configuration record's beside a linked parameter-set track that the probe did not read,
  /// whose sets may replace the record's or answer a link that none read answers (`Binding::LinkedTrack`).
  pub(super) fn linked(&self) -> bool {
    self.format == Some(Format::ConfigurationRecord(Binding::LinkedTrack))
  }

  /// Notes the chroma format of the record's sequence parameter set `set` in `chroma`, beside which the record's
  /// picture parameter sets are read, and a sample's that name no set of the sample: none beside a linked track, where
  /// the set that a picture parameter set names may be another of its identifier, 4:4:4 or not (section 7.3.2.2; the
  /// review of revision 242 of plan Phase 4, task 8).
  pub(super) fn note_chroma(&self, chroma: &mut Chroma, set: &Sequence) {
    if !self.linked() {
      chroma.note(set);
    }
  }

  /// Whether the walk read its data from the start, so that its own sets are every candidate of the first picture
  /// beside a configuration record's: a byte stream whose first start code follows other bytes than zero bytes, or
  /// whose first unit is one that section 7.4.1.2.3 places after another, began within a unit or an access unit, and
  /// one that passed coded slices over before its first sequence parameter set began within a sequence, whose sets came
  /// before its bytes (`api.md` section 11.5; the reviews of revisions 227, 229, 230 and 232 of plan Phase 4, task 8).
  pub(super) fn read_from_start(&self) -> bool {
    !self.beginning.within && self.slices == 0
  }

  /// Notes the unit of `unit_header`, whose header the walk judged now, as the last, and refuses a sequence parameter
  /// set extension that is not the next unit after a sequence parameter set (section 7.4.1.2.3), at its header:
  /// wherever the walk judged the unit before it, before or after any SEI NAL unit, and as a sample's first unit, since
  /// no access unit starts with one, while a byte stream's first unit shows that the walk began within its access unit
  /// (`lead`; the maintainer's choice at the review of revision 240 of plan Phase 4, task 8).
  pub(super) fn follow(&mut self, unit_header: UnitHeader) -> Result<(), Stop> {
    let previous = self.previous.replace(unit_header.unit_type);
    let sample = matches!(self.format, Some(Format::LengthPrefixed { .. }));
    let after_set = previous.map_or(!sample, |previous| previous == SEQUENCE_PARAMETER_SET);
    if unit_header.follows_sequence() && !after_set {
      return Err(Stop::Malformed);
    }
    Ok(())
  }

  /// Whether the walk read a sequence parameter set, kept or not, after which a byte stream's walk holds the next coded
  /// slice as the first picture's.
  pub(super) fn sequence_read(&self) -> bool {
    self.sets.sequence_count > 0 || self.sets.omitted_sequences > 0
  }

  /// Whether a byte stream's walk read every set before its buffering-period message: it read the stream from its start
  /// and a sequence parameter set, after which it passes no coded slice over and no unit that section 7.4.1.2.3 places
  /// after another leads it, so that nothing later shows that the stream began within a sequence (`api.md` section
  /// 11.5; the review of revision 234 of plan Phase 4, task 8).
  pub(super) fn message_sets_read(&self) -> bool {
    self.read_from_start() && self.sequence_read()
  }

  /// Returns to `before`, a copy of this state from before a reading that is not to stand, whose sets the room still
  /// holds, since a state keeps a set after those that its counts name (`storage`).
  pub(super) fn rewind(&mut self, mut before: Self) {
    self.hand_over(&mut before);
    *self = before;
  }

  /// Ends the reading at `stage`, keeping no place, so that a header keeps what it read whatever the deliveries were.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.zeros, self.unit_end, self.resume) = (stage, 0, 0, 0, 0);
    (self.escaped, self.extensions, self.judged, self.previous) = (false, 0, None, None);
    (self.passing, self.slice, self.message) = (None, SliceFields::default(), MessageScan::default());
  }
}

impl Fields for H264Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn initial(format: Format) -> Self {
    Self::default().with_format(format)
  }

  /// The details' fields: the record's, the sets kept or counted, the coded slices that a byte stream passed over, and
  /// the activation, its buffering-period message's identifier among it before a slice, which the details give too, so
  /// that a sample of the message alone keeps it for the step that combines it with its record (the reviews of
  /// revisions 215 and 227 of plan Phase 4, task 8).
  fn has_fields(&self) -> bool {
    self.record != H264ConfigurationRecordValues::default()
      || self.sets.sequence_count > 0
      || self.sets.picture_count > 0
      || self.sets.omitted_sequences > 0
      || self.sets.omitted_pictures > 0
      || self.slices > 0
      || self.activation.picture.is_some()
      || self.activation.buffering_period().is_some()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  /// The room of the sets that the walk of a stream's own data keeps (`Sets::reserve`): a configuration record's walk
  /// keeps none, since the details read the record's sets again from its bytes.
  fn reserve(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    match self.format {
      Some(Format::ConfigurationRecord(_)) => Ok(()),
      _ => self.sets.reserve(budget),
    }
  }

  fn release(&mut self, budget: &mut Budget) {
    self.sets.release(budget);
  }

  fn hand_over(&mut self, to: &mut Self) {
    self.sets.hand_over(&mut to.sets);
  }

  /// A sample is the header of no stream alone, since its stream has a configuration record: the step of `combine`
  /// tells how the header ended, and marks the limit that ended it.
  fn concludes(format: Format) -> bool {
    !matches!(format, Format::LengthPrefixed { .. })
  }

  /// A walk that a delimiter, another unit that starts an access unit, the end of a sequence or of the stream, or a
  /// coded slice after a unit of types 20 to 23 ended at the end of its first access unit, before any slice, the access
  /// unit's picture one of the units that Table 7-1 classes VCL in some annex that the walk passed over, whose syntax
  /// no row parses (plan section 4.3), so that a later version may read further, whether or not it read an SEI NAL
  /// unit: the walk of a stream's own data ends before its slice nowhere else, while a record's reader, which reads no
  /// slice, ends at no access unit (the maintainer's choices at the reviews of revisions 235, 237 and 238 of plan Phase
  /// 4, task 8).
  fn partial(&self) -> bool {
    let record = matches!(self.format, Some(Format::ConfigurationRecord(_)));
    self.stage == Stage::Done && self.activation.picture.is_none() && !record
  }

  fn packet_offset(&self) -> Option<usize> {
    match self.stage {
      Stage::Start | Stage::Done | Stage::Stopped => None,
      _ => Some(self.resume),
    }
  }

  /// A byte stream's parameter set held while its end is searched for: the bytes of it scanned, which the next call
  /// passes over unexamined; or the header byte of a unit judged before a wait for the unit's bytes, with the bytes of
  /// a sample's first SEI NAL unit scanned after it.
  fn held_examined(&self) -> usize {
    if self.stage == Stage::Holding {
      self.remaining
    } else if self.judged.is_some() {
      UNIT_HEADER_BYTES.saturating_add(self.message.scanned())
    } else {
      0
    }
  }

  /// A packet's walk starts afresh from its first byte, whatever the last packet left, as a parameter set that its end
  /// cut, since units are never concatenated across packets (the review of revision 216 of plan Phase 4, task 8).
  fn next_packet(&self) -> Self {
    self.format.map_or_else(|| self.clone(), Self::initial)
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
    _stream: usize,
  ) -> Result<Mapped, Limit> {
    super::map::mapped(self, ending, bytes, budget)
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
