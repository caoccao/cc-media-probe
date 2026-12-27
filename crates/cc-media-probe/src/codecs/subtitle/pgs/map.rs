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

//! `thescorpius-pgs`, "Presentation Composition Segment", with the field guide's section 5.9: the canvas of a PGS
//! stream is the video's size, which each composition states, and its details keep the segment's fields.

use super::PgsHeader;
use super::constants::{COMPOSITION_STATE, COMPOSITION_STATES, PALETTE_UPDATE_FLAG, PALETTE_UPDATE_FLAGS, VIDEO_SIZE};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, MapHeader};
use crate::codecs::{CodecFinding, SubtitleHeader};
use crate::details::{CodecDetails, PgsDetails};
use crate::input::Budget;
use crate::model::{Provenance, Size};

impl MapHeader for PgsHeader {
  type Output = SubtitleHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    _budget: Option<&mut Budget>,
  ) -> Result<SubtitleHeader, Limit> {
    let values = self.values.0;
    if values
      .composition_state
      .is_some_and(|state| !COMPOSITION_STATES.contains(&state))
    {
      findings.push(COMPOSITION_STATE);
    }
    if values
      .palette_update_flag
      .is_some_and(|flag| !PALETTE_UPDATE_FLAGS.contains(&flag))
    {
      findings.push(PALETTE_UPDATE_FLAG);
    }
    let size = values.video_width.zip(values.video_height);
    if size.is_some_and(|(width, height)| width == 0 || height == 0) {
      findings.push(VIDEO_SIZE);
    }
    let canvas = size.filter(|&(width, height)| width != 0 && height != 0);
    Ok(SubtitleHeader {
      text_encoding: None,
      canvas_size: canvas
        .and_then(|(width, height)| Size::new(u64::from(width), u64::from(height)))
        .map(|size| (size, Provenance::Bitstream)),
    })
  }
}

impl BuildDetails for PgsHeader {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::Pgs(PgsDetails::new(self.values.0, Vec::new())))
  }
}
