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

//! WebVTT, section 4.1, with the field guide's section 5.8: a WebVTT text is UTF-8, and its header states no canvas.

use super::WebVttHeader;
use super::constants::REGION_SETTING;
use crate::Limit;
use crate::codecs::reading::MapHeader;
use crate::codecs::{CodecFinding, SubtitleHeader};
use crate::input::Budget;
use crate::model::TextEncoding;

impl MapHeader for WebVttHeader {
  type Output = SubtitleHeader;

  fn map(
    &self,
    _complete: bool,
    findings: &mut Vec<CodecFinding>,
    _budget: Option<&mut Budget>,
  ) -> Result<SubtitleHeader, Limit> {
    if self.invalid_setting {
      findings.push(REGION_SETTING);
    }
    Ok(SubtitleHeader {
      text_encoding: Some(TextEncoding::Utf8),
      canvas_size: None,
    })
  }
}
