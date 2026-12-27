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

//! ETSI EN 300 743 V1.6.1, sections 5.1.3 and 7.2.1, with the field guide's section 5.9: the canvas of a DVB subtitle
//! stream is the display of its display definition segment, or 720 × 576 for a page composition without one.

use super::DvbSubtitleHeader;
use super::constants::{
  DEFAULT_DISPLAY, DISPLAY_SIZE, DISPLAY_WINDOW, LARGEST_DISPLAY, PAGE_STATE, RESERVED_PAGE_STATE,
};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, MapHeader};
use crate::codecs::{CodecFinding, SubtitleHeader};
use crate::details::dvb_subtitle::DvbSubtitleValues;
use crate::details::{CodecDetails, DvbSubtitleDetails};
use crate::input::Budget;
use crate::model::{Provenance, Size};

impl MapHeader for DvbSubtitleHeader {
  type Output = SubtitleHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    _budget: Option<&mut Budget>,
  ) -> Result<SubtitleHeader, Limit> {
    let values = self.values.0;
    if values.page_state == Some(RESERVED_PAGE_STATE) {
      findings.push(PAGE_STATE);
    }
    let canvas_size = if self.values.has_definition() {
      display(&values, findings).map(|size| (size, Provenance::Bitstream))
    } else if values.page_state.is_some() {
      let (width, height) = DEFAULT_DISPLAY;
      Size::new(width, height).map(|size| (size, Provenance::Declared))
    } else {
      None
    };
    Ok(SubtitleHeader {
      text_encoding: None,
      canvas_size,
    })
  }
}

/// The display of a display definition segment read whole, whose fields give each dimension less 1.
fn display(values: &DvbSubtitleValues, findings: &mut Vec<CodecFinding>) -> Option<Size> {
  let (width, height) = values.display_width.zip(values.display_height)?;
  let within = |minimum: Option<u16>, maximum: Option<u16>, last: u16| {
    minimum
      .zip(maximum)
      .is_none_or(|(minimum, maximum)| minimum <= maximum && maximum <= last)
  };
  let horizontal = within(
    values.display_window_horizontal_position_minimum,
    values.display_window_horizontal_position_maximum,
    width,
  );
  let vertical = within(
    values.display_window_vertical_position_minimum,
    values.display_window_vertical_position_maximum,
    height,
  );
  if !horizontal || !vertical {
    findings.push(DISPLAY_WINDOW);
  }
  if width > LARGEST_DISPLAY || height > LARGEST_DISPLAY {
    findings.push(DISPLAY_SIZE);
    return None;
  }
  Size::new(u64::from(width).saturating_add(1), u64::from(height).saturating_add(1))
}

impl BuildDetails for DvbSubtitleHeader {
  fn details(&self, _bytes: &[u8], _budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Ok(CodecDetails::DvbSubtitle(DvbSubtitleDetails::new(
      self.values.0,
      Vec::new(),
    )))
  }
}
