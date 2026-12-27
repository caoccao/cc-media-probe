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

//! `InternalSource`, the positional source that a walker reads (D8).

use std::io;

use super::{Budget, Delivery, Failure};

/// The positional source that a walker reads, the same for every input (D8): bytes in memory, the block cache over
/// a positional or seekable input, and the forward-only window over a sequential one. It has two read paths:
/// `read_now` serves what the source holds at once, as plain code, and `read_at` makes a read that may wait. Over a
/// blocking input every future completes at once, so the blocking entry points poll a walk once with a waker that
/// does nothing (`poll_once`).
///
/// Every read is made under the probe's budget (plan section 7.5): each read of the input is clamped to the read
/// allowance before it is issued and counted when it delivers, and each buffer of the source is charged to the
/// working memory before it is reserved. A read that a limit keeps from being issued gives `Delivery::Limited`.
pub(crate) trait InternalSource {
  /// Reads at most `buffer.len()` bytes at `position`, a read that may wait, and gives what it delivered: 0 bytes
  /// only at or past the end, for a buffer that is never empty. A short read is allowed; `fill!` asks again for the
  /// rest. The input's own error, other than `ErrorKind::Interrupted`, which is retried, is the read's, with the
  /// position that the input's read asked for, which can lie before `position` (`Failure`).
  async fn read_at(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Result<Delivery, Failure>;

  /// Reads what the source holds at once, without a future and without asking its input: `None` where the read
  /// needs the input, which `read_at` then asks. What it holds needs no buffer of its own, so it never refuses one.
  fn read_now(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery>;

  /// Whether the byte just before `position` was delivered and is still known, so that a read at `position` that
  /// gave nothing found the end exactly there: the length is `position` exactly when that byte was delivered, or
  /// `position` is 0 (plan section 7.5, "The end of the input is observed").
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn delivered_before(&self, position: u64) -> bool;

  /// The input's length where it states one or a read observed it, which an input asks once: bytes in memory know
  /// it, a seekable input seeks to its end, and a caller's source answers `length()`. Where the input states none, as
  /// a caller's source of unknown length and a forward-only input do, the length is the position `P` at which a read
  /// gave nothing after the byte at `P − 1` was delivered, and none where no read observed the end so (`api.md`
  /// section 4.4; plan section 7.5, "The end of the input is observed").
  async fn length(&mut self) -> io::Result<Option<u64>>;

  /// The length that the reads observed, without asking the input: the position `P` at which a read gave nothing
  /// after the byte at `P − 1` was delivered, and none where no read observed the end so. A probe keeps it where the
  /// input's own answer to `length()` fails, as the second review of plan Phase 3, task 6, found (`api.md` section
  /// 4.4). Bytes in memory know their length without a read.
  fn observed_length(&self) -> Option<u64> {
    None
  }

  /// The length that the source knows already, without a read or a query: the length that the input stated where
  /// it was asked, and otherwise the one that the reads observed. Every byte before it is there, so a range that
  /// ends within it needs no read to say so, as the review of plan Phase 3, task 7, found.
  fn known_length(&self) -> Option<u64> {
    self.observed_length()
  }

  /// The position at or before which the reads showed the input to end, without a read or a query: the length that
  /// the source knows, or else the position of a read that gave nothing, which bounds the end without being its
  /// length where the byte before it was not delivered (`api.md` section 4.4). A read past such a position gives
  /// nothing without asking the input, so detection takes the end from here, as the second review of plan Phase 3,
  /// task 18, asked, which read a probe's error give a position that the input was never asked for.
  fn end_bound(&self) -> Option<u64> {
    self.known_length()
  }

  /// How far from the input's start detection can read: a forward-only input's pinned prefix, beyond which no range
  /// is available while detection runs (plan section 8.6), and no bound for any other input, which detection reads
  /// anywhere. So detection never asks for a length that no extension of a forward-only input can give, as the second
  /// review of plan Phase 3, task 6, found.
  fn detection_reach(&self) -> Option<u64> {
    None
  }

  /// Ends detection: a forward-only input keeps the bytes that detection read pinned for the walk, which reads them
  /// first (plan section 8.6). Any other input has nothing to do.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn end_detection(&mut self) {}

  /// Gives back the source's optional memory, with its charge, and says whether it gave any: a block cache's
  /// blocks beyond the one used last, which it holds only to save reads (plan section 7.5, "Optional memory gives
  /// way"). Any other source holds none.
  fn reclaim(&mut self, _budget: &mut Budget) -> bool {
    false
  }

  /// Gives back the source's optional memory for a buffer that the read of the bytes from `from` to `to` requires,
  /// and says whether it gave any: what `reclaim` gives, save where the source asks its input nothing more, which
  /// gives back one block at a time and spares those bytes (`Holdings`, `give_back_sparing`).
  fn reclaim_for(&mut self, budget: &mut Budget, _from: u64, _to: u64) -> bool {
    self.reclaim(budget)
  }

  /// Gives back one block of the source's cache that holds none of the bytes from `from` to `to`, the one that holds
  /// the fewest bytes first, and says whether it gave one back: what a source that asks its input nothing more gives
  /// for a read, since its blocks hold the only copy of their bytes (`Holdings`). Any other source holds none.
  fn give_back_sparing(&mut self, _budget: &mut Budget, _from: u64, _to: u64) -> bool {
    false
  }

  /// Releases every buffer of the source and returns its charge, at the end of the probe.
  fn release(&mut self, _budget: &mut Budget) {}

  /// The bytes that the input delivered, which the source table's entry and the usage count (plan section 7.5).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn bytes_read(&self) -> u64;
}
