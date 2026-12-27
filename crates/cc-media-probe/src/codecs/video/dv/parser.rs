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

//! `iec-61834-2.md` and SMPTE ST 314: the representation of a DV frame that a container hands over, and the header
//! state of its reader, with the place of its walk over the frame's first DIF sequence.

use super::constants::CHARGE;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, MapHeader, Record, Stop};
use crate::codecs::{AudioHeader, CodecFinding, VideoHeader};
use crate::details::dv::DvValues;
use crate::details::{CodecDetails, DvDetails};
use crate::input::Budget;

/// The representation of a DV frame (plan section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// One frame from its first DIF block: an ISO or QuickTime sample, an AVI chunk of either type, or a raw stream of
  /// frames.
  Frame,
}

/// Where the walk over the frame's first DIF sequence is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// Passing over the bytes before the next block that the walk reads.
  Passing,
  /// At the start of the next block that the walk reads.
  Between,
  /// The last audio block is read.
  Done,
  /// The walk stopped at a malformed field or at a system that this version does not read.
  Stopped,
}

/// What the reader of a DV frame established, and where its walk is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DvHeader {
  /// The fields read.
  pub(crate) values: DvValues,
  /// Where the walk is.
  pub(super) stage: Stage,
  /// The blocks that the walk read: the header block, then the VAUX blocks and the audio blocks.
  pub(super) blocks: u8,
  /// The bytes still to pass over before the next block that the walk reads.
  pub(super) remaining: usize,
  /// In packet mode, where the walk resumes; a stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
}

impl DvHeader {
  /// Ends the walk at `stage`, keeping no place.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.remaining, self.resume) = (stage, 0, 0);
  }
}

impl Fields for DvHeader {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.values != DvValues::default()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    matches!(self.stage, Stage::Passing | Stage::Between).then_some(self.resume)
  }

  /// A walk that passes bytes over needs only the bytes' length while it holds no byte after them.
  fn needs_only_length(&self, available: usize) -> bool {
    self.stage == Stage::Passing && available <= self.resume.saturating_add(self.remaining)
  }

  /// The header block, from the frame's first byte.
  fn read(&mut self, _format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.header(record)
  }

  /// The walk over the blocks after the header block, to the last audio block.
  fn suffix(&mut self, _format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.walk(record).inspect_err(|stop| {
      if matches!(stop, Stop::Malformed | Stop::Version) {
        self.end(Stage::Stopped);
      }
    })
  }

  /// A frame whose first DIF sequence lacks a source or a source control pack, or holds those that a transmitting flag
  /// marks invalid, is partial by design (plan section 4.3; the review of revision 206 of plan Phase 4, task 7).
  fn partial(&self) -> bool {
    let values = &self.values;
    values.video_signal_type.is_none() || values.display_mode.is_none() || values.sampling_frequency.is_none()
  }
}

impl MapHeader for DvHeader {
  type Output = (VideoHeader, AudioHeader);

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<(VideoHeader, AudioHeader), Limit> {
    Ok(super::map::frame(&self.values, findings, budget.is_some()))
  }
}

impl BuildDetails for DvHeader {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::Dv(DvDetails::new(self.values, Vec::new())))
  }
}
