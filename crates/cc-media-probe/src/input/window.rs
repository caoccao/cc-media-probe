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

//! `Window`, the forward-only path of D9: a bounded sliding window over a sequential input, with the bytes that
//! detection read pinned for the whole probe (plan section 8.6). A read behind the window and outside the prefix
//! gives `Unavailable` for that range only; a read ahead of it reads forward and drops what falls out of the window.
//! Every byte that the input gave was delivered in order from position 0, so a read that gave nothing observed the
//! input's length.
//!
//! Each read of the input is clamped to the read allowance before it is issued, and a forward-only input states no
//! length, so a used-up allowance leaves the end unobserved (plan section 7.5, "The end of the input is observed").
//! The buffers are required and charged before they are reserved: the pinned prefix at its capacity when detection
//! first reads, and the ring with the chunk beside it when the walk first reads past the prefix. The ring is kept
//! only once the chunk is reserved, so a chunk that does not fit frees the ring with its charge, as the I/O spike
//! found. The ring holds at most the window, or a chunk where a chunk is larger, since the oldest bytes make room
//! before a chunk joins it.

use std::collections::VecDeque;
use std::future::{Future, ready};
use std::io;

use super::constants::{CHUNK_SIZE, PREFIX_CAPACITY, WINDOW_SIZE};
use super::raw::retried;
use super::{Budget, Delivery, Failure, InternalSource, RawSequential, Refusal, Refused};
use crate::utilities::{narrow, widen};

/// The sizes of a window: the pinned prefix's capacity, the window, and the chunk of one read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WindowSizes {
  /// The most bytes that detection may read, all of which stay pinned.
  pub(crate) prefix: usize,
  /// The bytes kept behind the read position.
  pub(crate) window: usize,
  /// The bytes of one read of the input once detection is over.
  pub(crate) chunk: usize,
}

/// A forward-only input read through a sliding window.
#[derive(Debug)]
pub(crate) struct Window<Raw> {
  raw: Raw,
  sizes: WindowSizes,
  detecting: bool,
  ended: bool,
  /// The storage of the bytes from position 0 that detection read, pinned for the whole probe, reserved at the
  /// prefix's capacity and zeroed once up to the room that a read was given.
  prefix: Vec<u8>,
  /// The bytes of `prefix` that detection read.
  pinned: usize,
  /// The bytes from `ring_start` up to `next`.
  ring: VecDeque<u8>,
  ring_start: u64,
  /// The position of the input's next byte.
  next: u64,
  /// The buffer of one read, reserved at the first read after detection.
  chunk: Vec<u8>,
  delivered: u64,
}

impl<Raw> Window<Raw> {
  /// The window over `raw` with the library's sizes, which starts by pinning what detection reads.
  pub(crate) fn new(raw: Raw) -> Window<Raw> {
    let sizes = WindowSizes {
      prefix: PREFIX_CAPACITY,
      window: WINDOW_SIZE,
      chunk: CHUNK_SIZE,
    };
    Window::sized(raw, sizes)
  }

  /// The window over `raw` with these sizes.
  pub(crate) fn sized(raw: Raw, sizes: WindowSizes) -> Window<Raw> {
    Window {
      raw,
      sizes,
      detecting: true,
      ended: false,
      prefix: Vec::new(),
      pinned: 0,
      ring: VecDeque::new(),
      ring_start: 0,
      next: 0,
      chunk: Vec::new(),
      delivered: 0,
    }
  }

  /// What the pinned prefix or the ring holds at `position`: the bytes copied into `buffer`, `Unavailable` behind
  /// the window, or `None` at or beyond the input's next byte, which a read must fetch.
  fn held(&self, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    if position < widen(self.pinned) {
      return Some(Delivery::Bytes(copy_slice(self.pinned_bytes(), position, buffer)));
    }
    if position < self.ring_start {
      return Some(Delivery::Unavailable);
    }
    (position < self.next).then(|| {
      let offset = narrow(position.saturating_sub(self.ring_start));
      Delivery::Bytes(copy_ring(&self.ring, offset, buffer))
    })
  }

