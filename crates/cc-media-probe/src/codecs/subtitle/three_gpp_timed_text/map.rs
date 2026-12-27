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

//! 3GPP TS 26.245, sections 5.7 and 5.16, with the field guide's section 5.8: a timed text sample description states
//! neither the encoding of its text, which each sample gives, nor the canvas, which is the track's region. Its
//! warnings name the values that the specification does not allow.

use super::ThreeGppTimedTextHeader;
use super::constants::{DEFAULT_FONT, FONT_TABLE, JUSTIFICATION, JUSTIFICATIONS, STYLE_RANGE};
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{CodecFinding, SubtitleHeader};
use crate::input::Budget;

impl MapHeader for ThreeGppTimedTextHeader {
  type Output = SubtitleHeader;

  fn map(
    &self,
    complete: bool,
    findings: &mut Vec<CodecFinding>,
    _budget: Option<&mut Budget>,
  ) -> Result<SubtitleHeader, Limit> {
    let values = &self.values;
    let justifications = [values.horizontal_justification, values.vertical_justification];
    if justifications
      .into_iter()
      .flatten()
      .any(|justification| !JUSTIFICATIONS.contains(&justification))
    {
      findings.push(JUSTIFICATION);
    }
    let range = [values.start_character, values.end_character];
    if range.into_iter().flatten().any(|character| character != 0) {
      findings.push(STYLE_RANGE);
    }
    if self.has_table && !self.has_default_font {
      findings.push(DEFAULT_FONT);
    }
    if complete && !self.has_table {
      findings.push(FONT_TABLE);
    }
    Ok(SubtitleHeader::default())
  }
}
