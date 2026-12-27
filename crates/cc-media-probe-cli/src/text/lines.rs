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

//! The lines of a block after its first (`docs/design/cli.md` section 8.1): two spaces, a label padded with spaces
//! to 13 characters, or followed by one space when it is longer, then the value; and a value's further lines.

use crate::constants::layout::{CONTINUATION, INDENT, LABEL_WIDTH};

/// The line of `label` and `value`.
pub(super) fn labeled(label: &str, value: &str) -> String {
  if label.chars().count() >= LABEL_WIDTH {
    format!("{INDENT}{label} {value}")
  } else {
    format!("{INDENT}{label:<LABEL_WIDTH$}{value}")
  }
}

/// A further line of a value that continues after its labeled line, such as a reason of an incomplete report.
pub(super) fn continued(value: &str) -> String {
  format!("{CONTINUATION}{value}")
}
