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

//! `Memory`, bytes in memory, read in place without a cache.

use std::future::{Future, ready};

use super::InternalSource;

/// Bytes in memory, read in place. Their length is known, so the end needs no read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Memory<'bytes> {
  bytes: &'bytes [u8],
}

impl Memory<'_> {
  /// The source over `bytes`.
  pub(crate) fn new(bytes: &[u8]) -> Memory<'_> {
    Memory { bytes }
  }

  /// Copies what `bytes` hold at `position` into `buffer`, as far as both reach.
  fn copy(&self, position: u64, buffer: &mut [u8]) -> usize {
    let start = usize::try_from(position).map_or(self.bytes.len(), |start| start.min(self.bytes.len()));
    let available = self.bytes.get(start..).unwrap_or_default();
    let count = buffer.len().min(available.len());
    if let (Some(target), Some(origin)) = (buffer.get_mut(..count), available.get(..count)) {
      target.copy_from_slice(origin);
    }
    count
  }
}

impl InternalSource for Memory<'_> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = usize> {
    ready(self.copy(position, buffer))
  }

  fn read_now(&mut self, position: u64, buffer: &mut [u8]) -> Option<usize> {
    Some(self.copy(position, buffer))
  }

  fn delivered_before(&self, position: u64) -> bool {
    self.length().is_some_and(|length| position <= length)
  }

  fn length(&self) -> Option<u64> {
    u64::try_from(self.bytes.len()).ok()
  }
}

#[cfg(test)]
mod tests {
  use super::Memory;
  use crate::input::{InternalSource, poll_once};

  #[test]
  fn reads_in_place_and_knows_its_end() {
    let bytes = [7, 8, 9];
    let mut source = Memory::new(&bytes);
    let mut buffer = [0; 2];
    assert_eq!(source.read_now(2, &mut buffer), Some(1));
    assert_eq!(buffer[0], 9);
    assert_eq!(poll_once(source.read_at(0, &mut buffer)), Some(2));
    assert_eq!(buffer, [7, 8]);
    assert_eq!(source.read_now(3, &mut buffer), Some(0));
    assert_eq!(source.read_now(u64::MAX, &mut buffer), Some(0));
    assert_eq!(source.length(), Some(3));
    assert!(source.delivered_before(0) && source.delivered_before(3));
    assert!(!source.delivered_before(4));
  }
}
