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

//! The sources that the input layer's tests share: an internal source that only reads through futures that wait,
//! a raw input that is interrupted before each call and fails from a position on, a raw input whose length is unknown
//! or whose length query fails, and an internal source of the greatest length; and the optional blocks of a source's
//! cache, which give their working memory back.

use std::future::Future;
use std::io;
use std::ops::Range;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::Room;
use super::{Budget, Delivery, Failure, InternalSource, RawPositional, RawSequential, Refusal, Refused};

/// The optional blocks of a source's cache: bytes charged to the working memory, which they give back when a buffer
/// that the probe requires does not fit.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) struct OptionalBlocks(pub(crate) u64);

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Room for OptionalBlocks {
  fn make_room(&mut self, budget: &mut Budget) -> bool {
    budget.release_memory(self.0);
    std::mem::take(&mut self.0) > 0
  }
}

/// Polls `future` until it is ready, with a waker that does nothing, and gives its output and the polls it took.
pub(crate) fn run<Output>(future: impl Future<Output = Output>) -> (Output, usize) {
  let mut future = pin!(future);
  let mut context = Context::from_waker(Waker::noop());
  for polls in 1..1_000 {
    if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
      return (output, polls);
    }
  }
  panic!("the future was never ready");
}

/// A future that is pending once before it gives its value.
struct PendingOnce<Value> {
  value: Option<Value>,
  pending: bool,
}

impl<Value: Unpin> Future for PendingOnce<Value> {
  type Output = Value;

  fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Value> {
    if self.pending {
      self.pending = false;
      context.waker().wake_by_ref();
      return Poll::Pending;
    }
    Poll::Ready(self.value.take().expect("polled after it was ready"))
  }
}

/// An internal source of `bytes` that serves nothing at once: every read goes through a future that is pending once,
/// gives at most `piece` bytes, fails from `failing` on, and is unavailable within `unavailable`.
pub(crate) struct Scripted<'bytes> {
  bytes: &'bytes [u8],
  piece: usize,
  failing: Option<(u64, io::ErrorKind)>,
  unavailable: Option<Range<u64>>,
  delivered: u64,
}

impl Scripted<'_> {
  /// Reads of at most two bytes, each pending once.
  pub(crate) fn waiting(bytes: &[u8]) -> Scripted<'_> {
    Scripted {
      bytes,
      piece: 2,
      failing: None,
      unavailable: None,
      delivered: 0,
    }
  }

  /// Reads that fail with `kind` from `position` on.
  pub(crate) fn failing(bytes: &[u8], position: u64, kind: io::ErrorKind) -> Scripted<'_> {
    let failing = Some((position, kind));
    Scripted {
      failing,
      ..Scripted::waiting(bytes)
    }
  }

  /// Reads that are unavailable from `position` on.
  pub(crate) fn unavailable_from(bytes: &[u8], position: u64) -> Scripted<'_> {
    Scripted::unavailable_within(bytes, position..u64::MAX)
  }

  /// Reads that are unavailable within `range`, such as the bytes behind a forward-only input's window, and that give
  /// what `bytes` hold elsewhere, nothing past them.
  pub(crate) fn unavailable_within(bytes: &[u8], range: Range<u64>) -> Scripted<'_> {
    let unavailable = Some(range);
    Scripted {
      unavailable,
      ..Scripted::waiting(bytes)
    }
  }

  /// What a read at `position` gives, within the read allowance of `budget`.
  fn answer(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure> {
    if let Some((_, kind)) = self.failing.filter(|(from, _)| position >= *from) {
      let cause = io::Error::from(kind);
      return Err(Failure::new(Some(position), cause));
    }
    if self.unavailable.as_ref().is_some_and(|range| range.contains(&position)) {
      return Ok(Delivery::Unavailable);
    }
    let start = usize::try_from(position).unwrap().min(self.bytes.len());
    let available = &self.bytes[start..];
    let wanted = buffer.len().min(available.len()).min(self.piece);
    let count = budget.allowance(wanted);
    if count == 0 && wanted > 0 {
      return Ok(Delivery::Limited(Refused::at(Refusal::BytesRead, position)));
    }
    buffer[..count].copy_from_slice(&available[..count]);
    self.delivered = self.delivered.saturating_add(count as u64);
    budget.count_read(count);
    Ok(Delivery::Bytes(count))
  }
}

impl InternalSource for Scripted<'_> {
  fn read_at(
    &mut self,
    budget: &mut Budget,
    position: u64,
    buffer: &mut [u8],
  ) -> impl Future<Output = Result<Delivery, Failure>> {
    let value = Some(self.answer(budget, position, buffer));
    PendingOnce { value, pending: true }
  }

  fn read_now(&mut self, _budget: &mut Budget, _position: u64, _buffer: &mut [u8]) -> Option<Delivery> {
    None
  }

  fn delivered_before(&self, position: u64) -> bool {
    position <= self.bytes.len() as u64
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    std::future::ready(Ok(None))
  }

  fn bytes_read(&self) -> u64 {
    self.delivered
  }
}

