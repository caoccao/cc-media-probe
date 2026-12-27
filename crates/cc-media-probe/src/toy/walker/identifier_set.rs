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

//! `IdentifierSet`, the companion identifiers found so far, so that a repeated identifier is found again in a bounded
//! number of steps however many came before it, as the I/O spike's review found a scan of growing lists quadratic.
//! A validated identifier is at most 16 bytes (`docs/design/toy-format.md` section 2.3), so each is held as one
//! fixed-size key, its bytes padded with zeros, which no identifier holds, in an open-addressing table that never
//! fills beyond half. The hash takes random keys for each set, as the standard library's maps do, so identifiers
//! chosen to collide cannot make the lookups quadratic. The table is a contiguous buffer of working memory: it grows
//! with both tables charged while the keys move (plan section 7.5).

use std::hash::{BuildHasher, RandomState};

use super::constants::{EMPTY_SLOT, KEY_LENGTH, MINIMUM_SLOTS, SLOT_GROWTH, SLOTS_PER_KEY};
use crate::Limit;
use crate::input::{Budget, Room};
use crate::utilities::narrow;

/// The identifiers found, as keys in an open-addressing table.
#[derive(Debug, Default)]
pub(crate) struct IdentifierSet {
  slots: Vec<u128>,
  count: usize,
  hasher: RandomState,
}

impl IdentifierSet {
  /// Adds `identifier`, at most 16 bytes, and says whether it is new. Growing the table is a buffer that the walk
  /// requires, which names the working memory where it does not fit.
  pub(crate) fn insert(&mut self, budget: &mut Budget, room: &mut dyn Room, identifier: &[u8]) -> Result<bool, Limit> {
    let key = key_of(identifier);
    if self.find(key).is_some_and(|index| self.slots.get(index) == Some(&key)) {
      return Ok(false);
    }
    if self.count.saturating_add(1).saturating_mul(SLOTS_PER_KEY) > self.slots.len() {
      self.grow(budget, room)?;
    }
    if let Some(slot) = self.find(key).and_then(|index| self.slots.get_mut(index)) {
      *slot = key;
      self.count = self.count.saturating_add(1);
    }
    Ok(true)
  }

  /// Releases the table and returns its charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    budget.free(std::mem::take(&mut self.slots));
    self.count = 0;
  }

  /// The slot that holds `key`, or else the empty slot where it belongs: probing goes on from the slot that its hash
  /// names, and the table always has an empty slot. `None` for a table not yet reserved.
  fn find(&self, key: u128) -> Option<usize> {
    let mask = self.slots.len().checked_sub(1)?;
    let mut index = narrow(self.hasher.hash_one(key)) & mask;
    loop {
      match self.slots.get(index) {
        Some(&slot) if slot != key && slot != EMPTY_SLOT => index = index.wrapping_add(1) & mask,
        _ => return Some(index),
      }
    }
  }

  /// Doubles the table, the new one charged while the old one still is, and moves every key into it.
  fn grow(&mut self, budget: &mut Budget, room: &mut dyn Room) -> Result<(), Limit> {
    let size = self.slots.len().saturating_mul(SLOT_GROWTH).max(MINIMUM_SLOTS);
    let mut table: Vec<u128> = budget.require(Some(room), |budget| budget.try_allocate(size))?;
    table.resize(size, EMPTY_SLOT);
    let old = std::mem::replace(&mut self.slots, table);
    for key in old.iter().copied().filter(|key| *key != EMPTY_SLOT) {
      if let Some(slot) = self.find(key).and_then(|index| self.slots.get_mut(index)) {
        *slot = key;
      }
    }
    budget.free(old);
    Ok(())
  }
}

/// The key of a validated identifier: its bytes, padded with zero bytes, which no identifier holds, so two
/// identifiers have one key only when they are equal, and no key is the empty slot.
fn key_of(identifier: &[u8]) -> u128 {
  let mut bytes = [0_u8; KEY_LENGTH];
  for (target, byte) in bytes.iter_mut().zip(identifier) {
    *target = *byte;
  }
  u128::from_be_bytes(bytes)
}

#[cfg(test)]
mod tests {
  use std::mem::size_of;

  use super::IdentifierSet;
  use crate::input::{Budget, Memory};
  use crate::{Limit, Limits};

  #[test]
  fn finds_each_identifier_again_and_grows_with_both_tables_charged() {
    let mut budget = Budget::new(&Limits::new());
    let mut room = Memory::new(&[]);
    let mut set = IdentifierSet::default();
    let names: Vec<String> = (0..100).map(|number| format!("name{number}")).collect();
    for name in &names {
      assert_eq!(set.insert(&mut budget, &mut room, name.as_bytes()), Ok(true));
    }
    for name in &names {
      assert_eq!(set.insert(&mut budget, &mut room, name.as_bytes()), Ok(false));
    }
    let slot = u64::try_from(size_of::<u128>()).unwrap();
    assert_eq!(budget.working_memory(), 256 * slot);
    assert_eq!(budget.usage().peak_working_memory(), (256 + 128) * slot);
    set.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
    let mut none = Budget::new(&Limits::new().with_working_memory(0));
    assert_eq!(set.insert(&mut none, &mut room, b"x"), Err(Limit::WorkingMemory));
  }
}
