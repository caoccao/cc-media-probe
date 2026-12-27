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

//! ITU-T H.262, sections 6.2.1, 6.2.2 and 6.3.1: the walk over a video sequence's start codes to its sequence header.
//! A packet holds zero bytes alone before its first start code; a picture, a slice or a group of pictures before any
//! sequence header means that the packet holds none, and a later packet is read, while a stream, which a transport or
//! program stream may begin anywhere, passes every start code over to a later sequence header, within the budgets. A
//! configuration holds the sequence header at its first start code. User data, a sequence end and a sequence error are
//! passed over; an extension before any header is malformed in a packet, as are the reserved and the system start codes
//! anywhere. A stream releases each byte that the search passed, carrying the zero bytes of a prefix that it cut, and a
//! packet resumes the search where it stopped, as it does after the sequence header (the review of revision 206 of plan
//! Phase 4, task 7).

use super::constants::{EXTENSION, GROUP, PICTURE, SEQUENCE_END, SEQUENCE_ERROR, SEQUENCE_HEADER, SLICES, USER_DATA};
use super::parser::{Format, MpegVideoHeader, Stage};
use crate::codecs::reading::{Record, Stop};

impl MpegVideoHeader {
  /// The next start code of the walk, which it continues from one call to the next: a wait keeps its place, a stream
  /// releasing the bytes before it.
  pub(super) fn scanned(&mut self, record: &mut Record<'_>, zeros_only: bool) -> Result<Option<u8>, Stop> {
    match self.scan.next(record, zeros_only) {
      Err(Stop::Short(total)) => {
        self.resume = record.resume_offset();
        Err(Stop::Resume((!record.is_stream()).then_some(total)))
      }
      Err(Stop::Resume(total)) => {
        self.resume = record.resume_offset();
        Err(Stop::Resume(total))
      }
      scanned => scanned,
    }
  }

  /// The walk from its place to the sequence header, and the header with its extensions.
  pub(super) fn walk(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match self.stage {
        Stage::Searching => self.search(format, record)?,
        Stage::Header | Stage::SequenceExtension | Stage::LaterExtension => self.structure(record)?,
        Stage::Trailing => self.trailing(format, record)?,
        Stage::Start | Stage::Done | Stage::Stopped => return Ok(()),
      }
    }
  }

  /// The next start code of the search, which either ends it or is passed over.
  fn search(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let packet = !record.is_stream();
    let configuration = matches!(format, Format::Configuration(_));
    let zeros_only = !self.started && (packet || configuration);
    let scanned = self.scanned(record, zeros_only);
    if record.position() > 0 {
      self.examined = true;
    }
    let Some(code) = scanned? else {
      return if !self.examined && packet {
        // An empty packet holds no start code to read, as an empty packet of another codec holds no field.
        Err(Stop::Short(1))
      } else if configuration && self.examined {
        Err(Stop::Malformed)
      } else {
        Err(Stop::Absent)
      };
    };
    self.started = true;
    let picture = code == PICTURE || code == GROUP || SLICES.contains(&code);
    let passed = code == USER_DATA || code == SEQUENCE_ERROR || code == SEQUENCE_END;
    if code == SEQUENCE_HEADER {
      (self.stage, self.resume) = (Stage::Header, record.resume_offset());
      Ok(())
    } else if configuration {
      Err(Stop::Malformed)
    } else if picture && packet {
      Err(Stop::Absent)
    } else if picture || passed || (code == EXTENSION && !packet) {
      Ok(())
    } else {
      Err(Stop::Malformed)
    }
  }
}
