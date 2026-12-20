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

//! ITU-T H.264, sections 7.4.1 and 7.4.1.2.1: the RBSP of each sequence parameter set that the walk of a stream's own
//! data keeps, in a pool of 8 KiB of storage of a fixed size, so that the activated set's content can be compared byte
//! for byte with a set of its identifier read after the buffering-period message that activated it (`api.md` section
//! 11.5). A set whose RBSP does not fit in what the pool has left is counted as omitted, as the 33rd set is, and so is
//! every sequence parameter set after it, so that the sets kept are the first read (the maintainer's choice at plan
//! Phase 4, task 8, part 8b).

use super::constants::CONTENT_POOL_BYTES;
use crate::details::h264::constants::MOST_KEPT_SETS;

/// The RBSP of each sequence parameter set kept, in the order kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Contents {
  /// The pool: each set's RBSP after the one before it.
  bytes: [u8; CONTENT_POOL_BYTES],
  /// The end of each set's RBSP in the pool, the start of the next.
  ends: [usize; MOST_KEPT_SETS],
  /// The sets whose RBSP the pool holds.
  count: usize,
  /// Whether a set's RBSP did not fit, after which none is kept.
  full: bool,
}

impl Default for Contents {
  fn default() -> Self {
    Self {
      bytes: [0; CONTENT_POOL_BYTES],
      ends: [0; MOST_KEPT_SETS],
      count: 0,
      full: false,
    }
  }
}

impl Contents {
  /// Keeps `content`, the RBSP of the next set kept, and says whether it fit: once one does not, or the sets kept are
  /// 32, none is kept any more.
  pub(crate) fn keep(&mut self, content: impl Iterator<Item = u8>) -> bool {
    let start = self.used();
    if self.full || self.count >= MOST_KEPT_SETS {
      return false;
    }
    let mut end = start;
    for byte in content {
      let Some(slot) = self.bytes.get_mut(end) else {
        self.full = true;
        return false;
      };
      *slot = byte;
      end = end.saturating_add(1);
    }
    if let Some(slot) = self.ends.get_mut(self.count) {
      *slot = end;
    }
    self.count = self.count.saturating_add(1);
    true
  }

  /// The RBSP of the set kept at `index`, empty where none is.
  pub(crate) fn content(&self, index: usize) -> &[u8] {
    let start = index
      .checked_sub(1)
      .and_then(|before| self.ends.get(before))
      .copied()
      .unwrap_or_default();
    let end = self
      .ends
      .get(index)
      .copied()
      .filter(|_| index < self.count)
      .unwrap_or(start);
    self.bytes.get(start..end).unwrap_or_default()
  }

  /// The bytes of the pool that the sets kept fill.
  fn used(&self) -> usize {
    self
      .count
      .checked_sub(1)
      .and_then(|last| self.ends.get(last))
      .copied()
      .unwrap_or_default()
  }
}
