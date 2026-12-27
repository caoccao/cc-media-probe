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

//! The toy walker's memory (plan section 7.5): the text of a reason that waits for the stream inventory, which the
//! walk frees with its storage, holds no longer than the walk needs it, and gives back to a buffer that the walk
//! requires, the one recorded last first, once the source gave back its optional blocks.

use std::io::Cursor;

use super::super::constants::WALKED_PARTS;
use super::super::{FindingKind, Walk};
use super::support::truncated;
use crate::input::{BlockCache, InternalSource, NoOptionalMemory, Seekable, poll_once};
use crate::{Limit, Limits, Prober};

/// A walk frees with its storage the text of each reason that waits for the stream inventory, which its working memory
/// holds, as the second review of plan Phase 3, task 13, asked. The toy format records no detail of its own, so the
/// tests give one.
#[test]
fn frees_with_its_storage_the_text_of_a_reason_that_waits_for_the_inventory() {
  let mut walk = Walk::new(&Prober::new());
  walk.fall_short(
    &mut NoOptionalMemory,
    &WALKED_PARTS,
    &truncated().with_detail("cut inside the first element"),
  );
  assert!(walk.budget.working_memory() > 0);
  walk.release();
  assert_eq!(walk.budget.working_memory(), 0);
}

/// A stop before the inventory holds no text, since the walk's error keeps no list, so its diagnostics have the
/// working memory: the third review of plan Phase 3, task 13, read a stop whose text of 900 bytes stood for each of
/// three parts leave a diagnostic out of a working memory of 3,000 bytes, which an empty detail left room for.
#[test]
fn keeps_the_diagnostic_after_a_stop_whose_reason_carries_a_detail() {
  let limits = Limits::new().with_working_memory(3000);
  for detail in [String::new(), "cut".repeat(300)] {
    let mut walk = Walk::new(&Prober::new().with_limits(limits.clone()));
    walk.stop(&WALKED_PARTS, &truncated().with_detail(&detail));
    walk.record(&mut NoOptionalMemory, Some(12), FindingKind::TruncatedElement, None);
    let kept = (
      walk.budget.working_memory(),
      walk.findings.omitted(),
      walk.budget.exhausted(),
    );
    assert!(kept.0 > 0 && kept.1 == 0 && kept.2.is_empty(), "{kept:?}");
    walk.release();
  }
}

/// The working memory that the storage of a walk's first diagnostic takes.
fn diagnostic_storage() -> u64 {
  let mut alone = Walk::new(&Prober::new());
  alone.record(&mut NoOptionalMemory, Some(12), FindingKind::TruncatedElement, None);
  let storage = alone.budget.working_memory();
  alone.release();
  storage
}

/// Whether each reason, in the order recorded, holds its detail's text.
fn holding(walk: &Walk) -> Vec<bool> {
  walk
    .shortfalls
    .reasons()
    .iter()
    .map(|recorded| recorded.detail.is_some())
    .collect()
}

/// The fourth review of plan Phase 3, task 13, read a reason that the walk went on after, whose text of 900 bytes
/// stood for each of three parts, leave a diagnostic out of a working memory of 3,000 bytes and end the walk with the
/// working memory named, where an empty detail went on. A buffer that the walk requires takes back the texts that
/// wait, the one recorded last first, and no more than it needs.
#[test]
fn gives_back_the_texts_that_wait_to_a_buffer_that_the_walk_requires_the_last_first() {
  // Room for the diagnostic's storage beside two of three texts of 100 bytes, or beside none of 900.
  let cases = [
    (100, diagnostic_storage() + 200, [true, true, false]),
    (900, 3000, [false, false, false]),
  ];
  for (length, limit, held) in cases {
    let mut walk = Walk::new(&Prober::new().with_limits(Limits::new().with_working_memory(limit)));
    let reason = truncated().with_detail(&"x".repeat(length));
    walk.fall_short(&mut NoOptionalMemory, &WALKED_PARTS, &reason);
    walk.record(&mut NoOptionalMemory, Some(12), FindingKind::TruncatedElement, None);
    assert_eq!(
      (walk.findings.omitted(), walk.ended, holding(&walk)),
      (0, false, held.to_vec())
    );
    assert_eq!(walk.budget.exhausted(), [Limit::WorkingMemory]);
    walk.release();
    assert_eq!(walk.budget.working_memory(), 0);
  }
}

/// A buffer that the walk requires takes back the source's optional blocks, which cost only reads, before the texts
/// that wait, which cost their details, and marks nothing where the blocks were enough.
#[test]
fn takes_back_the_source_s_optional_blocks_before_the_texts_that_wait() {
  let block = 64;
  let limit = diagnostic_storage() + 300 + block;
  let mut walk = Walk::new(&Prober::new().with_limits(Limits::new().with_working_memory(limit)));
  let mut cache = BlockCache::sized(Seekable(Cursor::new(vec![0; 256])), 64, 2);
  for position in [0, block] {
    poll_once(cache.read_at(&mut walk.budget, position, &mut [0; 1]))
      .unwrap()
      .unwrap();
  }
  walk.fall_short(&mut cache, &WALKED_PARTS, &truncated().with_detail(&"x".repeat(100)));
  walk.record(&mut cache, Some(12), FindingKind::TruncatedElement, None);
  assert_eq!((walk.findings.omitted(), holding(&walk)), (0, vec![true, true, true]));
  assert_eq!(walk.budget.exhausted(), []);
  assert_eq!(walk.budget.working_memory(), limit);
  walk.release();
  cache.release(&mut walk.budget);
  assert_eq!(walk.budget.working_memory(), 0);
}
