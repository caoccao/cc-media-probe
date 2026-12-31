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

//! Diagnostics for the 16-channel presentation of a TrueHD major sync (Dolby TrueHD high-level
//! bitstream description, sections 4.2 and 4.4). The JSON reader shares the channel mapping.

use super::constants::{SIXTEEN_CHANNEL_ASSIGNMENT, SIXTEEN_CHANNEL_COUNT, SIXTEEN_CHANNEL_MEANING};
use crate::codecs::CodecFinding;
use crate::details::channels::Kinds;
use crate::details::truehd::TrueHdValues;
use crate::details::truehd::immersive::Issue;

/// Keep the diagnostics of the channel mapping in the order in which the checks find them.
pub(super) fn immersive(values: &TrueHdValues, without_extra_meaning: bool, findings: &mut Vec<CodecFinding>) -> Kinds {
  crate::details::truehd::immersive::immersive(values, without_extra_meaning, |issue| {
    findings.push(issue.into());
  })
}

impl From<Issue> for CodecFinding {
  fn from(issue: Issue) -> Self {
    match issue {
      Issue::Assignment => SIXTEEN_CHANNEL_ASSIGNMENT,
      Issue::Count => SIXTEEN_CHANNEL_COUNT,
      Issue::Meaning => SIXTEEN_CHANNEL_MEANING,
    }
  }
}
