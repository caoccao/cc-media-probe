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

//! `SourceCounter`, which counts the reads of every source that the library opens itself, and `SourceCounts`, what
//! it counted for one source (`docs/design/test-kit.md` section 7).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::source::SourceIdentifier;
use crate::utilities::widen;

/// What a counter saw of one source: its read calls, the bytes that they delivered, and its seeks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceCounts {
  read_calls: u64,
  bytes_delivered: u64,
  seeks: u64,
}

impl SourceCounts {
  /// The read calls that the library made of the source, each counted once it gave its result.
  #[must_use]
  pub fn read_calls(&self) -> u64 {
    self.read_calls
  }

  /// The bytes that those calls delivered.
  #[must_use]
  pub fn bytes_delivered(&self) -> u64 {
    self.bytes_delivered
  }

  /// The seeks that the library made of the source.
  #[must_use]
  pub fn seeks(&self) -> u64 {
    self.seeks
  }
}

/// Counts the reads of every source that the library opens itself, inside the real adapter over the real file: the
/// file of `probe_file` and `detect_file`, blocking and async, and from plan Phase 14, task 1, each companion that
/// the built-in resolver opens. A clone shares the one counter, so a test keeps a clone and reads its counts after
/// the probe.
#[derive(Clone, Debug, Default)]
pub struct SourceCounter {
  counts: Arc<Mutex<BTreeMap<u64, SourceCounts>>>,
}

impl SourceCounter {
  /// A counter that has counted nothing.
  #[must_use]
  pub fn new() -> SourceCounter {
    SourceCounter::default()
  }

  /// What the counter saw of the source `source`, nothing for one that it never saw.
  #[must_use]
  pub fn counts(&self, source: SourceIdentifier) -> SourceCounts {
    self.locked().get(&source.value()).copied().unwrap_or_default()
  }

  /// What the counter saw of the primary input, source 0.
  #[must_use]
  pub fn primary(&self) -> SourceCounts {
    self.counts(SourceIdentifier::primary())
  }

  /// Counts a read call of the source `source` that delivered `bytes`.
  pub(crate) fn count_read(&self, source: u64, bytes: usize) {
    let mut counts = self.locked();
    let entry = counts.entry(source).or_default();
    entry.read_calls = entry.read_calls.saturating_add(1);
    entry.bytes_delivered = entry.bytes_delivered.saturating_add(widen(bytes));
  }

  /// Counts a seek of the source `source`.
  pub(crate) fn count_seek(&self, source: u64) {
    let mut counts = self.locked();
    let entry = counts.entry(source).or_default();
    entry.seeks = entry.seeks.saturating_add(1);
  }

  /// The counts, whose lock a panic elsewhere never keeps: they are plain numbers, each valid on its own.
  fn locked(&self) -> MutexGuard<'_, BTreeMap<u64, SourceCounts>> {
    self.counts.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

#[cfg(test)]
mod tests {
  use super::{SourceCounter, SourceCounts};
  use crate::source::SourceIdentifier;

  #[test]
  fn counts_each_source_apart_and_shares_its_counts_with_every_clone() {
    let counter = SourceCounter::new();
    let kept = counter.clone();
    counter.count_read(0, 5);
    counter.count_read(0, 0);
    counter.count_seek(0);
    counter.count_seek(1);
    let primary = kept.primary();
    assert_eq!(kept.counts(SourceIdentifier::primary()), primary);
    assert_eq!(
      (primary.read_calls(), primary.bytes_delivered(), primary.seeks()),
      (2, 5, 1)
    );
    assert_eq!(kept.counts(SourceIdentifier::sample(1)).seeks(), 1);
    assert_eq!(kept.counts(SourceIdentifier::sample(2)), SourceCounts::default());
  }
}
