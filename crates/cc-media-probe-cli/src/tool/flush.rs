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

//! The flush of standard output, which every flush of the tool goes through (`docs/design/cli.md` section 9). An
//! interrupted operation is no failure and can be tried again (`std::io::ErrorKind::Interrupted`), as `write_all`
//! tries an interrupted write again, so an interrupted flush is tried again until it is done or fails otherwise.
//! Taken as a failure, it would end a run whose output never failed: in JSON mode the document would close before
//! the next input was taken, with the status that the results so far decide.

use std::io::{self, ErrorKind, Write};

/// Flushes `output`, again after each interruption.
///
/// # Errors
///
/// The first error of the flush whose kind is not `Interrupted`.
pub(super) fn flush_output(output: &mut dyn Write) -> io::Result<()> {
  loop {
    match output.flush() {
      Err(interruption) if interruption.kind() == ErrorKind::Interrupted => {}
      flushed => return flushed,
    }
  }
}
