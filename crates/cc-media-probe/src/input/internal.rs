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

//! `InternalSource`, the positional source that a walker reads (D8).

/// The positional source that a walker reads, the same for every input (D8). It has two paths: `read_now` serves
/// what the source can give at once, as plain code, and `read_at` makes a read that may wait. Over an input that
/// never waits every future completes at once, so the blocking entry points can poll a walk once with a waker that
/// does nothing (`poll_once`).
///
/// Bytes in memory, the one source of plan Phase 3, task 5, cannot fail. Task 6 gives the reads the error of a
/// source that can, with the adapters of every input.
pub(crate) trait InternalSource {
  /// Reads at most `buffer.len()` bytes at `position`, a read that may wait, and gives how many it read: 0 only at
  /// or past the end, for a buffer that is never empty. A short read is allowed; `fill!` asks again for the rest.
  async fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> usize;

  /// Reads what the source can give at once, without a future: `None` where the read must wait, which `read_at`
  /// then makes.
  fn read_now(&mut self, position: u64, buffer: &mut [u8]) -> Option<usize>;

  /// Whether the byte just before `position` was delivered and is still known, so that a read at `position` that
  /// gave nothing found the end exactly there: the length is `position` exactly when that byte was delivered, or
  /// `position` is 0 (plan section 7.5, "The end of the input is observed").
  fn delivered_before(&self, position: u64) -> bool;

  /// The input's length, where the source knows it without a read.
  fn length(&self) -> Option<u64>;
}
