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

//! ITU-T H.266, Annex B: the state of the reader, which walks a start-code byte stream to its first coded slice, reading
//! each parameter set before it (`walk`). A byte stream's first access unit is its header, which starts after its first
//! sequence parameter set, or after the end of a bitstream, since a stream may be joined within one.

use super::constants::CHARGE;
use super::picture_header::{OwnHeader, PictureFields};
use super::sets::Sets;
use super::unit::UnitHeader;
use crate::Limit;
use crate::codecs::Assembled;
use crate::codecs::reading::{Fields, Mapped, Record, Stop};
use crate::codecs::video::parameter_sets::data_walk::{Beginning, ByteStream};
use crate::codecs::video::parameter_sets::header_of_sets;
use crate::codecs::video::parameter_sets::message::ScannedMessages;
use crate::codecs::video::parameter_sets::record::FieldBytes;
use crate::codecs::video::parameter_sets::source::mapped;
use crate::input::Budget;

/// The representations that a container hands over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// A start-code byte stream (Annex B): a transport stream's payload, or a raw file.
  ByteStream,
}

/// Where the reader is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// Searching for the next NAL unit.
  Between,
  /// Reading a NAL unit's header after its start code.
  Header,
  /// Holding a parameter set or a picture header until its end shows, or the first coded slice until the first fields
  /// of its header hold.
  Holding,
  /// The header is read.
  Done,
  /// The reader stopped at a malformed field.
  Stopped,
}

/// What the reader of an H.266 header established, and where it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct H266Header {
  /// The representation, which the mapping reads.
  pub(super) format: Option<Format>,
  /// The parameter sets of the stream.
  pub(super) sets: Sets,
  /// The coded slices passed over before the first sequence parameter set, none of a bitstream that follows the end of
  /// another.
  pub(super) slices: u32,
  /// The last picture header read in a unit of its own, which names the first slice's picture parameter set while no
  /// unit after it shows that its picture is another.
  pub(super) header: Option<OwnHeader>,
  /// That of the first picture, once its first slice came.
  pub(super) picture: Option<u32>,
  /// The two messages of the stream's prefix SEI NAL units, since the last end of the pictures that such messages
  /// describe, with the scan of the unit at the walk's place.
  pub(super) messages: ScannedMessages,
  /// Whether the unit that the walk passes over is a prefix SEI NAL unit, until the next start code.
  pub(super) supplemental: bool,
  /// The reading of the first coded slice's header, kept between calls, so that no byte is read twice.
  pub(super) slice: PictureFields,
  /// Where the scan of the byte stream is.
  pub(super) stream: ByteStream,
  /// What the walk established of the bytes before its own.
  pub(super) beginning: Beginning,
  /// Where the reader is.
  pub(super) stage: Stage,
  /// While holding a unit, the bytes of its payload scanned; 0 otherwise.
  pub(super) remaining: usize,
  /// The header of the unit held.
  pub(super) judged: Option<UnitHeader>,
  /// The bytes read of a unit's header at the walk's place, each judged as it came.
  pub(super) begun: FieldBytes,
  /// In packet mode, where the walk resumes; a stream releases what it read, so the place is 0 there.
  pub(super) resume: usize,
}

impl H266Header {
  /// The state of a header of `format`.
  fn with_format(mut self, format: Format) -> Self {
    self.format = Some(format);
    self
  }

  /// Ends the reading at `stage`, keeping no place, so that a header keeps what it read whatever the deliveries were.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.resume) = (stage, 0, 0);
    (self.judged, self.begun) = (None, FieldBytes::default());
    self.supplemental = false;
    self.messages.leave();
    (self.slice, self.stream, self.header) = (PictureFields::default(), ByteStream::default(), None);
    self.beginning.anchored = false;
  }
}

impl Fields for H266Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn initial(format: Format) -> Self {
    Self::default().with_format(format)
  }

  fn reserve(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    self.sets.reserve(budget)
  }

  fn release(&mut self, budget: &mut Budget) {
    self.sets.release(budget);
  }

  fn hand_over(&mut self, to: &mut Self) {
    self.sets.hand_over(&mut to.sets);
  }

  /// The details' fields: the sets kept or counted, the messages, the coded slices passed over, and the activation.
  fn has_fields(&self) -> bool {
    self.sets.any() || !self.messages.kept.is_empty() || self.slices > 0 || self.picture.is_some()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    let ended = matches!(self.stage, Stage::Start | Stage::Done | Stage::Stopped);
    (!ended).then_some(self.resume)
  }

  /// A unit held while its end is searched for, whose bytes scanned the next call passes over unexamined.
  fn held_examined(&self) -> usize {
    if self.stage == Stage::Holding {
      self.remaining
    } else {
      0
    }
  }

  fn needs_only_length(&self, _available: usize) -> bool {
    false
  }

  /// A packet's walk starts afresh from its first byte, whatever the last packet left, since units are never
  /// concatenated across packets.
  fn next_packet(&self) -> Self {
    self.format.map_or_else(|| self.clone(), Self::initial)
  }

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    (self.format, self.stage) = (Some(format), Stage::Between);
    self.resume = record.resume_offset();
    Ok(())
  }

  fn suffix(&mut self, _format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.stream_walk(record).inspect_err(|stop| {
      if matches!(stop, Stop::Malformed) {
        self.end(Stage::Stopped);
      }
    })
  }

  fn build(
    &self,
    ending: &Assembled<Self, ()>,
    bytes: &[u8],
    budget: &mut Budget,
    _stream: usize,
  ) -> Result<Mapped, Limit> {
    mapped(self, ending, bytes, budget)
  }
}

header_of_sets!(H266Header, UnitHeader, super::constants::UNIT_HEADER_BYTES);
