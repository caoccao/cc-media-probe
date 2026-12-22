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
//! Phase 4, task 8, part 8b). A byte stream's set that the end of the data cut, or that a byte sequence that no NAL
//! unit holds spoiled, which the walk keeps with the fields that its bytes hold and after which it reads nothing, holds
//! the start of its RBSP alone, so that its RBSP differs from another set's only where the bytes held already do (the
//! review of revision 234). The set that stands for an activated set that the walk holds no bytes of, a configuration
//! record's or one that it read and could not keep, keeps its RBSP in storage of its own, as large as the pool, and
//! the CRC-32 and the length of all of it, so that a later set, whole or cut, shows any difference that its bytes
//! hold, as far as those of the set that stands for it go (the maintainer's choices at the reviews of revisions 237
//! and 239).

use super::constants::{CONTENT_CRC, CONTENT_POOL_BYTES};
use crate::details::h264::constants::MOST_KEPT_SETS;
use crate::utilities::Crc32;

/// The RBSP of the sequence parameter set that stands for an activated set that the walk holds no bytes of
/// (`Activation::compare`): its first bytes, as many as the pool holds, compared byte for byte, and the CRC-32 and the
/// length of all of it, which compare the rest of a longer one, so that a set whole or cut shows any difference within
/// those first bytes, and beyond them one of length or, at the same length, of CRC, while equal CRCs show nothing,
/// since different RBSPs may share one (the maintainer's choices at the reviews of revisions 237 and 239 of plan Phase
/// 4, task 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StandIn {
  /// The RBSP's first bytes.
  bytes: [u8; CONTENT_POOL_BYTES],
  /// The RBSP's bytes, all of them, of which `bytes` holds the first.
  length: usize,
  /// The CRC of all of the RBSP's bytes.
  value: u32,
  /// Whether the RBSP is only the start of the set's.
  partial: bool,
}

impl StandIn {
  /// The stand-in of `content`, a set's RBSP, all of it or its start alone, as the flag beside it says.
  pub(crate) fn of((content, partial): (impl Iterator<Item = u8>, bool)) -> Self {
    let mut stand_in = Self {
      bytes: [0; CONTENT_POOL_BYTES],
      length: 0,
      value: 0,
      partial,
    };
    let mut crc = Crc32::new(CONTENT_CRC);
    for byte in content {
      if let Some(slot) = stand_in.bytes.get_mut(stand_in.length) {
        *slot = byte;
      }
      crc.update(&[byte]);
      stand_in.length = stand_in.length.saturating_add(1);
    }
    stand_in.value = crc.value();
    stand_in
  }

  /// Whether `content`, another set's RBSP, all of it or its start alone, as the flag beside it says, may be the
  /// stand-in's, as `may_agree` says, as far as the stand-in's first bytes, its length and its CRC show it: the same
  /// bytes where both hold all of theirs, or, where one holds its start alone, bytes that start the other's.
  pub(crate) fn may_be(&self, (content, partial): (impl Iterator<Item = u8>, bool)) -> bool {
    let (mut crc, mut length) = (Crc32::new(CONTENT_CRC), 0_usize);
    for byte in content {
      if length < self.length && self.bytes.get(length).is_some_and(|&own| own != byte) {
        return false;
      }
      crc.update(&[byte]);
      length = length.saturating_add(1);
    }
    match (self.partial, partial) {
      _ if length == self.length => crc.value() == self.value,
      (false, false) => false,
      (false, true) => length < self.length,
      (true, false) => length > self.length,
      (true, true) => true,
    }
  }
}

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
  /// Whether the pool holds only the start of the last set's RBSP.
  partial: bool,
}

impl Default for Contents {
  fn default() -> Self {
    Self {
      bytes: [0; CONTENT_POOL_BYTES],
      ends: [0; MOST_KEPT_SETS],
      count: 0,
      full: false,
      partial: false,
    }
  }
}

impl Contents {
  /// Keeps `content`, the RBSP of the next set kept, or its start alone where `partial` says so, and says whether it
  /// fit: once one does not, or the sets kept are 32, none is kept any more.
  pub(crate) fn keep(&mut self, content: impl Iterator<Item = u8>, partial: bool) -> bool {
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
    (self.count, self.partial) = (self.count.saturating_add(1), partial);
    true
  }

  /// Whether the pool holds only the start of the RBSP of the set kept at `index`.
  pub(crate) fn partial(&self, index: usize) -> bool {
    self.partial && index.saturating_add(1) == self.count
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

  /// Whether the sets kept at `first` and `second` may have the same RBSP, as `may_agree` says.
  pub(crate) fn may_agree(&self, first: usize, second: usize) -> bool {
    self.may_hold(first, (self.content(second).iter().copied(), self.partial(second)))
  }

  /// Whether the set kept at `index` may have the RBSP of a set not kept, `content`, all of it or its start alone as
  /// the flag beside it says, as `may_agree` says (the maintainer's choice at the review of revision 236 of plan Phase
  /// 4, task 8).
  pub(crate) fn may_hold(&self, index: usize, content: (impl Iterator<Item = u8>, bool)) -> bool {
    may_agree((self.content(index).iter().copied(), self.partial(index)), content)
  }

  /// Whether the set kept at `index` may have the RBSP of `stand_in`, as `StandIn::may_be` says.
  pub(crate) fn may_match(&self, index: usize, stand_in: &StandIn) -> bool {
    stand_in.may_be((self.content(index).iter().copied(), self.partial(index)))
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

/// Whether two sets may have the same RBSP, each given as its bytes held and whether they are only its start: the same
/// bytes, or, where one holds its start alone, bytes that start the other's (section 7.4.1.2.1).
pub(crate) fn may_agree(
  (mut first, first_partial): (impl Iterator<Item = u8>, bool),
  (mut second, second_partial): (impl Iterator<Item = u8>, bool),
) -> bool {
  loop {
    match (first.next(), second.next()) {
      (Some(one), Some(other)) if one == other => {}
      (None, None) => return true,
      (None, Some(_)) => return first_partial,
      (Some(_), None) => return second_partial,
      (Some(_), Some(_)) => return false,
    }
  }
}
