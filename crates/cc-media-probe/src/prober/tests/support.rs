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

//! What the procedure's tests share: a prober with the toy format, a toy file, and sources that record the requests
//! that a probe makes of them.

use std::io::{self, Read};
use std::pin::Pin;
use std::task::{Context, Poll};

use cc_media_probe_testkit::builder::toy::{
  ToyElement, ToyFile, ToyFraming, ToyRepresentation, toy_setup_body, toy_unit,
};

use crate::asynchronous::AsyncPositionalSource;
use crate::input::{BlockCache, BlockingPositional};
use crate::model::{Tag, TagKey, TagValue};
use crate::source::PositionalSource;
use crate::{Error, MediaReport, Prober};

/// A prober with the toy format added to its detection.
pub(super) fn toy_prober() -> Prober {
  Prober::new().add_toy_format()
}

/// A toy file of a title, a stream and a packet of its whole header, 56 bytes.
pub(super) fn toy_file() -> Vec<u8> {
  let setup = toy_unit(ToyRepresentation::OneByteLengths, 1, &toy_setup_body(320, 240, 0, 0)).unwrap();
  ToyFile::new()
    .element(ToyElement::title("Main"))
    .element(ToyElement::toy_stream(1, ToyFraming::Packet))
    .element(ToyElement::packet(1, &setup))
    .build()
    .unwrap()
}

/// The title and the stream count of a probe's report, or the error's kind.
pub(super) fn summary(probed: Result<MediaReport, Error>) -> Result<(Option<String>, usize), String> {
  match probed {
    Ok(report) => {
      let title = match report.tag(&TagKey::Title).and_then(Tag::value) {
        Some(TagValue::Text(text)) => Some(text.clone()),
        _ => None,
      };
      Ok((title, report.streams().len()))
    }
    Err(error) => Err(error.kind().as_str().to_owned()),
  }
}

/// What a source of these tests records of a request: its position and the length of its buffer.
pub(super) type Request = (u64, usize);

/// Copies what `data` holds at `position` into `buffer`.
pub(super) fn copy_at(data: &[u8], position: u64, buffer: &mut [u8]) -> usize {
  let start = usize::try_from(position).map_or(data.len(), |start| start.min(data.len()));
  let mut available = data.get(start..).unwrap_or_default();
  available.read(buffer).unwrap_or(0)
}

/// A blocking positional source of unknown length that records every request, and answers
/// `ErrorKind::Interrupted` to every other call where it is asked to, starting with the first.
pub(super) struct Recording {
  pub(super) data: Vec<u8>,
  pub(super) requests: Vec<Request>,
  pub(super) interrupting: bool,
  interrupt: bool,
}

impl Recording {
  /// The source of `data`.
  pub(super) fn new(data: &[u8], interrupting: bool) -> Recording {
    Recording {
      data: data.to_vec(),
      requests: Vec::new(),
      interrupting,
      interrupt: false,
    }
  }

  /// Whether this call is interrupted.
  fn interrupted(&mut self) -> bool {
    self.interrupt = self.interrupting && !self.interrupt;
    self.interrupt
  }
}

impl PositionalSource for Recording {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    self.requests.push((position, buffer.len()));
    if self.interrupted() {
      return Err(io::Error::from(io::ErrorKind::Interrupted));
    }
    Ok(copy_at(&self.data, position, buffer))
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    if self.interrupted() {
      return Err(io::Error::from(io::ErrorKind::Interrupted));
    }
    Ok(None)
  }
}

/// A blocking positional source of a file whose length query states 2^53 bytes, beyond the range that a report's
/// size holds exactly.
pub(super) struct Stating {
  /// The file.
  data: Vec<u8>,
}

impl PositionalSource for Stating {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    Ok(copy_at(&self.data, position, buffer))
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(Some(1 << 53))
  }
}

/// A block cache over a file of a title whose length query states 2^53 bytes, so that the size of its report lies
/// beyond the exact range and the details keep the length where the limits allow.
pub(super) fn beyond_exact_range() -> BlockCache<BlockingPositional<Stating>> {
  let data = ToyFile::new().element(ToyElement::title("Main")).build().unwrap();
  BlockCache::new(BlockingPositional(Stating { data }))
}

/// An async positional source of known length that records every call, and answers `Poll::Pending` to every other
/// call, starting with the first, after waking the call's waker at once, as the source protocol's case of
/// `docs/design/deferred-cases.md` section 5 asked, which plan Phase 3, task 6, made a test.
pub(super) struct Alternating {
  pub(super) data: Vec<u8>,
  pub(super) calls: Vec<Request>,
  pending: bool,
}

impl Alternating {
  /// The source of `data`.
  pub(super) fn new(data: &[u8]) -> Alternating {
    Alternating {
      data: data.to_vec(),
      calls: Vec::new(),
      pending: false,
    }
  }

  /// Whether this call answers pending, every other one, after waking the waker.
  fn pends(&mut self, context: &Context<'_>) -> bool {
    self.pending = !self.pending;
    if self.pending {
      context.waker().wake_by_ref();
    }
    self.pending
  }
}

impl AsyncPositionalSource for Alternating {
  fn poll_read_at(
    self: Pin<&mut Self>,
    context: &mut Context<'_>,
    position: u64,
    buffer: &mut [u8],
  ) -> Poll<io::Result<usize>> {
    let this = self.get_mut();
    this.calls.push((position, buffer.len()));
    if this.pends(context) {
      return Poll::Pending;
    }
    Poll::Ready(Ok(copy_at(&this.data, position, buffer)))
  }

  fn poll_length(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
    let this = self.get_mut();
    if this.pends(context) {
      return Poll::Pending;
    }
    Poll::Ready(Ok(u64::try_from(this.data.len()).ok()))
  }
}

/// An async positional source of known length that keeps the range of its request in flight: a call for another
/// range, or with none in flight, starts a request for that range, wakes the waker and answers pending, and a call
/// for the range in flight answers it and clears it. Every call is recorded (`docs/design/deferred-cases.md` section
/// 5.2).
pub(super) struct InFlight {
  data: Vec<u8>,
  requested: Option<Request>,
  pub(super) calls: Vec<Request>,
}

impl InFlight {
  /// The source of `data`.
  pub(super) fn new(data: &[u8]) -> InFlight {
    InFlight {
      data: data.to_vec(),
      requested: None,
      calls: Vec::new(),
    }
  }
}

impl AsyncPositionalSource for InFlight {
  fn poll_read_at(
    self: Pin<&mut Self>,
    context: &mut Context<'_>,
    position: u64,
    buffer: &mut [u8],
  ) -> Poll<io::Result<usize>> {
    let this = self.get_mut();
    let request = (position, buffer.len());
    this.calls.push(request);
    if this.requested != Some(request) {
      this.requested = Some(request);
      context.waker().wake_by_ref();
      return Poll::Pending;
    }
    this.requested = None;
    Poll::Ready(Ok(copy_at(&this.data, position, buffer)))
  }

  fn poll_length(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
    Poll::Ready(Ok(u64::try_from(self.data.len()).ok()))
  }
}
