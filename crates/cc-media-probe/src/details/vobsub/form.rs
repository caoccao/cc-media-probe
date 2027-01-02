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

//! The values that each field of a VobSub index text can have by itself (`ietf-draft-cellar-codec`, section 5.1), which
//! is all that the reader of the form asks of it, in a line alone as in its details (JSON guide section 8.14).

use super::VobSubSettingValues;
use super::constants::{COLOR_BYTES, COMMENT, LINE_ENDS, NAME_END, PALETTE_COLORS};

/// Whether the palette has its 16 colors, or none where the index states no palette.
pub(super) fn fits(palette: &[[u8; COLOR_BYTES]]) -> bool {
  palette.is_empty() || palette.len() == PALETTE_COLORS
}

/// Whether the name of a line begins no comment, and the name and the value are both of one line.
pub(super) fn setting_fits(values: &VobSubSettingValues) -> bool {
  let trimmed = |text: &str| !text.is_empty() && text.trim() == text && !text.contains(LINE_ENDS);
  values
    .name
    .as_deref()
    .is_none_or(|name| trimmed(name) && !name.starts_with(COMMENT) && !name.contains(NAME_END))
    && values.value.as_deref().is_none_or(trimmed)
}
