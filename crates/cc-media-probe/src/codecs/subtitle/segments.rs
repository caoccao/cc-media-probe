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

//! The walk over the segments of a bitmap subtitle stream, which PGS and DVB subtitles share (R29, R36): each segment
//! opens with a header that states its length, and the first presentation or page composition segment gives the
//! stream's header, so that the segments before it are passed over by their lengths without being examined (plan
//! section 7.4, "Bound on repeated work"). Either framing waits at the start of a segment whose fields a delivery cut,
//! a stream releasing the bytes before it; a call whose allowance cut its bytes, and which passed bytes over, stops at
//! the next segment, as AV1's walk does. A segment that runs past the known end of its packet, or of a stream that
//! ended, is malformed at its length.
//!
//! A packet without a composition holds no header, and a later packet is read, with what this one established where
//! the codec says that it stands for the next, as a DVB display definition does.

use crate::codecs::reading::{Fields, Record, Stop};

/// What follows the part of a segment that a codec read.
pub(crate) enum Next {
  /// The rest of the segment, of this many bytes, which the walk passes over.
  Pass(usize),
  /// Nothing: the packet holds no segment from this place on.
  Ended,
  /// The segment was the composition, which gives the header.
  Done,
}

/// What a codec gives the walk: its segments' syntax and the fields that they give.
pub(crate) trait SegmentFields: Clone + Default + Eq {
  /// The representation of the segments.
  type Format: Copy;
  /// The continuation charge of the codec's reader (plan section 7.4), its fields with the walk's place.
  const CHARGE: usize;

  /// Reads what a packet, or a stream, holds before its first segment, by default nothing.
  fn open(_format: Self::Format, _record: &mut Record<'_>) -> Result<(), Stop> {
    Ok(())
  }

  /// Reads the segment at the record's place, from its first byte.
  fn segment(&mut self, format: Self::Format, record: &mut Record<'_>) -> Result<Next, Stop>;

  /// The fields that stand for the next packet, where this one held no composition, by default none.
  fn carried(&self) -> Self {
    Self::default()
  }
}

/// Where the walk is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Stage {
  /// Before the first segment of a packet or a stream.
  #[default]
  Start,
  /// At the start of a segment, or at the end of the packet.
  Between,
  /// Passing over the rest of a segment.
  Passing,
  /// The packet holds no composition, and the next goes on with the fields.
  Waiting,
  /// The composition is read.
  Done,
  /// The walk stopped at a malformed segment.
  Stopped,
}

/// What the walk of a stream established, and where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SegmentHeader<Values> {
  /// The fields read.
  pub(crate) values: Values,
  stage: Stage,
  /// The bytes of the current segment still to pass over.
  remaining: usize,
  /// In packet mode, where the walk resumes; a stream releases what it passed over, so the place is 0 there.
  resume: usize,
}

impl<Values: SegmentFields> SegmentHeader<Values> {
  /// Moves the walk to `stage` at the record's place, with `remaining` bytes to pass over.
  fn move_to(&mut self, stage: Stage, remaining: usize, record: &Record<'_>) {
    (self.stage, self.remaining, self.resume) = (stage, remaining, record.resume_offset());
  }

  /// Ends the walk at `stage`, keeping no place.
  fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.resume) = (stage, 0, 0);
  }

  /// Ends the walk at a malformed segment.
  fn fault(&mut self) -> Stop {
    self.end(Stage::Stopped);
    Stop::Malformed
  }

  /// The segments from the walk's place to the composition.
  fn walk(&mut self, format: Values::Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let mut passed = false;
    while matches!(self.stage, Stage::Between | Stage::Passing) {
      if self.stage == Stage::Passing {
        if record.beyond(record.position().saturating_add(self.remaining)) {
          return Err(self.fault());
        }
        let passing = record.pass(&mut self.remaining);
        self.resume = record.resume_offset();
        passed = passing? || passed;
        self.stage = Stage::Between;
      }
      if !record.has_more()? {
        return Err(self.at_the_end(record));
      }
      if passed && record.is_cut() {
        return Err(Stop::Resume(None));
      }
      let start = record.reader.clone();
      match self.values.segment(format, record) {
        Ok(Next::Pass(rest)) => self.move_to(Stage::Passing, rest, record),
        Ok(Next::Ended) => return Err(self.without_composition(record)),
        Ok(Next::Done) => self.end(Stage::Done),
        Err(Stop::Short(total)) => return Err(record.wait_at(start, total)),
        Err(Stop::Hold(total)) => return Err(record.hold_at(start, total)),
        Err(Stop::Malformed) => return Err(self.fault()),
        Err(stop) => return Err(stop),
      }
    }
    if self.stage == Stage::Waiting {
      return Err(Stop::Resume(Some(record.after_all())));
    }
    Ok(())
  }

  /// The end of the bytes, between two segments: of a stream, which can only lack bytes there, or of a packet without a
  /// composition.
  fn at_the_end(&mut self, record: &Record<'_>) -> Stop {
    if record.is_stream() {
      Stop::Short(record.position().saturating_add(1))
    } else {
      self.without_composition(record)
    }
  }

  /// A packet that holds no composition: the next is read with the fields that stand for it, where there are any, and
  /// afresh otherwise. A stream states no boundary after which another packet could begin, so one whose segments ended
  /// without a composition is malformed, and keeps nothing, as a VP8 stream's interframe is.
  fn without_composition(&mut self, record: &Record<'_>) -> Stop {
    if record.is_stream() {
      self.values = Values::default();
      return self.fault();
    }
    self.values = self.values.carried();
    if self.values == Values::default() {
      return Stop::Absent;
    }
    self.move_to(Stage::Waiting, 0, record);
    Stop::Resume(Some(record.after_all()))
  }
}

impl<Values: SegmentFields> Fields for SegmentHeader<Values> {
  type Format = Values::Format;
  const CHARGE: usize = Values::CHARGE;

  fn has_fields(&self) -> bool {
    self.values != Values::default()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    matches!(self.stage, Stage::Between | Stage::Passing | Stage::Waiting).then_some(self.resume)
  }

  /// A walk that passes a segment over needs only the bytes' length while it holds no byte after the segment, and one
  /// that waits for the next packet needs nothing of this one.
  fn needs_only_length(&self, available: usize) -> bool {
    self.stage == Stage::Waiting
      || (self.stage == Stage::Passing && available <= self.resume.saturating_add(self.remaining))
  }

  /// A packet's segments start afresh, with the fields that stand for it.
  fn next_packet(&self, _format: Values::Format) -> Self {
    SegmentHeader {
      values: self.values.carried(),
      ..SegmentHeader::default()
    }
  }

  /// Reads what comes before the first segment. A record without a byte shows none, not even where nothing comes before
  /// it, so that the walk begins with its first byte and an empty record leaves no trace, as in every other codec.
  fn read(&mut self, format: Values::Format, record: &mut Record<'_>) -> Result<(), Stop> {
    Values::open(format, record)?;
    if record.position() == 0 {
      record.reader.clone().byte()?;
    }
    self.move_to(Stage::Between, 0, record);
    Ok(())
  }

  fn suffix(&mut self, format: Values::Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.walk(format, record)
  }
}
