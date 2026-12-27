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

//! The escaping of `docs/design/cli.md` section 8.1, applied where text reaches a terminal: every line of text mode
//! and every line on standard error. The control characters of Unicode category `Cc` and the characters of the
//! property `Bidi_Control` are written as `\u{…}`, the form of `char::escape_unicode`, so that no escape sequence or
//! bidirectional control reaches the terminal (CVE-2021-42574). Every other character, the backslash included, is
//! written as it is. A JSON document is not escaped this way: its strings follow RFC 8259.

use std::fmt::Write;

use crate::constants::layout::BIDIRECTIONAL_CONTROLS;
use crate::constants::program::LINE_FEED;

/// `line` escaped, followed by its line feed.
pub(crate) fn escaped_line(line: &str) -> String {
  let mut escaped = String::with_capacity(line.len().saturating_add(LINE_FEED.len()));
  for character in line.chars() {
    if character.is_control() || BIDIRECTIONAL_CONTROLS.contains(&character) {
      let _infallible = write!(escaped, "{}", character.escape_unicode());
    } else {
      escaped.push(character);
    }
  }
  escaped.push_str(LINE_FEED);
  escaped
}