  /// The bytes that detection read, pinned.
  fn pinned_bytes(&self) -> &[u8] {
    self.prefix.get(..self.pinned).unwrap_or_default()
  }
}

impl<Raw: RawSequential> Window<Raw> {
  /// A read while detection runs, which only the prefix's capacity serves, so that every byte that detection read
  /// stays available to the walker. A range that starts beyond the capacity is `Unavailable`, and nothing is read for
  /// it; one that crosses it is served up to the capacity as a short read, so a fill judges the bytes inside, as the
  /// review of plan Phase 3, task 6, asked, and finds the rest unavailable. The prefix asks the input for exactly the
  /// bytes that the range still lacks, and a read that gives part of them is a short read, so a read that fails
  /// fails at the next byte of the input, the one it asked for.
  async fn read_detecting(
    &mut self,
    budget: &mut Budget,
    position: u64,
    buffer: &mut [u8],
  ) -> Result<Delivery, Failure> {
    let capacity = widen(self.sizes.prefix);
    if position >= capacity {
      return Ok(Delivery::Unavailable);
    }
    if self.prefix.capacity() == 0 {
      let size = self.sizes.prefix;
      match budget.require(None, |budget| budget.try_allocate(size)) {
        Ok(prefix) => self.prefix = prefix,
        Err(_) => {
          return Ok(Delivery::Limited(Refused::at(
            Refusal::WorkingMemory,
            widen(self.pinned),
          )));
        }
      }
    }
    let end = narrow(position.saturating_add(widen(buffer.len())).min(capacity));
    while widen(self.pinned) <= position && !self.ended {
      if self.prefix.len() < end {
        self.prefix.resize(end, 0);
      }
      let Some(target) = self.prefix.get_mut(self.pinned..end) else {
        break;
      };
      let allowed = budget.allowance(target.len());
      let Some(target) = target.get_mut(..allowed).filter(|target| !target.is_empty()) else {
        return Ok(Delivery::Limited(Refused::at(Refusal::BytesRead, widen(self.pinned))));
      };
      let at = widen(self.pinned);
      let count = retried!(self.raw.read(target).await)
        .map_err(|cause| Failure::new(Some(at), cause))?
        .min(allowed);
      self.pinned = self.pinned.saturating_add(count);
      self.delivered = self.delivered.saturating_add(widen(count));
      budget.count_read(count);
      self.ended = count == 0;
    }
    Ok(Delivery::Bytes(copy_slice(self.pinned_bytes(), position, buffer)))
  }

  /// Reads forward until the window holds `position`, or gives the end of the input. Before a chunk joins the ring,
  /// the oldest bytes make room so that the ring keeps the window, or the whole chunk where a chunk is larger than
  /// the window. Every byte dropped lies before the input's next byte, which is at or before `position`, so the
  /// requested byte is never dropped.
  async fn advance(&mut self, budget: &mut Budget, position: u64) -> Result<Option<Delivery>, Failure> {
    if self.chunk.is_empty() && !self.reserve(budget) {
      return Ok(Some(Delivery::Limited(Refused::at(Refusal::WorkingMemory, self.next))));
    }
    while self.next <= position {
      if self.ended {
        return Ok(Some(Delivery::Bytes(0)));
      }
      let allowed = budget.allowance(self.chunk.len());
      let Some(target) = self.chunk.get_mut(..allowed).filter(|target| !target.is_empty()) else {
        return Ok(Some(Delivery::Limited(Refused::at(Refusal::BytesRead, self.next))));
      };
      let at = self.next;
      let count = retried!(self.raw.read(target).await)
        .map_err(|cause| Failure::new(Some(at), cause))?
        .min(allowed);
      self.delivered = self.delivered.saturating_add(widen(count));
      budget.count_read(count);
      if count == 0 {
        self.ended = true;
        return Ok(Some(Delivery::Bytes(0)));
      }
      let excess = self
        .ring
        .len()
        .saturating_add(count)
        .saturating_sub(self.sizes.window)
        .min(self.ring.len());
      self.ring.drain(..excess);
      self.ring_start = self.ring_start.saturating_add(widen(excess));
      self.ring.extend(self.chunk.get(..count).unwrap_or_default());
      self.next = self.next.saturating_add(widen(count));
    }
    Ok(None)
  }

