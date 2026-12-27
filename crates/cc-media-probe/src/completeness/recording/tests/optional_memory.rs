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

//! The text of a reason that waits for the stream inventory as optional memory (plan section 7.5, "Optional memory
//! gives way"), as the fourth review of plan Phase 3, task 13, asked: a text that does not fit takes back the sources'
//! optional blocks first, so that a larger cache never keeps less, and never another text; and the recorder gives
//! back the texts that wait, the one recorded last first, to a buffer that the walk requires.

use std::io::Cursor;

use super::support::{ALL, WALKED, baseline, built, of};
use crate::completeness::recording::{Listing, Shortfalls};
use crate::completeness::{Part, ReasonKind};
use crate::input::{
  BlockCache, Budget, InternalSource, NoOptionalMemory, PART_REASON_CHARGE, Room, Seekable, poll_once,
};
use crate::{Limit, Limits};

/// The size of the tests' cache blocks.
const BLOCK: usize = 64;

/// The text of a damaged field, the detail of the tests' reasons.
const BAD_FIELD: &str = "bad field";

/// A cache of `capacity` blocks of 64 bytes over 256 bytes, which has read the first two blocks' ranges under a
/// working memory of `limit` bytes, with that budget.
fn cache_of(capacity: usize, limit: u64) -> (BlockCache<Seekable<Cursor<Vec<u8>>>>, Budget) {
  let mut cache = BlockCache::sized(Seekable(Cursor::new(vec![0; 4 * BLOCK])), BLOCK, capacity);
  let mut budget = Budget::new(&Limits::new().with_working_memory(limit));
  for position in [0, BLOCK] {
    poll_once(cache.read_at(&mut budget, position as u64, &mut [0; 1]))
      .unwrap()
      .unwrap();
  }
  (cache, budget)
}

/// The detail's text of each reason, in the order recorded.
fn details(shortfalls: &Shortfalls) -> Vec<Option<&str>> {
  shortfalls
    .reasons()
    .iter()
    .map(|recorded| recorded.detail.as_deref())
    .collect()
}

/// The fourth review of plan Phase 3, task 13, read a cache of one block of 64 bytes keep a text under a working
/// memory of 128 bytes, and one of two blocks leave it out after the same reads, with the limit exhausted.
#[test]
fn takes_back_the_source_s_optional_blocks_for_a_text_that_waits() {
  for capacity in [1, 2] {
    let (mut cache, mut budget) = cache_of(capacity, 2 * BLOCK as u64);
    let held = budget.working_memory();
    let mut shortfalls = Shortfalls::new(&WALKED, ALL);
    let reason = of(ReasonKind::DamagedStructure).with_detail(BAD_FIELD);
    shortfalls.fall_short(&mut budget, &mut cache, &[Part::Discovery], &reason);
    assert_eq!(details(&shortfalls), [Some(BAD_FIELD)]);
    assert_eq!(budget.exhausted(), []);
    // The cache of two gave back its block used least recently, and holds what one block holds.
    assert_eq!(
      (held, budget.working_memory()),
      (capacity as u64 * BLOCK as u64, (BLOCK + BAD_FIELD.len()) as u64)
    );
    shortfalls.release(&mut budget);
    cache.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }
}

/// A text that does not fit once the sources gave back their optional blocks is left out, with the working memory
/// exhausted, and never takes the place of a text that waits already.
#[test]
fn leaves_out_a_text_that_does_not_fit_once_the_blocks_are_given_back_and_keeps_the_earlier_one() {
  let (mut cache, mut budget) = cache_of(2, 2 * BLOCK as u64);
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let first = of(ReasonKind::DamagedStructure).with_detail(BAD_FIELD);
  shortfalls.fall_short(&mut budget, &mut cache, &[Part::Discovery], &first);
  let longer = of(ReasonKind::RangeUnavailable).with_detail(&"x".repeat(BLOCK));
  shortfalls.fall_short(&mut budget, &mut cache, &[Part::Tags], &longer);
  assert_eq!(details(&shortfalls), [Some(BAD_FIELD), None]);
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
  shortfalls.release(&mut budget);
  cache.release(&mut budget);
}

/// The recorder gives back the texts that wait, one at each call, the one recorded last first, with the working
/// memory marked exhausted, since the report keeps the reason without its text; once none waits, it gives none, and
/// the reasons that the walk goes on to list are charged without their texts.
#[test]
fn gives_back_the_texts_that_wait_the_one_recorded_last_first() {
  let mut shortfalls = Shortfalls::new(&WALKED, ALL);
  let mut budget = Budget::new(&Limits::new());
  let damaged = of(ReasonKind::DamagedStructure).with_detail(BAD_FIELD);
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Discovery], &damaged);
  let unavailable = of(ReasonKind::RangeUnavailable).with_detail("gone");
  shortfalls.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Tags], &unavailable);
  assert!(shortfalls.make_room(&mut budget));
  assert_eq!(details(&shortfalls), [Some(BAD_FIELD), None]);
  assert_eq!(
    (budget.exhausted(), budget.working_memory()),
    (vec![Limit::WorkingMemory], BAD_FIELD.len() as u64)
  );
  assert!(shortfalls.make_room(&mut budget));
  assert!(!shortfalls.make_room(&mut budget));
  assert_eq!((details(&shortfalls), budget.working_memory()), (vec![None, None], 0));
  shortfalls.reach_inventory(&mut budget);
  let listed: Vec<Listing> = shortfalls.reasons().iter().map(|recorded| recorded.listing).collect();
  assert_eq!(listed, [Listing::Kept, Listing::Kept]);
  assert_eq!(budget.usage().retained_data(), 2 * PART_REASON_CHARGE);
  let statuses = shortfalls.statuses(baseline(), &[]);
  let completeness = built(&mut shortfalls, &mut budget, statuses, 0);
  assert!(
    completeness
      .reasons()
      .iter()
      .all(|reason| reason.reason().detail().is_none())
  );
  assert_eq!(completeness.record().first_stopped(&Limit::WorkingMemory), None);
}
