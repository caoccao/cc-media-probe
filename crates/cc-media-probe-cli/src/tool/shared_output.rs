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

//! Standard output in JSON mode, which the serializer writes the document into and the run flushes before it takes
//! each input, so that the document's opening and each finished entry reach the reader before the tool waits on the
//! next input, and an output that fails ends the run before that input is opened (plan section 8.9;
//! `docs/design/cli.md` sections 7 and 9). The serializer and the run never act at once, so each borrows the output
//! in turn.
//!
//! The first failure ends the output: no later write or flush reaches it, so a document cut short is never closed
//! after its failure, and the run reports that first failure. An interruption is no failure: `write_all` tries an
//! interrupted write again (`std::io::Write`), and the flush tries itself again (`flush.rs`), so that the run never
//! takes an interrupted flush for the end of its inputs.

use std::cell::RefCell;
use std::io::{self, ErrorKind, Write};

use super::flush::flush_output;

/// Standard output as the serializer and the run share it, with its first failure.
pub(super) struct SharedOutput<'run> {
  /// The output.
  output: RefCell<&'run mut dyn Write>,
  /// The first failure of a write or a flush.
  failure: RefCell<Option<io::Error>>,
}

impl<'run> SharedOutput<'run> {
  /// Shares `output`, which has not failed yet.
  pub(super) fn new(output: &'run mut dyn Write) -> SharedOutput<'run> {
    SharedOutput {
      output: RefCell::new(output),
      failure: RefCell::new(None),
    }
  }

  /// Flushes the output, so that what was written reaches the reader before the run takes its next input, again
  /// after each interruption.
  pub(super) fn flush(&self) -> io::Result<()> {
    self.attempt(flush_output)
  }

  /// The first failure of the output, if one came.
  pub(super) fn into_failure(self) -> Option<io::Error> {
    self.failure.into_inner()
  }

  /// Runs `operation` on the output, unless the output failed before, and keeps its first failure. Each error
  /// given back has the failure's kind; the failure itself stays for the run to report.
  fn attempt<Value>(&self, operation: impl FnOnce(&mut dyn Write) -> io::Result<Value>) -> io::Result<Value> {
    if let Some(failure) = self.failure.borrow().as_ref() {
      return Err(io::Error::from(failure.kind()));
    }
    operation(&mut **self.output.borrow_mut()).map_err(|failure| {
      let kind = failure.kind();
      if kind != ErrorKind::Interrupted {
        *self.failure.borrow_mut() = Some(failure);
      }
      io::Error::from(kind)
    })
  }
}

impl Write for &SharedOutput<'_> {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    self.attempt(|output| output.write(bytes))
  }

  fn flush(&mut self) -> io::Result<()> {
    SharedOutput::flush(self)
  }
}
