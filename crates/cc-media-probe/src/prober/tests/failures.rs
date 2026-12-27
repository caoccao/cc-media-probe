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

//! A source that fails (R19): through a seekable reader, a forward-only reader, a caller's source and a caller's
//! async source, the probe ends with the error of kind `SourceFailed`, which keeps the cause, the byte at which the
//! read failed and what the probe established, and every input gives the same, as the I/O spike's failure cases
//! asked. The byte is the one that the input's own read asked for, which the review of plan Phase 3, task 6, found
//! reported at the byte that the walker wanted instead.

use std::io::{self, Cursor, Read};
use std::pin::Pin;
use std::task::{Context, Poll};

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile};
use cc_media_probe_testkit::readers::FaultingReader;
use futures_lite::future::block_on;

use super::support::{toy_file, toy_prober};
use crate::asynchronous::AsyncPositionalSource;
use crate::source::{PositionalSource, SourceOutcome};
use crate::{Error, ErrorKind, Format};

/// A caller's source, blocking or async, over a faulting reader, read at each position from a fresh copy.
struct Faulting {
  data: Vec<u8>,
  failing: u64,
}

impl Faulting {
  /// What a read of `buffer` at `position` gives.
  fn read(&self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    let mut reader = FaultingReader::new(Cursor::new(&self.data[usize::try_from(position).unwrap()..]))
      .with_position(position)
      .with_error_at(self.failing, io::ErrorKind::PermissionDenied);
    reader.read(buffer)
  }
}

impl PositionalSource for Faulting {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    self.read(position, buffer)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(None)
  }
}

impl AsyncPositionalSource for Faulting {
  fn poll_read_at(
    self: Pin<&mut Self>,
    _context: &mut Context<'_>,
    position: u64,
    buffer: &mut [u8],
  ) -> Poll<io::Result<usize>> {
    Poll::Ready(self.read(position, buffer))
  }

  fn poll_length(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
    Poll::Ready(Ok(None))
  }
}

/// The kind, the offset, the format, and the outcome of the primary input in the partial report, of an error.
fn described(error: &Error) -> (ErrorKind, Option<u64>, Option<Format>, Option<SourceOutcome>) {
  let partial = error
    .partial_report()
    .map(|partial| partial.sources()[0].outcome().clone());
  (error.kind().clone(), error.offset(), error.format().cloned(), partial)
}

/// The errors of each input of the toy file whose reads fail from `failing` on.
fn failed_inputs(failing: u64) -> Vec<Error> {
  failed_inputs_of(&toy_file(), failing)
}

/// The errors of each input of `file` whose reads fail from `failing` on.
pub(super) fn failed_inputs_of(file: &[u8], failing: u64) -> Vec<Error> {
  let prober = toy_prober();
  let faulting =
    || FaultingReader::new(Cursor::new(file.to_vec())).with_error_at(failing, io::ErrorKind::PermissionDenied);
  let source = || Faulting {
    data: file.to_vec(),
    failing,
  };
  vec![
    prober.probe_reader(faulting()).unwrap_err(),
    prober.probe_stream(faulting()).unwrap_err(),
    prober.probe_source(source()).unwrap_err(),
    block_on(prober.asynchronous().probe_source(source())).unwrap_err(),
  ]
}

#[test]
fn a_source_that_fails_after_the_inventory_keeps_the_partial_report_through_every_input() {
  for error in failed_inputs(30) {
    assert_eq!(
      described(&error),
      (
        ErrorKind::SourceFailed,
        Some(30),
        Some(Format::Toy),
        Some(SourceOutcome::Failed)
      )
    );
    assert_eq!(
      error.source_failure().map(io::Error::kind),
      Some(io::ErrorKind::PermissionDenied)
    );
    let partial = error.partial_report().unwrap();
    assert_eq!(partial.streams().len(), 0);
    assert_eq!(error.usage(), partial.usage());
  }
}

#[test]
fn a_source_that_fails_before_the_inventory_keeps_what_was_observed_or_nothing() {
  for error in failed_inputs(18) {
    assert_eq!(
      described(&error),
      (ErrorKind::SourceFailed, Some(18), Some(Format::Toy), None)
    );
    let observed = error.observations().unwrap();
    assert_eq!(observed.sources()[0].outcome(), &SourceOutcome::Failed);
  }
  for error in failed_inputs(4) {
    assert_eq!(described(&error), (ErrorKind::SourceFailed, Some(4), None, None));
    assert!(error.observations().is_none());
  }
}

#[test]
fn a_source_that_fails_short_of_the_byte_that_detection_wanted_names_the_byte_that_its_read_asked_for() {
  // The first element's code at 100, behind padding, and every read from 20 on failing: the cache's read of its
  // block's rest and the window's read of its next byte both ask for byte 20, which fails.
  let file = ToyFile::new()
    .with_padding(88)
    .element(ToyElement::title("A"))
    .build()
    .unwrap();
  for error in failed_inputs_of(&file, 20) {
    assert_eq!(described(&error), (ErrorKind::SourceFailed, Some(20), None, None));
  }
}
