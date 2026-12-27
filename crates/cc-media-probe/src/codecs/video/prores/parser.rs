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

//! SMPTE RDD 36, sections 5.1, 5.1.1 and 6.1.1: the representations of a ProRes frame that a container hands over,
//! and the header state of its reader.

use super::constants::CHARGE;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, MapHeader, Record, Stop};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::prores::ProResValues;
use crate::details::{CodecDetails, ProResDetails};
use crate::input::Budget;

/// The representations of a ProRes frame (plan section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// A frame as section 5.1 gives it, from `frame_size`: an ISO sample of a ProRes sample entry.
  Frame,
  /// A frame without `frame_size`, which the block's size gives, and without `frame_identifier`: a Matroska block
  /// (`ietf-draft-cellar-codec` 3.3.20).
  Block,
}

/// What the reader of a ProRes frame's header established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ProResHeader {
  /// The fields read.
  pub(crate) values: ProResValues,
}

impl Fields for ProResHeader {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    super::reader::frame(&mut self.values, format, record)
  }
}

impl MapHeader for ProResHeader {
  type Output = VideoHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit> {
    Ok(super::map::frame(&self.values, findings, budget.is_some()))
  }
}

impl BuildDetails for ProResHeader {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::ProRes(ProResDetails::new(self.values, Vec::new())))
  }
}
