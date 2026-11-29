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

//! `BlockCache`, the seekable path: positional reads of a raw input through a cache of aligned blocks (plan section
//! 8.7), so that a walk that reads a file's end, or reads a range twice, asks its input once for each block. A
//! pending read is asked again with the same range, since the future holds it until it is ready (`api.md` section
//! 9.3, "Repeated requests").

use std::io;

use super::blocks::{Blocks, Step};
use super::constants::{BLOCK_SIZE, CACHED_BLOCKS};
use super::raw::retried;
use super::{Delivery, Failure, InternalSource, RawPositional};

/// A positional or seekable input read through a block cache.
#[derive(Debug)]
pub(crate) struct BlockCache<Raw> {
  raw: Raw,
  blocks: Blocks,
  /// Whether the input's length was asked, which it is once.
  length_asked: bool,
  /// The input's length, once asked, where it states one.
  length: Option<u64>,
}

impl<Raw> BlockCache<Raw> {
  /// The cache over `raw`, with the library's block size and number of blocks.
  pub(crate) fn new(raw: Raw) -> BlockCache<Raw> {
    BlockCache::sized(raw, BLOCK_SIZE, CACHED_BLOCKS)
  }

  /// The cache over `raw`, with `capacity` blocks of `block_size` bytes.
  pub(crate) fn sized(raw: Raw, block_size: usize, capacity: usize) -> BlockCache<Raw> {
    BlockCache {
      raw,
      blocks: Blocks::new(block_size, capacity),
      length_asked: false,
      length: None,
    }
  }
}

impl<Raw: RawPositional> InternalSource for BlockCache<Raw> {
  async fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure> {
    loop {
      let (index, at, length) = match self.blocks.step(position, buffer) {
        Step::Served(count) => return Ok(Delivery::Bytes(count)),
        Step::End => return Ok(Delivery::Bytes(0)),
        Step::Read {
          index,
          position: at,
          length,
        } => (index, at, length),
      };
      let Some(target) = self.blocks.target(index, length) else {
        return Ok(Delivery::Bytes(0));
      };
      let count = retried!(self.raw.read_at(at, target).await).map_err(|cause| Failure { position: at, cause })?;
      self.blocks.complete(index, at, length, count);
    }
  }

  fn read_now(&mut self, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
    match self.blocks.step(position, buffer) {
      Step::Served(count) => Some(Delivery::Bytes(count)),
      Step::End => Some(Delivery::Bytes(0)),
      Step::Read { .. } => None,
    }
  }

  fn delivered_before(&self, position: u64) -> bool {
    self.blocks.delivered_before(position)
  }

  /// The length that the input states, which is exact without a read, or else the one that a read observed.
  async fn length(&mut self) -> io::Result<Option<u64>> {
    if !self.length_asked {
      self.length = retried!(self.raw.length().await)?;
      self.length_asked = true;
    }
    Ok(self.length.or_else(|| self.blocks.observed_length()))
  }

  fn observed_length(&self) -> Option<u64> {
    self.blocks.observed_length()
  }

  fn bytes_read(&self) -> u64 {
    self.blocks.delivered()
  }
}

#[cfg(test)]
mod tests {
  use std::io::{self, Cursor};

  use super::BlockCache;
  use crate::input::tests::{Interrupting, run};
  use crate::input::{Delivery, InternalSource, Seekable, poll_once};

  #[test]
  fn serves_a_range_read_once_from_its_block_and_asks_the_length_once() -> io::Result<()> {
    let mut cache = BlockCache::sized(Seekable(Cursor::new((0..20).collect::<Vec<u8>>())), 8, 2);
    let mut buffer = [0; 4];
    assert_eq!(cache.read_now(2, &mut buffer), None);
    assert_eq!(
      poll_once(cache.read_at(2, &mut buffer)).unwrap().unwrap(),
      Delivery::Bytes(4)
    );
    assert_eq!(buffer, [2, 3, 4, 5]);
    assert_eq!(cache.read_now(6, &mut buffer), Some(Delivery::Bytes(2)));
    assert_eq!(cache.bytes_read(), 8);
    assert_eq!(poll_once(cache.length()).unwrap()?, Some(20));
    assert_eq!(poll_once(cache.length()).unwrap()?, Some(20));
    assert_eq!(
      poll_once(cache.read_at(20, &mut buffer)).unwrap().unwrap(),
      Delivery::Bytes(0)
    );
    assert_eq!(cache.read_now(21, &mut buffer), Some(Delivery::Bytes(0)));
    assert!(cache.delivered_before(20) && cache.delivered_before(2) && !cache.delivered_before(21));
    Ok(())
  }

  #[test]
  fn retries_an_interrupted_read_and_keeps_what_arrived_before_a_failure() {
    let mut cache = BlockCache::sized(Interrupting::new(b"abcdefgh", Some(6)), 4, 2);
    let mut buffer = [0; 8];
    let (first, _) = run(cache.read_at(0, &mut buffer));
    assert_eq!(first.unwrap(), Delivery::Bytes(4));
    assert_eq!(&buffer[..4], b"abcd");
    let (served, _) = run(cache.read_at(4, &mut buffer));
    assert_eq!(served.unwrap(), Delivery::Bytes(2));
    // The read of the block's rest at 6 fails, whatever position the walker wanted inside it.
    let failed = run(cache.read_at(7, &mut buffer)).0.unwrap_err();
    assert_eq!((failed.position, failed.cause.kind()), (6, io::ErrorKind::BrokenPipe));
    assert_eq!(cache.bytes_read(), 6);
    assert!(cache.delivered_before(6));
    let (length, _) = run(cache.length());
    assert_eq!(length.unwrap(), None);
  }
}
