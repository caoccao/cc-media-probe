/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! input's length. Plan Phase 3, task 7, charges the prefix, the window and its chunk to the working memory.

use std::collections::VecDeque;
use std::future::{Future, ready};
use std::io;

use super::constants::{CHUNK_SIZE, PREFIX_CAPACITY, WINDOW_SIZE};
use super::raw::retried;
use super::{Delivery, Failure, InternalSource, RawSequential};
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
  /// The storage of the bytes from position 0 that detection read, pinned for the whole probe, zeroed once up to the
  /// room that a read was given.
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
  async fn read_detecting(&mut self, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure> {
    let capacity = widen(self.sizes.prefix);
    if position >= capacity {
      return Ok(Delivery::Unavailable);
    }
    let end = narrow(position.saturating_add(widen(buffer.len())).min(capacity));
    while widen(self.pinned) <= position && !self.ended {
      if self.prefix.len() < end {
        self.prefix.resize(end, 0);
      }
      let Some(target) = self.prefix.get_mut(self.pinned..end) else {
        break;
      };
      let length = target.len();
      let at = widen(self.pinned);
      let count = retried!(self.raw.read(target).await)
        .map_err(|cause| Failure { position: at, cause })?
        .min(length);
      self.pinned = self.pinned.saturating_add(count);
      self.delivered = self.delivered.saturating_add(widen(count));
      self.ended = count == 0;
    }
    Ok(Delivery::Bytes(copy_slice(self.pinned_bytes(), position, buffer)))
  }

  /// Reads forward until the window holds `position`, or gives the end of the input. Before a chunk joins the ring,
  /// the oldest bytes make room so that the ring keeps the window, or the whole chunk where a chunk is larger than
  /// the window. Every byte dropped lies before the input's next byte, which is at or before `position`, so the
  /// requested byte is never dropped.
  async fn advance(&mut self, position: u64) -> Result<Option<Delivery>, Failure> {
    if self.chunk.is_empty() {
      self.chunk = vec![0; self.sizes.chunk];
      self
        .ring
        .reserve_exact(self.sizes.window.saturating_add(self.sizes.chunk));
    }
    while self.next <= position {
      if self.ended {
        return Ok(Some(Delivery::Bytes(0)));
      }
      let length = self.chunk.len();
      let at = self.next;
      let count = retried!(self.raw.read(&mut self.chunk).await)
        .map_err(|cause| Failure { position: at, cause })?
        .min(length);
      self.delivered = self.delivered.saturating_add(widen(count));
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
}

impl<Raw: RawSequential> InternalSource for Window<Raw> {
  async fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure> {
    if buffer.is_empty() {
      return Ok(Delivery::Bytes(0));
    }
    if self.detecting {
      return self.read_detecting(position, buffer).await;
    }
    if let Some(delivery) = self.held(position, buffer) {
      return Ok(delivery);
    }
    if let Some(delivery) = self.advance(position).await? {
      return Ok(delivery);
    }
    Ok(self.held(position, buffer).unwrap_or(Delivery::Bytes(0)))
  }

  fn read_now(&mut self, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    if buffer.is_empty() {
      return Some(Delivery::Bytes(0));
    }
    if self.detecting {
      return None;
    }
    self.held(position, buffer)
  }

  /// Every byte that the input gave was delivered, in order from position 0.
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

  fn end_detection(&mut self) {
    self.detecting = false;
    self.prefix.truncate(self.pinned);
    self.next = widen(self.pinned);
    self.ring_start = self.next;
  }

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
  use crate::input::{Delivery, Forward, InternalSource, poll_once};

  const SIZES: WindowSizes = WindowSizes {
    prefix: 8,
    window: 4,
    chunk: 6,
  };

  /// What a read of `length` bytes at `position` gives.
  fn read<Source: InternalSource>(source: &mut Source, position: u64, length: usize) -> (Delivery, Vec<u8>) {
    let mut buffer = vec![0; length];
    let delivery = poll_once(source.read_at(position, &mut buffer)).unwrap().unwrap();
    let count = match delivery {
      Delivery::Bytes(count) => count,
      Delivery::Unavailable => 0,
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
    assert_eq!(window.read_now(0, &mut [0; 2]), None);
    assert_eq!(window.bytes_read(), 8);
    window.end_detection();
    assert_eq!(window.read_now(0, &mut [0; 2]), Some(Delivery::Bytes(2)));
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
    assert_eq!(window.read_now(18, &mut [0; 1]), Some(Delivery::Bytes(1)));
    assert_eq!(window.read_now(17, &mut [0; 1]), Some(Delivery::Unavailable));
    assert_eq!(read(&mut window, 17, 2), (Delivery::Unavailable, Vec::new()));
    assert_eq!(window.read_now(22, &mut [0; 2]), Some(Delivery::Bytes(2)));
    assert_eq!(window.read_now(24, &mut [0; 2]), None);
    assert_eq!(read(&mut window, 39, 4), (Delivery::Bytes(1), vec![39]));
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), None);
    assert_eq!(read(&mut window, 40, 1), (Delivery::Bytes(0), Vec::new()));
    assert_eq!(read(&mut window, 41, 1), (Delivery::Bytes(0), Vec::new()));
    assert!(window.delivered_before(40) && !window.delivered_before(41));
    assert_eq!(poll_once(window.length()).unwrap().unwrap(), Some(40));
    assert_eq!(window.read_now(0, &mut []), Some(Delivery::Bytes(0)));
    assert_eq!(read(&mut window, 0, 0), (Delivery::Bytes(0), Vec::new()));
  }

  #[test]
  fn keeps_what_arrived_before_a_failure_and_retries_an_interruption() {
    let mut window = Window::sized(Interrupting::new(b"abcdefgh", Some(3)), SIZES);
    // The bytes that arrived come first, as a short read, and the read of the rest fails where they stop.
    let (detected, _) = run(window.read_at(0, &mut [0; 5]));
    assert_eq!(detected.unwrap(), Delivery::Bytes(3));
    let rest = run(window.read_at(3, &mut [0; 2])).0.unwrap_err();
    assert_eq!((rest.position, rest.cause.kind()), (3, io::ErrorKind::BrokenPipe));
    assert_eq!(window.bytes_read(), 3);
    let (prefix, _) = run(window.read_at(0, &mut [0; 3]));
    assert_eq!(prefix.unwrap(), Delivery::Bytes(3));
    window.end_detection();
    // A read beyond the next byte of the input fails at that byte, the one that the input was asked for.
    let failed = run(window.read_at(6, &mut [0; 1])).0.unwrap_err();
    assert_eq!((failed.position, failed.cause.kind()), (3, io::ErrorKind::BrokenPipe));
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
}
