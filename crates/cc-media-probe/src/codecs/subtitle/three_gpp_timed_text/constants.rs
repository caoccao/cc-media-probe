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

//! 3GPP TS 26.245, sections 5.15 and 5.16: the boxes and values of a timed text sample description that its reader and
//! its mapping give meaning to, the continuation charge of the reader, and the findings of the mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the timed text reader (plan section 7.4): the description's fields and the place of its
/// fonts.
pub(super) const CHARGE: usize = 104;
/// The bytes of the description's fields before its boxes, from `displayFlags` (section 5.16).
pub(super) const FIELDS_LENGTH: usize = 30;
/// The type of the font table box.
pub(super) const FONT_TABLE_BOX: [u8; 4] = *b"ftab";
/// The bytes of `entry-count`, the fonts of the table.
pub(super) const ENTRY_COUNT: usize = 2;
/// The bytes of a font without a name: `font-ID` and `font-name-length`.
pub(super) const SHORTEST_FONT: usize = 3;
/// The bytes of a box's `size` and `type` (`iso-iec-14496-12.md`, the box header).
pub(super) const BOX_HEADER: u64 = 8;
/// The bytes of a box's `size`, `type` and `largesize`.
pub(super) const LARGE_BOX_HEADER: u64 = 16;
/// The `size` of a box that `largesize` gives the length of.
pub(super) const LARGE_SIZE: u32 = 1;
/// The `size` of a box that runs to the end of what holds it.
pub(super) const TO_THE_END: u32 = 0;
/// The justifications: left or top, centered, and right or bottom (section 5.16).
pub(super) const JUSTIFICATIONS: [i8; 3] = [0, 1, -1];

/// A justification that the specification does not list.
pub(super) const JUSTIFICATION: CodecFinding = CodecFinding::Warning(
  "three_gpp_timed_text.justification",
  "a justification of the timed text sample description is not 0, 1 or -1",
);
/// A default style of a range of characters, whose `startChar` and `endChar` "shall be zero in a sample description".
pub(super) const STYLE_RANGE: CodecFinding = CodecFinding::Warning(
  "three_gpp_timed_text.style_range",
  "the default style of the timed text sample description states a range of characters",
);
/// A description without the font table that "shall follow these fields".
pub(super) const FONT_TABLE: CodecFinding = CodecFinding::Warning(
  "three_gpp_timed_text.font_table",
  "the timed text sample description has no font table",
);
/// A default font that the table does not define, though it defines "the complete set of fonts used".
pub(super) const DEFAULT_FONT: CodecFinding = CodecFinding::Warning(
  "three_gpp_timed_text.default_font",
  "the default style of the timed text sample description names a font that its font table lacks",
);
