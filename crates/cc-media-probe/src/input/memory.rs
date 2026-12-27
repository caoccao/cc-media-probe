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

//! `Memory`, the bytes of `probe_bytes`, read in place without a cache.

use std::future::{Future, ready};
use std::io;

use super::{Budget, Delivery, Failure, InternalSource, Refusal, Refused};
use crate::utilities::{narrow, widen};

/// Bytes in memory, read in place. Their length is known, so the end needs no read, and a read at or past it gives
/// nothing whatever the read allowance. Every byte copied out counts as delivered, as plan section 7.5 counts the
/// bytes of every source, and is held to the read allowance; the bytes need no working memory.
#[derive(Debug)]
pub(crate) struct Memory<'bytes> {
  bytes: &'bytes [u8],
  delivered: u64,
}

impl Memory<'_> {
  /// The source over `bytes`.
  pub(crate) fn new(bytes: &[u8]) -> Memory<'_> {
    Memory { bytes, delivered: 0 }
  }

  /// Copies what `bytes` hold at `position` into `buffer`, as far as both reach and the read allowance allows, and
  /// counts the copy; a copy that the allowance refuses before the end is limited.
  fn copy(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Delivery {
    let start = narrow(position).min(self.bytes.len());
    let available = self.bytes.get(start..).unwrap_or_default();
    let wanted = buffer.len().min(available.len());
    let count = budget.allowance(wanted);
    if count == 0 && wanted > 0 {
      return Delivery::Limited(Refused::at(Refusal::BytesRead, position));
    }
    if let (Some(target), Some(origin)) = (buffer.get_mut(..count), available.get(..count)) {
      target.copy_from_slice(origin);
    }
    self.delivered = self.delivered.saturating_add(widen(count));
    budget.count_read(count);
    Delivery::Bytes(count)
  }
}

impl InternalSource for Memory<'_> {
  fn read_at(
    &mut self,
    budget: &mut Budget,
    position: u64,
    buffer: &mut [u8],
  ) -> impl Future<Output = Result<Delivery, Failure>> {
    ready(Ok(self.copy(budget, position, buffer)))
  }

  fn read_now(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    Some(self.copy(budget, position, buffer))
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn delivered_before(&self, position: u64) -> bool {
    position <= widen(self.bytes.len())
  }

  fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
    ready(Ok(self.observed_length()))
  }

  fn observed_length(&self) -> Option<u64> {
    Some(widen(self.bytes.len()))
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn bytes_read(&self) -> u64 {
    self.delivered
  }
}

#[cfg(test)]
mod tests {
  use super::Memory;
  use crate::Limits;
  use crate::input::{Budget, Delivery, InternalSource, Refusal, Refused, poll_once};

  #[test]
  fn reads_in_place_counts_what_it_copies_and_knows_its_end() {
    let bytes = [7, 8, 9];
    let mut source = Memory::new(&bytes);
    let mut budget = Budget::new(&Limits::new());
    let mut buffer = [0; 2];
    assert_eq!(source.read_now(&mut budget, 2, &mut buffer), Some(Delivery::Bytes(1)));
    assert_eq!(buffer[0], 9);
    let read = poll_once(source.read_at(&mut budget, 0, &mut buffer)).unwrap().unwrap();
    assert_eq!((read, buffer), (Delivery::Bytes(2), [7, 8]));
    assert_eq!(source.read_now(&mut budget, 3, &mut buffer), Some(Delivery::Bytes(0)));
    assert_eq!(
      source.read_now(&mut budget, u64::MAX, &mut buffer),
      Some(Delivery::Bytes(0))
    );
    assert_eq!(poll_once(source.length()).unwrap().unwrap(), Some(3));
    assert!(source.delivered_before(0) && source.delivered_before(3));
    assert!(!source.delivered_before(4));
    assert_eq!((source.bytes_read(), budget.usage().bytes_read()), (3, 3));
    source.end_detection();
    assert_eq!(source.bytes_read(), 3);
  }

  #[test]
  fn copies_no_more_than_the_read_allowance_and_still_gives_its_end() {
    let bytes = [1, 2, 3, 4, 5];
    let mut source = Memory::new(&bytes);
    let mut budget = Budget::new(&Limits::new().with_bytes_read(3));
    let mut buffer = [0; 4];
    assert_eq!(source.read_now(&mut budget, 0, &mut buffer), Some(Delivery::Bytes(3)));
    assert_eq!(
      source.read_now(&mut budget, 3, &mut buffer),
      Some(Delivery::Limited(Refused::at(Refusal::BytesRead, 3)))
    );
    // The end is known without a read, so the used allowance does not hide it.
    assert_eq!(source.read_now(&mut budget, 5, &mut buffer), Some(Delivery::Bytes(0)));
    assert_eq!((source.bytes_read(), budget.usage().bytes_read()), (3, 3));
    assert_eq!(budget.exhausted(), []);
  }
}
