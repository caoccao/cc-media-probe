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

//! The input's name in text mode (`docs/design/cli.md` section 8.1): its display string, followed by a marker when
//! the path is not valid Unicode, since its display string then shows U+FFFD, which a real name can hold too.

use cc_media_probe::source::PortablePath;

use crate::constants::layout::LOSSY_MARKER;

/// The name of `input`, as every block's first line and every line of standard error that begins a message start.
pub(crate) fn name(input: &PortablePath) -> String {
  if input.is_lossy() {
    format!("{} {LOSSY_MARKER}", input.display())
  } else {
    input.display().to_owned()
  }
}
