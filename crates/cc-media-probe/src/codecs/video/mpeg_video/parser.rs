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

//! ITU-T H.262, sections 6.2.2 and 6.3.1: the representations of MPEG video that a container hands over, the codec
//! that it names, and the header state of the reader, which walks the start codes to the sequence header and reads it
//! with its extensions.

use super::constants::CHARGE;
use super::scan::Scan;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, MapHeader, Record, Stop};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::mpeg_video::MpegVideoValues;
use crate::details::{CodecDetails, MpegVideoDetails};
use crate::input::Budget;

/// The codec that the container names for the stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Named {
  /// MPEG-1 video, as `V_MPEG1` or the object type 0x6A does.
  Mpeg1,
  /// MPEG-2 video, as `V_MPEG2` or the object types 0x60 to 0x65 do.
  Mpeg2,
  /// Either, as a code that both may stand under does, such as H.222.0's stream type 0x02, which may carry an MPEG-1
  /// constrained parameter stream.
  #[default]
  Either,
}

/// The representations of MPEG video (plan section 4.3), each with the codec that the container names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// A video sequence's bytes, a Matroska frame, an ISO sample or an AVI chunk in a packet, or a transport, program or
  /// raw stream of them, whose end shows nothing of the next start code.
  Sequence(Named),
  /// A container's configuration, an ISO decoder-specific information or Matroska private data, which holds the
  /// sequence header with its extensions whole, so that its end after the sequence header shows MPEG-1.
  Configuration(Named),
}

impl Format {
  /// The codec that the container names.
  pub(super) fn named(self) -> Named {
    match self {
      Self::Sequence(named) | Self::Configuration(named) => named,
    }
  }
}

/// The codec whose syntax the bitstream shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Version {
  /// No sequence extension follows the sequence header (section 6.3.1).
  Mpeg1,
  /// The sequence extension follows the sequence header at once.
  Mpeg2,
}

/// Where the walk is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
  /// Nothing read yet.
  #[default]
  Start,
  /// Searching the start codes for the sequence header's.
  Searching,
  /// The sequence header's start code is read: its fields follow from the walk's place.
  Header,
  /// The sequence extension's start code is read: its fields follow.
  SequenceExtension,
  /// The start code of an extension after the sequence extension is read: its identifier and fields follow.
  LaterExtension,
  /// After the sequence header or a structure after it: the search for the start code that follows.
  Trailing,
  /// The sequence header and its extensions are read.
  Done,
  /// The walk stopped at a malformed field.
  Stopped,
}

/// The extensions after the sequence extension that the walk read, each of which may come once (section 6.3.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Extensions {
  /// Whether the walk read the display extension.
  pub(super) display: bool,
  /// Whether the walk read the scalable extension.
  pub(super) scalable: bool,
}

/// What the reader of an MPEG video sequence header established, and where its walk is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MpegVideoHeader {
  /// The fields read.
  pub(crate) values: MpegVideoValues,
  /// The codec whose syntax the bitstream shows, where it shows one.
  pub(super) version: Option<Version>,
  /// The codec that the container names.
  pub(super) named: Named,
  /// Where the walk is.
  pub(super) stage: Stage,
  /// The search for the next start code.
  pub(super) scan: Scan,
  /// Whether the walk read a start code, before which a packet holds zero bytes alone.
  pub(super) started: bool,
  /// Whether the walk read a byte, which an empty record does not hold.
  pub(super) examined: bool,
  /// Whether zero bytes alone may come before the next start code after the header, as after a structure that the
  /// reader reads, whose `next_start_code()` allows nothing else.
  pub(super) aligned: bool,
  /// The extensions after the sequence extension that the walk read.
  pub(super) read: Extensions,
  /// In packet mode, where the walk resumes; a stream releases what it passed over, so the place is 0 there.
  pub(super) resume: usize,
}

impl MpegVideoHeader {
  /// Ends the walk at `stage`, keeping no place.
  pub(super) fn end(&mut self, stage: Stage) {
    (self.stage, self.scan, self.resume) = (stage, Scan::default(), 0);
  }
}

impl Fields for MpegVideoHeader {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.values != MpegVideoValues::default()
  }

  fn needs_prefix(&self) -> bool {
    self.stage == Stage::Start
  }

  fn packet_offset(&self) -> Option<usize> {
    matches!(
      self.stage,
      Stage::Searching | Stage::Header | Stage::SequenceExtension | Stage::LaterExtension | Stage::Trailing
    )
    .then_some(self.resume)
  }

  /// Nothing before the walk, which starts at the first byte, but the codec that the container names, which the mapping
  /// weighs.
  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    self.named = format.named();
    self.stage = Stage::Searching;
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The walk over the start codes to the sequence header, and the header with its extensions.
  fn suffix(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let result = self.walk(format, record);
    if matches!(result, Err(Stop::Malformed)) {
      self.end(Stage::Stopped);
    }
    result
  }
}

impl MapHeader for MpegVideoHeader {
  type Output = VideoHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    budget: Option<&mut Budget>,
  ) -> Result<VideoHeader, Limit> {
    super::map::sequence(self, findings, budget)
  }
}

impl BuildDetails for MpegVideoHeader {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::MpegVideo(MpegVideoDetails::new(self.values, Vec::new())))
  }
}
