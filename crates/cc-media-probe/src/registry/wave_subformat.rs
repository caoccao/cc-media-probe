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

//! The WAVE format tag that the `SubFormat` GUID of an extensible WAVE format holds. Every format tag "has a
//! corresponding" `SubFormat` GUID (`microsoft-waveformatextensible`, remarks), and a tag's GUID inserts
//! the tag "into the XXXXXXXX part of the following template: {XXXXXXXX-0000-0010-8000-00AA00389B71}" (`rfc2361`
//! section 4), whose first field is a DWORD. So a GUID of the template whose first field fits 16 bits names the tag,
//! which the table of WAVE format tags reads. The same template holds a four-character code in that field, which is
//! no tag. No approved source gives another `SubFormat` GUID's value, so any other GUID names no codec.

use super::constants::{GUID_BYTES, TEMPLATE_TAIL};

/// The WAVE format tag that `guid`, as stored, holds, or `None` for a GUID that is not a tag's.
pub(crate) fn wave_format_tag(guid: &[u8; GUID_BYTES]) -> Option<u16> {
  let [tag_low, tag_high, upper_low, upper_high, tail @ ..] = guid;
  let in_template = *tail == TEMPLATE_TAIL && *upper_low == 0 && *upper_high == 0;
  in_template.then(|| u16::from_le_bytes([*tag_low, *tag_high]))
}