  /// Reserves the ring and the chunk beside it, both required, and says whether both fit: a chunk that does not
  /// fit frees the ring with its charge.
  fn reserve(&mut self, budget: &mut Budget) -> bool {
    let sizes = self.sizes;
    let ring_size = sizes.window.max(sizes.chunk);
    let Ok(ring) = budget.require(None, |budget| budget.try_allocate(ring_size)) else {
      return false;
    };
    let Ok(mut chunk) = budget.require(None, |budget| budget.try_allocate::<Vec<u8>>(sizes.chunk)) else {
      budget.free(ring);
      return false;
    };
    chunk.resize(sizes.chunk, 0);
    self.chunk = chunk;
    self.ring = ring;
    true
  }
}

impl<Raw: RawSequential> InternalSource for Window<Raw> {
  async fn read_at(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure> {
    if buffer.is_empty() {
      return Ok(Delivery::Bytes(0));
    }
    if self.detecting {
      return self.read_detecting(budget, position, buffer).await;
    }
    if let Some(delivery) = self.held(position, buffer) {
      return Ok(delivery);
    }
    if let Some(delivery) = self.advance(budget, position).await? {
      return Ok(delivery);
    }
    Ok(self.held(position, buffer).unwrap_or(Delivery::Bytes(0)))
  }

  /// What the pinned prefix or the ring holds: while detection reads, the ring is empty, so the pinned prefix alone,
  /// whose bytes detection reads again once a read failed, since a read pins every byte before the one it asked for
  /// (`Holdings`).
  fn read_now(&mut self, _budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    if buffer.is_empty() {
      return Some(Delivery::Bytes(0));
    }
    self.held(position, buffer)
  }

  /// Every byte that the input gave was delivered, in order from position 0.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn delivered_before(&self, position: u64) -> bool {
    position <= self.delivered
  }

