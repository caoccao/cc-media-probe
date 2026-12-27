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

//! WebVTT, sections 4.1 and 4.3: the characters and names of a header text, the continuation charge of its reader, and
//! the finding of its mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the WebVTT reader (plan section 7.4): the places of the header's text, and the number of
/// its blocks.
pub(super) const CHARGE: usize = 80;
/// The byte order mark that may precede the signature.
pub(super) const BYTE_ORDER_MARK: &[u8] = &[0xef, 0xbb, 0xbf];
/// The signature, the string "WEBVTT".
pub(super) const SIGNATURE: &[u8] = b"WEBVTT";
/// The character between two lines of a style sheet as the details keep it, whatever terminators the text has.
pub(super) const LINE_SEPARATOR: char = '\n';
/// U+0020 SPACE, one of the two characters that may follow the signature on its line.
pub(super) const SPACE: u8 = b' ';
/// U+0009 CHARACTER TABULATION, the other.
pub(super) const TABULATION: u8 = b'\t';
/// The first line of a style block, before any white space.
pub(super) const STYLE: &str = "STYLE";
/// The first line of a region definition block, before any white space.
pub(super) const REGION: &str = "REGION";
/// The character between a region setting's name and its value.
pub(super) const SETTING_NAME_END: char = ':';
/// The name of the region identifier setting.
pub(super) const IDENTIFIER: &str = "id";
/// The name of the region width setting.
pub(super) const WIDTH: &str = "width";
/// The name of the region lines setting.
pub(super) const LINES: &str = "lines";
/// The name of the region anchor setting.
pub(super) const REGION_ANCHOR: &str = "regionanchor";
/// The name of the region viewport anchor setting.
pub(super) const VIEWPORT_ANCHOR: &str = "viewportanchor";
/// The name of the region scroll setting.
pub(super) const SCROLL: &str = "scroll";
/// The one value of the region scroll setting.
pub(super) const SCROLL_UP: &str = "up";

/// A region setting whose value its syntax does not allow, which a WebVTT parser passes over (section 6.2).
pub(super) const REGION_SETTING: CodecFinding = CodecFinding::Warning(
  "webvtt.region_setting",
  "a WebVTT region states a setting with a value that its syntax does not allow, so the setting is left out",
);
