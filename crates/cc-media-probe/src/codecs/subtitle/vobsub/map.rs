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

//! `ietf-draft-cellar-codec`, section 5.1, with the field guide's section 5.9: the canvas of a VobSub stream is the
//! original frame size of its index.

use super::VobSubHeader;
use super::constants::{FRAME_SIZE, LINE, PALETTE_LINE};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{CodecFinding, SubtitleHeader};
use crate::input::Budget;
use crate::model::{Provenance, Size};

impl MapHeader for VobSubHeader {
  type Output = SubtitleHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    _budget: Option<&mut Budget>,
  ) -> Result<SubtitleHeader, Limit> {
    let index = &self.index;
    let size = index.values.frame_width.zip(index.values.frame_height);
    let canvas = size.filter(|&(width, height)| width != 0 && height != 0);
    if index.invalid_size || canvas != size {
      findings.push(FRAME_SIZE);
    }
    if index.invalid_palette {
      findings.push(PALETTE_LINE);
    }
    if index.left_out {
      findings.push(LINE);
    }
    Ok(SubtitleHeader {
      text_encoding: None,
      canvas_size: canvas
        .and_then(|(width, height)| Size::new(u64::from(width), u64::from(height)))
        .map(|size| (size, Provenance::Bitstream)),
    })
  }
}
