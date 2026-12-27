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

//! The characters of a WebVTT header text (WebVTT, sections 4.1 and 4.3) that the details' rules and the reader check.

/// The substring that begins a cue's timings and that no block of a header holds (section 4.1).
pub(crate) const ARROW: &str = "-->";
/// The characters that end a line (section 4.1).
pub(crate) const LINE_ENDS: [char; 2] = ['\r', '\n'];
/// The character between two lines of a style sheet.
pub(crate) const LINE_SEPARATOR: char = '\n';
/// The white space that separates two settings of a region, so that no identifier holds any (section 4.3).
pub(crate) const SETTING_SEPARATORS: [char; 5] = [' ', '\t', '\r', '\n', '\u{c}'];
/// The digit that adds nothing to a fraction.
pub(crate) const ZERO: u8 = b'0';
/// The last character of a WebVTT percentage.
pub(crate) const PERCENT: char = '%';
/// The character between the whole and the fractional digits of a WebVTT percentage.
pub(crate) const DECIMAL_POINT: char = '.';
/// The character between the two percentages of an anchor (section 4.3).
pub(crate) const ANCHOR_SEPARATOR: char = ',';
/// The largest percentage (section 6.2, "parse a percentage string").
pub(crate) const LARGEST_PERCENTAGE: u64 = 100;
/// The message of a region that holds no setting, or a value that no setting has.
#[cfg(feature = "serde")]
pub(crate) const REGION_MESSAGE: &str = "a WebVTT region holds a setting whose value the WebVTT syntax does not allow";
