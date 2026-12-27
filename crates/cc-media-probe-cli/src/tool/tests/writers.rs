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

//! Outputs for the tests in process: one that fails at a chosen byte or at its flush, as a closed pipe or a full
//! disk would, or whose every flush is interrupted once, as a signal can interrupt one, and two that record each
//! write and each flush in one shared log, in the order made.

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

/// An output that takes `limit` bytes and fails the write that would go beyond them, whose flush fails where
/// `flush_fails` says, and whose every flush is interrupted once before it is done where `interrupts_flushes` says.
pub(super) struct FailingOutput {
  /// The bytes taken.
  pub(super) taken: Vec<u8>,
  /// The flushes interrupted.
  pub(super) interruptions: usize,
  /// The bytes that it takes before it fails.
  limit: usize,
  /// Whether every flush fails.
  flush_fails: bool,
  /// Whether every flush is interrupted once.
  interrupts_flushes: bool,
  /// Whether the last flush was interrupted, so that the next one is done.
  interrupted: bool,
}

impl FailingOutput {
  /// An output that fails the write beyond `limit` bytes.
  pub(super) fn failing_at(limit: usize) -> FailingOutput {
    FailingOutput {
      taken: Vec::new(),
      interruptions: 0,
      limit,
      flush_fails: false,
      interrupts_flushes: false,
      interrupted: false,
    }
  }

  /// An output that takes every byte and fails every flush.
  pub(super) fn failing_flush() -> FailingOutput {
    FailingOutput {
      flush_fails: true,
      ..FailingOutput::failing_at(usize::MAX)
    }
  }

  /// An output that takes every byte and interrupts every flush once, then does it when it is tried again.
  pub(super) fn interrupting_flushes() -> FailingOutput {
    FailingOutput {
      interrupts_flushes: true,
      ..FailingOutput::failing_at(usize::MAX)
    }
  }
}

impl Write for FailingOutput {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    let room = self.limit.saturating_sub(self.taken.len());
    if room == 0 {
      return Err(io::Error::from(io::ErrorKind::BrokenPipe));
    }
    let count = bytes.len().min(room);
    self.taken.extend_from_slice(bytes.get(..count).unwrap_or_default());
    Ok(count)
  }

  fn flush(&mut self) -> io::Result<()> {
    if self.interrupts_flushes && !self.interrupted {
      self.interrupted = true;
      self.interruptions = self.interruptions.saturating_add(1);
      return Err(io::Error::from(io::ErrorKind::Interrupted));
    }
    self.interrupted = false;
    if self.flush_fails {
      Err(io::Error::from(io::ErrorKind::StorageFull))
    } else {
      Ok(())
    }
  }
}

/// One event of the shared log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Event {
  /// Bytes written to standard output.
  Output(String),
  /// A flush of standard output, and whether it succeeded.
  OutputFlush(bool),
  /// Bytes written to standard error.
  Errors(String),
}

/// The log that both outputs share.
pub(super) type Log = Rc<RefCell<Vec<Event>>>;

/// Standard output, which logs its writes and flushes and fails its `failing_flush`th flush, counted from 1, where
/// one is given.
pub(super) struct LoggedOutput {
  /// The shared log.
  pub(super) log: Log,
  /// The number of the flush that fails.
  pub(super) failing_flush: Option<usize>,
  /// The flushes so far.
  pub(super) flushes: usize,
}

impl Write for LoggedOutput {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    self
      .log
      .borrow_mut()
      .push(Event::Output(String::from_utf8_lossy(bytes).into_owned()));
    Ok(bytes.len())
  }

  fn flush(&mut self) -> io::Result<()> {
    self.flushes = self.flushes.saturating_add(1);
    let fails = self.failing_flush == Some(self.flushes);
    self.log.borrow_mut().push(Event::OutputFlush(!fails));
    if fails {
      Err(io::Error::from(io::ErrorKind::BrokenPipe))
    } else {
      Ok(())
    }
  }
}

/// Standard error, which logs its writes.
pub(super) struct LoggedErrors {
  /// The shared log.
  pub(super) log: Log,
}

impl Write for LoggedErrors {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    self
      .log
      .borrow_mut()
      .push(Event::Errors(String::from_utf8_lossy(bytes).into_owned()));
    Ok(bytes.len())
  }

  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

/// A standard error whose every write fails, as a closed one does.
pub(super) struct ClosedErrors;

impl Write for ClosedErrors {
  fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
    Err(io::Error::from(io::ErrorKind::BrokenPipe))
  }

  fn flush(&mut self) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::BrokenPipe))
  }
}