/// A raw input of `bytes` that answers `ErrorKind::Interrupted` to every other call, starting with the first, and
/// fails with `ErrorKind::BrokenPipe` for a read that starts at or after `failing`, up to which it delivers.
pub(crate) struct Interrupting<'bytes> {
  bytes: &'bytes [u8],
  failing: Option<usize>,
  interrupt: bool,
  cursor: usize,
}

impl Interrupting<'_> {
  /// The input over `bytes`.
  pub(crate) fn new(bytes: &[u8], failing: Option<usize>) -> Interrupting<'_> {
    Interrupting {
      bytes,
      failing,
      interrupt: true,
      cursor: 0,
    }
  }

  /// Whether this call is interrupted, every other one.
  fn interrupted(&mut self) -> bool {
    self.interrupt = !self.interrupt;
    !self.interrupt
  }

  /// What a read at `start` gives.
  fn deliver(&mut self, start: usize, buffer: &mut [u8]) -> io::Result<usize> {
    if self.interrupted() {
      return Err(io::Error::from(io::ErrorKind::Interrupted));
    }
    let end = self.failing.unwrap_or(self.bytes.len()).min(self.bytes.len());
    if self.failing.is_some_and(|failing| start >= failing) {
      return Err(io::Error::from(io::ErrorKind::BrokenPipe));
    }
    let available = &self.bytes[start.min(end)..end];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    Ok(count)
  }
}

impl RawPositional for Interrupting<'_> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    std::future::ready(self.deliver(usize::try_from(position).unwrap(), buffer))
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    let length = if self.interrupted() {
      Err(io::Error::from(io::ErrorKind::Interrupted))
    } else {
      Ok(None)
    };
    std::future::ready(length)
  }
}

impl RawSequential for Interrupting<'_> {
  fn read(&mut self, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    let delivered = self.deliver(self.cursor, buffer);
    if let Ok(count) = delivered {
      self.cursor = self.cursor.saturating_add(count);
    }
    std::future::ready(delivered)
  }
}

/// A raw positional input of `bytes` that does not know its length, or whose length query fails with `failing`.
pub(crate) struct Unmeasured<'bytes> {
  bytes: &'bytes [u8],
  failing: Option<io::ErrorKind>,
}

impl Unmeasured<'_> {
  /// The input over `bytes`.
  pub(crate) fn new(bytes: &[u8], failing: Option<io::ErrorKind>) -> Unmeasured<'_> {
    Unmeasured { bytes, failing }
  }
}

impl RawPositional for Unmeasured<'_> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = io::Result<usize>> {
    let start = usize::try_from(position).unwrap().min(self.bytes.len());
    let available = &self.bytes[start..];
    let count = buffer.len().min(available.len());
    buffer[..count].copy_from_slice(&available[..count]);
    std::future::ready(Ok(count))
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    std::future::ready(self.failing.map_or(Ok(None), |kind| Err(io::Error::from(kind))))
  }
}

/// An internal source of the greatest length, `u64::MAX`, which it knows, whose last bytes are those of `.0` and whose
/// bytes before them are 0, so that a range near the last position that an offset names can be read.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) struct LastBytes<'bytes>(pub(crate) &'bytes [u8]);

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl LastBytes<'_> {
  /// The bytes from `position` on, as many as `buffer` holds, up to the end.
  fn serve(&self, position: u64, buffer: &mut [u8]) -> Delivery {
    let start = u64::MAX.checked_sub(self.0.len() as u64).unwrap();
    let mut count = 0_usize;
    for (at, byte) in (position..u64::MAX).zip(buffer.iter_mut()) {
      *byte = at
        .checked_sub(start)
        .map_or(0, |index| self.0[usize::try_from(index).unwrap()]);
      count = count.checked_add(1).unwrap();
    }
    Delivery::Bytes(count)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl InternalSource for LastBytes<'_> {
  fn read_at(
    &mut self,
    _budget: &mut Budget,
    position: u64,
    buffer: &mut [u8],
  ) -> impl Future<Output = Result<Delivery, Failure>> {
    std::future::ready(Ok(self.serve(position, buffer)))
  }

  fn read_now(&mut self, _budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    Some(self.serve(position, buffer))
  }

  fn delivered_before(&self, _position: u64) -> bool {
    false
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    std::future::ready(Ok(Some(u64::MAX)))
  }

  fn observed_length(&self) -> Option<u64> {
    Some(u64::MAX)
  }

  fn bytes_read(&self) -> u64 {
    0
  }
}
