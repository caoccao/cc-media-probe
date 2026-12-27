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

//! The room for what the walk of a stream's own data keeps outside its reader's state, each list of a fixed length: the
//! working memory holds it before the stream's first byte, reserved whole and fallibly then, so that the reader, a pure
//! function that charges nothing, never allocates (plan section 7.5, "Charge before reserving"; the review of revision
//! 242 of plan Phase 4, task 8). One state of the stream holds the room at a time, and a copy of a state holds none: a
//! state keeps an item after those that its counts name, so that a call that leaves the copy that it saved leaves what
//! that copy names too, and no call copies the items, nor holds them on its thread's stack (R36).

use crate::Limit;
use crate::input::Budget;

/// A list of `count` items, reserved under `budget`, each at its default.
pub(crate) fn room<Item: Clone + Default>(budget: &mut Budget, count: usize) -> Result<Vec<Item>, Limit> {
  let mut items: Vec<Item> = budget.try_allocate(count)?;
  items.resize(count, Item::default());
  Ok(items)
}

/// A list of a fixed length once reserved, and empty before, whose first items a state names by its count.
#[derive(Debug)]
pub(crate) struct Room<Item>(Vec<Item>);

/// A room not reserved.
impl<Item> Default for Room<Item> {
  fn default() -> Self {
    Self(Vec::new())
  }
}

/// A copy of a state holds no room, which one state of a stream holds at a time.
impl<Item> Clone for Room<Item> {
  fn clone(&self) -> Self {
    Self::default()
  }
}

impl<Item: Clone + Default> Room<Item> {
  /// Reserves the room for `count` items, charged to the working memory of `budget` first.
  pub(crate) fn reserve(&mut self, budget: &mut Budget, count: usize) -> Result<(), Limit> {
    self.0 = room(budget, count)?;
    Ok(())
  }

  /// Frees the room, with its charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    budget.free(std::mem::take(&mut self.0));
  }

  /// The first `count` items, none where no room is held.
  pub(crate) fn first(&self, count: usize) -> &[Item] {
    self.0.get(..count).unwrap_or_default()
  }

  /// Puts `item` at `index`, and says whether the room has that place.
  pub(crate) fn put(&mut self, index: usize, item: Item) -> bool {
    self.0.get_mut(index).map(|place| *place = item).is_some()
  }
}
