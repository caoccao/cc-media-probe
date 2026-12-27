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

//! The lengths of a 3GPP timed text sample description's fields (3GPP TS 26.245, sections 5.15 and 5.16) that the
//! details' rules and the reader check.

/// The bytes of a color, red, green, blue and an alpha value of 8 bits each (sections 5.15 and 5.16).
pub(crate) const COLOR_LENGTH: usize = 4;
/// The most bytes of a font's name, whose length is a field of 8 bits (section 5.16).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LONGEST_FONT_NAME: usize = 255;
/// The most code units of a font's name in UTF-16, two bytes each after the byte-order mark's two.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LONGEST_UTF16_NAME: usize = 126;
/// The message of a font of the table that is not whole, or that holds its name twice.
#[cfg(feature = "serde")]
pub(crate) const FONT_MESSAGE: &str =
  "a font of a 3GPP timed text font table has an identifier and at most one form of its name, as text or as bytes";