  /// A forward-only input states no length, so its length is the bytes that it delivered once a read gave nothing
  /// after them, and none before.
  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    ready(Ok(self.observed_length()))
  }

  fn observed_length(&self) -> Option<u64> {
    self.ended.then_some(self.delivered)
  }

  /// The pinned prefix's capacity, which is all that detection reads.
  fn detection_reach(&self) -> Option<u64> {
    Some(widen(self.sizes.prefix))
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn end_detection(&mut self) {
    self.detecting = false;
    self.prefix.truncate(self.pinned);
    self.next = widen(self.pinned);
    self.ring_start = self.next;
  }

  fn release(&mut self, budget: &mut Budget) {
    budget.free(std::mem::take(&mut self.prefix));
    budget.free(std::mem::take(&mut self.ring));
    budget.free(std::mem::take(&mut self.chunk));
    self.pinned = 0;
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn bytes_read(&self) -> u64 {
    self.delivered
  }
}

/// Copies what `bytes` hold from `position` on into `buffer`, and gives the count.
fn copy_slice(bytes: &[u8], position: u64, buffer: &mut [u8]) -> usize {
  let held = bytes.get(narrow(position)..).unwrap_or_default();
  let count = held.len().min(buffer.len());
  if let (Some(target), Some(origin)) = (buffer.get_mut(..count), held.get(..count)) {
    target.copy_from_slice(origin);
  }
  count
}

/// Copies what the ring holds from `offset` on into `buffer`, from both of its halves, and gives the count.
fn copy_ring(ring: &VecDeque<u8>, offset: usize, buffer: &mut [u8]) -> usize {
  let (front, back) = ring.as_slices();
  let (first, second) = match front.get(offset..) {
    Some(rest) => (rest, back),
    None => (
      back.get(offset.saturating_sub(front.len())..).unwrap_or_default(),
      &[][..],
    ),
  };
  let from_first = copy_slice(first, 0, buffer);
  let from_second = buffer
    .get_mut(from_first..)
    .map_or(0, |rest| copy_slice(second, 0, rest));
  from_first.saturating_add(from_second)
}

#[cfg(test)]
mod tests {
  use std::io::{self, Cursor};

  use super::{Window, WindowSizes};
  use crate::input::tests::{Interrupting, run};
  use crate::input::{Budget, Delivery, Forward, InternalSource, Refusal, Refused, poll_once};
  use crate::{Limit, Limits};

  const SIZES: WindowSizes = WindowSizes {
    prefix: 8,
    window: 4,
    chunk: 6,
  };

  /// An unbounded budget.
  fn unbounded() -> Budget {
    Budget::new(&Limits::new())
  }

  /// What a read of `length` bytes at `position` gives, under an unbounded budget.
  fn read<Source: InternalSource>(source: &mut Source, position: u64, length: usize) -> (Delivery, Vec<u8>) {
    read_under(source, &mut unbounded(), position, length)
  }

  /// What a read of `length` bytes at `position` gives under `budget`.
  fn read_under<Source: InternalSource>(
    source: &mut Source,
    budget: &mut Budget,
    position: u64,
    length: usize,
  ) -> (Delivery, Vec<u8>) {
    let mut buffer = vec![0; length];
    let delivery = poll_once(source.read_at(budget, position, &mut buffer))
      .unwrap()
      .unwrap();
    let count = match delivery {
      Delivery::Bytes(count) => count,
      Delivery::Unavailable | Delivery::Limited(_) => 0,
    };
    buffer.truncate(count);
    (delivery, buffer)
  }

  #[test]
  fn pins_what_detection_read_within_the_prefix_and_reads_nothing_for_a_sample_beyond() {
    let bytes: Vec<u8> = (0..40).collect();
    let mut window = Window::sized(Forward(Cursor::new(bytes)), SIZES);
    assert_eq!(read(&mut window, 2, 3), (Delivery::Bytes(3), vec![2, 3, 4]));
    assert_eq!(window.bytes_read(), 5);
    // A request that crosses the prefix's capacity of 8 gives the bytes inside it, and one beyond gives nothing.
    assert_eq!(read(&mut window, 6, 3), (Delivery::Bytes(2), vec![6, 7]));
    assert_eq!(window.bytes_read(), 8);
    assert_eq!(read(&mut window, 8, 1), (Delivery::Unavailable, Vec::new()));
    // While detection reads, what the source holds at once is the pinned prefix, and nothing beyond it.
    assert_eq!(
      window.read_now(&mut unbounded(), 7, &mut [0; 2]),
      Some(Delivery::Bytes(1))
    );
    assert_eq!(window.read_now(&mut unbounded(), 8, &mut [0; 2]), None);
    assert_eq!(window.bytes_read(), 8);
    window.end_detection();
    assert_eq!(
      window.read_now(&mut unbounded(), 0, &mut [0; 2]),
      Some(Delivery::Bytes(2))
    );
    assert_eq!(read(&mut window, 4, 6), (Delivery::Bytes(4), vec![4, 5, 6, 7]));
    assert_eq!(read(&mut window, 8, 4), (Delivery::Bytes(4), vec![8, 9, 10, 11]));
    assert_eq!(window.bytes_read(), 14);
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), None);
  }

  #[test]
  fn gives_a_range_behind_the_window_as_unavailable_and_keeps_the_byte_asked_for() {
    let bytes: Vec<u8> = (0..40).collect();
    let mut window = Window::sized(Forward(Cursor::new(bytes)), SIZES);
    window.end_detection();
    assert_eq!(read(&mut window, 20, 2), (Delivery::Bytes(2), vec![20, 21]));
    // A chunk of 6 bytes is larger than the window of 4, so the ring keeps the whole chunk, 18 to 24.
    assert_eq!(
      window.read_now(&mut unbounded(), 18, &mut [0; 1]),
      Some(Delivery::Bytes(1))
    );
    assert_eq!(
      window.read_now(&mut unbounded(), 17, &mut [0; 1]),
      Some(Delivery::Unavailable)
    );
    assert_eq!(read(&mut window, 17, 2), (Delivery::Unavailable, Vec::new()));
    assert_eq!(
      window.read_now(&mut unbounded(), 22, &mut [0; 2]),
      Some(Delivery::Bytes(2))
    );
    assert_eq!(window.read_now(&mut unbounded(), 24, &mut [0; 2]), None);
    assert_eq!(read(&mut window, 39, 4), (Delivery::Bytes(1), vec![39]));
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), None);
    assert_eq!(read(&mut window, 40, 1), (Delivery::Bytes(0), Vec::new()));
    assert_eq!(read(&mut window, 41, 1), (Delivery::Bytes(0), Vec::new()));
    assert!(window.delivered_before(40) && !window.delivered_before(41));
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), Some(40));
    assert_eq!(window.read_now(&mut unbounded(), 0, &mut []), Some(Delivery::Bytes(0)));
    assert_eq!(read(&mut window, 0, 0), (Delivery::Bytes(0), Vec::new()));
  }

  #[test]
  fn keeps_what_arrived_before_a_failure_and_retries_an_interruption() {
    let mut window = Window::sized(Interrupting::new(b"abcdefgh", Some(3)), SIZES);
    // The bytes that arrived come first, as a short read, and the read of the rest fails where they stop.
    let (detected, _) = run(window.read_at(&mut unbounded(), 0, &mut [0; 5]));
    assert_eq!(detected.unwrap(), Delivery::Bytes(3));
    let rest = run(window.read_at(&mut unbounded(), 3, &mut [0; 2])).0.unwrap_err();
    assert_eq!((rest.position, rest.cause.kind()), (Some(3), io::ErrorKind::BrokenPipe));
    assert_eq!(window.bytes_read(), 3);
    let (prefix, _) = run(window.read_at(&mut unbounded(), 0, &mut [0; 3]));
    assert_eq!(prefix.unwrap(), Delivery::Bytes(3));
    window.end_detection();
    // A read beyond the next byte of the input fails at that byte, the one that the input was asked for.
    let failed = run(window.read_at(&mut unbounded(), 6, &mut [0; 1])).0.unwrap_err();
    assert_eq!(
      (failed.position, failed.cause.kind()),
      (Some(3), io::ErrorKind::BrokenPipe)
    );
  }

  #[test]
  fn observes_the_end_while_detection_reads() {
    let mut window = Window::sized(Forward(Cursor::new(b"abc".to_vec())), SIZES);
    assert_eq!(read(&mut window, 0, 6), (Delivery::Bytes(3), b"abc".to_vec()));
    assert_eq!(read(&mut window, 3, 2), (Delivery::Bytes(0), Vec::new()));
    window.end_detection();
    assert_eq!(read(&mut window, 3, 2), (Delivery::Bytes(0), Vec::new()));
    assert!(window.delivered_before(3));
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), Some(3));
  }

  /// A reader that delivers one byte a call.
  struct OneByte(Cursor<Vec<u8>>);

  impl io::Read for OneByte {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
      let length = buffer.len().min(1);
      self.0.read(&mut buffer[..length])
    }
  }

  #[test]
  fn keeps_the_prefix_s_storage_however_little_each_read_delivers() {
    let mut window = Window::sized(Forward(OneByte(Cursor::new((0..40).collect()))), SIZES);
    // The storage keeps the room that the read was given, so the next read of the input zeroes none of it again.
    assert_eq!(read(&mut window, 0, 2), (Delivery::Bytes(1), vec![0]));
    assert_eq!((window.prefix.len(), window.pinned), (2, 1));
    assert_eq!(read(&mut window, 6, 2), (Delivery::Bytes(1), vec![6]));
    assert_eq!((window.prefix.len(), window.pinned), (8, 7));
    window.end_detection();
    assert_eq!(read(&mut window, 7, 2), (Delivery::Bytes(1), vec![7]));
  }

  #[test]
  fn clamps_each_read_to_the_allowance_and_leaves_the_end_unobserved() {
    let bytes: Vec<u8> = (0..40).collect();
    let mut window = Window::sized(Forward(Cursor::new(bytes)), SIZES);
    let mut budget = Budget::new(&Limits::new().with_bytes_read(10));
    assert_eq!(
      read_under(&mut window, &mut budget, 0, 6),
      (Delivery::Bytes(6), vec![0, 1, 2, 3, 4, 5])
    );
    window.end_detection();
    // The chunk of 6 is clamped to the 4 bytes left.
    assert_eq!(
      read_under(&mut window, &mut budget, 6, 6),
      (Delivery::Bytes(4), vec![6, 7, 8, 9])
    );
    let limited = read_under(&mut window, &mut budget, 10, 1);
    assert_eq!(
      limited,
      (Delivery::Limited(Refused::at(Refusal::BytesRead, 10)), Vec::new())
    );
    assert_eq!((window.bytes_read(), budget.usage().bytes_read()), (10, 10));
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), None);
    // While detection reads, a used-up allowance issues no read either.
    let mut detecting = Window::sized(Forward(Cursor::new(vec![1; 4])), SIZES);
    let mut none = Budget::new(&Limits::new().with_bytes_read(0));
    let limited = read_under(&mut detecting, &mut none, 0, 2);
    assert_eq!(
      (limited.0, detecting.bytes_read()),
      (Delivery::Limited(Refused::at(Refusal::BytesRead, 0)), 0)
    );
    assert_eq!(none.exhausted(), []);
  }

  #[test]
  fn charges_the_prefix_the_ring_and_the_chunk_and_frees_the_ring_where_the_chunk_does_not_fit() {
    let bytes: Vec<u8> = (0..40).collect();
    // No room for the prefix: detection reads nothing, and the working memory is named.
    let mut window = Window::sized(Forward(Cursor::new(bytes.clone())), SIZES);
    let mut short = Budget::new(&Limits::new().with_working_memory(7));
    let limited = read_under(&mut window, &mut short, 0, 2);
    assert_eq!(
      (limited.0, window.bytes_read()),
      (Delivery::Limited(Refused::at(Refusal::WorkingMemory, 0)), 0)
    );
    assert_eq!(short.exhausted(), [Limit::WorkingMemory]);
    // Room for the prefix and the ring of 6, a chunk being larger than the window, but for one byte less than the
    // chunk: the first read past the prefix is refused, and the ring keeps no storage.
    let mut window = Window::sized(Forward(Cursor::new(bytes.clone())), SIZES);
    let mut budget = Budget::new(&Limits::new().with_working_memory(8 + 6 + 5));
    assert_eq!(read_under(&mut window, &mut budget, 0, 4).0, Delivery::Bytes(4));
    window.end_detection();
    assert_eq!(
      read_under(&mut window, &mut budget, 2, 2),
      (Delivery::Bytes(2), vec![2, 3])
    );
    let refused = read_under(&mut window, &mut budget, 4, 2);
    assert_eq!(refused.0, Delivery::Limited(Refused::at(Refusal::WorkingMemory, 4)));
    assert_eq!((window.ring.capacity(), budget.working_memory()), (0, 8));
    // With the chunk's room, the walk reads on, and the release returns every charge.
    let mut window = Window::sized(Forward(Cursor::new(bytes)), SIZES);
    let mut budget = Budget::new(&Limits::new().with_working_memory(8 + 6 + 6));
    assert_eq!(read_under(&mut window, &mut budget, 0, 4).0, Delivery::Bytes(4));
    window.end_detection();
    assert_eq!(
      read_under(&mut window, &mut budget, 20, 2),
      (Delivery::Bytes(2), vec![20, 21])
    );
    assert_eq!(budget.usage().peak_working_memory(), 20);
    window.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
    assert_eq!(budget.exhausted(), []);
  }
}
