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

//! The JSON documents that the tool writes (`docs/design/cli.md` section 7): the pretty form of `serde_json`, with
//! two spaces of indentation for each level, followed by one line feed, and flushed, all through the same output, so
//! that a failure of the line feed or of the flush is an output failure as a failure inside the document is
//! (section 9).

use std::io::{self, Write};

use cc_media_probe::document::Generator;

use super::flush::flush_output;
use crate::constants::program::{GENERATOR_NAME, LINE_FEED, VERSION};

/// The generator of every document: the package and its version (plan section 8.9).
pub(super) fn generator() -> Generator {
  Generator::new(GENERATOR_NAME, VERSION)
}

/// Writes to `output` the document that `write` serializes there, then the line feed, and flushes.
///
/// # Errors
///
/// The first failure of the document, the line feed or the flush. A failure of the serializer's own, which only a
/// document of more than 2^53 entries would meet, is given as an error of the kind `Other`.
pub(super) fn write_document(
  output: &mut dyn Write,
  write: impl FnOnce(&mut dyn Write) -> Result<(), serde_json::Error>,
) -> io::Result<()> {
  write(&mut *output).map_err(io::Error::from)?;
  output.write_all(LINE_FEED.as_bytes())?;
  flush_output(output)
}
