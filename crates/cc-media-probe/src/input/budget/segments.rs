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

//! `Segments`, a list whose size is not known first and whose order does not need contiguous memory (plan section
//! 7.5, "Growth is bounded by design"): fixed-size segments, each charged to the working memory before it is
//! reserved, and never moved once full, so no second copy of an item ever exists. The list of segments itself is a
//! small contiguous buffer, which grows as one.

use super::constants::SEGMENT_LENGTH;
use super::{Budget, Room};
use crate::Limit;

/// A list of items in fixed-size segments, charged to the working memory.
#[derive(Debug)]
pub(crate) struct Segments<Item> {
  segments: Vec<Vec<Item>>,
  length: usize,
}

impl<Item> Default for Segments<Item> {
  fn default() -> Segments<Item> {
    Segments {
      segments: Vec::new(),
      length: 0,
    }
  }
}

impl<Item> Segments<Item> {
  /// Appends `item`. A full last segment is followed by a new one, a buffer that the walk requires: where the
  /// working memory refuses it, `room` gives back optional memory first, and the limit is named only where it
  /// still does not fit, with `item` not kept.
  pub(crate) fn push(&mut self, budget: &mut Budget, room: &mut dyn Room, item: Item) -> Result<(), Limit> {
    if self
      .segments
      .last()
      .is_none_or(|segment| segment.len() == segment.capacity())
    {
      let segments = &mut self.segments;
      budget.require(Some(&mut *room), |budget| budget.try_reserve_one(segments))?;
      let segment = budget.require(Some(room), |budget| budget.try_allocate(SEGMENT_LENGTH))?;
      self.segments.push(segment);
    }
    if let Some(segment) = self.segments.last_mut() {
      segment.push(item);
      self.length = self.length.saturating_add(1);
    }
    Ok(())
  }

  /// The number of items.
  pub(crate) fn len(&self) -> usize {
    self.length
  }

  /// Whether the list holds no item.
  pub(crate) fn is_empty(&self) -> bool {
    self.length == 0
  }

  /// The items in order.
  pub(crate) fn iter(&self) -> impl Iterator<Item = &Item> {
    self.segments.iter().flatten()
  }

  /// The items in order, each to change in place.
  pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut Item> {
    self.segments.iter_mut().flatten()
  }

  /// The items in order, moved out of the list, whose segments keep their storage and their charges until it is
  /// released, so that the peak of a move into the report is seen (plan section 7.5, "Changing owner"). The
  /// drain knows its length, so a list collected from it is reserved at exactly its length.
  pub(crate) fn drain(&mut self) -> Drain<'_, Item> {
    let remaining = std::mem::take(&mut self.length);
    Drain {
      segments: self.segments.iter_mut(),
      current: None,
      remaining,
    }
  }

  /// Releases every segment and returns its charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    let segments = std::mem::take(&mut self.segments);
    budget.free_spine(segments);
    self.length = 0;
  }
}

/// The items of a list in segments, moved out in order.
#[derive(Debug)]
pub(crate) struct Drain<'list, Item> {
  segments: std::slice::IterMut<'list, Vec<Item>>,
  current: Option<std::vec::Drain<'list, Item>>,
  remaining: usize,
}

impl<Item> Iterator for Drain<'_, Item> {
  type Item = Item;

  fn next(&mut self) -> Option<Item> {
    loop {
      if let Some(item) = self.current.as_mut().and_then(Iterator::next) {
        self.remaining = self.remaining.saturating_sub(1);
        return Some(item);
      }
      self.current = Some(self.segments.next()?.drain(..));
    }
  }

  fn size_hint(&self) -> (usize, Option<usize>) {
    (self.remaining, Some(self.remaining))
  }
}

impl<Item> ExactSizeIterator for Drain<'_, Item> {}

impl<Item: Ord> Segments<Item> {
  /// Whether the list, whose items rise in order, holds `item`: a binary search of the segments' last items finds
  /// the one segment whose range can hold it, and a second searches that segment, so a lookup stays logarithmic
  /// in the list's length and the work that it costs stays bounded, as the review of plan Phase 3, task 7, asked.
  pub(crate) fn contains_sorted(&self, item: &Item) -> bool {
    let index = self
      .segments
      .partition_point(|segment| segment.last().is_some_and(|last| last < item));
    self
      .segments
      .get(index)
      .is_some_and(|segment| segment.binary_search(item).is_ok())
  }
}

impl Budget {
  /// Releases the segments of a list and the list of them, and returns their charges.
  fn free_spine<Item>(&mut self, mut segments: Vec<Vec<Item>>) {
    for segment in segments.drain(..) {
      self.free(segment);
    }
    self.free(segments);
  }
}

#[cfg(test)]
mod tests {
  use std::mem::size_of;

  use super::Segments;
  use crate::input::budget::constants::{MINIMUM_CAPACITY, SEGMENT_LENGTH};
  use crate::input::{Budget, Room};
  use crate::{Limit, Limits};

  /// Bytes of optional memory that a source gives back.
  struct Optional(u64);

  impl Room for Optional {
    fn make_room(&mut self, budget: &mut Budget) -> bool {
      budget.release_memory(self.0);
      std::mem::take(&mut self.0) > 0
    }
  }

  fn widened(count: usize) -> u64 {
    u64::try_from(count).unwrap()
  }

  #[test]
  fn keeps_items_in_segments_charged_before_they_are_reserved_and_never_moved() {
    let segment = widened(SEGMENT_LENGTH * size_of::<u64>());
    let spine = widened(MINIMUM_CAPACITY * size_of::<Vec<u64>>());
    let mut budget = Budget::new(&Limits::new().with_working_memory(spine + 2 * segment));
    let mut list = Segments::default();
    assert!(list.is_empty());
    for value in 0..widened(2 * SEGMENT_LENGTH) {
      list.push(&mut budget, &mut Optional(0), value).unwrap();
    }
    assert_eq!(budget.working_memory(), spine + 2 * segment);
    // A third segment does not fit, so the item is not kept, and the limit is named and marked.
    assert_eq!(list.push(&mut budget, &mut Optional(0), 0), Err(Limit::WorkingMemory));
    assert_eq!(list.len(), 2 * SEGMENT_LENGTH);
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
    assert!(list.contains_sorted(&widened(SEGMENT_LENGTH + 3)));
    assert!(!list.contains_sorted(&widened(3 * SEGMENT_LENGTH)));
    assert_eq!(list.iter().nth(5), Some(&5));
    let drained = list.drain();
    assert_eq!(drained.len(), 2 * SEGMENT_LENGTH);
    let items: Vec<u64> = drained.collect();
    assert_eq!(items.capacity(), 2 * SEGMENT_LENGTH);
    assert_eq!(
      (items.len(), items[SEGMENT_LENGTH]),
      (2 * SEGMENT_LENGTH, widened(SEGMENT_LENGTH))
    );
    assert_eq!((list.len(), budget.working_memory()), (0, spine + 2 * segment));
    list.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }

  #[test]
  fn finds_each_item_of_many_segments_and_none_between_them() {
    let mut budget = Budget::new(&Limits::new());
    let mut list = Segments::default();
    let count = widened(10 * SEGMENT_LENGTH + 3);
    for value in 0..count {
      list.push(&mut budget, &mut Optional(0), 2 * value + 1).unwrap();
    }
    for value in 0..count {
      assert!(list.contains_sorted(&(2 * value + 1)), "{value}");
      assert!(!list.contains_sorted(&(2 * value)), "{value}");
    }
    assert!(!list.contains_sorted(&(2 * count + 1)));
    list.release(&mut budget);
  }

  #[test]
  fn takes_back_optional_memory_before_it_names_the_limit() {
    let segment = widened(SEGMENT_LENGTH * size_of::<u8>());
    let spine = widened(MINIMUM_CAPACITY * size_of::<Vec<u8>>());
    let mut budget = Budget::new(&Limits::new().with_working_memory(spine + segment));
    budget.try_charge_memory(segment).unwrap();
    let mut optional = Optional(segment);
    let mut list = Segments::default();
    list.push(&mut budget, &mut optional, 1_u8).unwrap();
    assert_eq!((list.len(), budget.working_memory()), (1, spine + segment));
    assert_eq!(budget.exhausted(), []);
    list.release(&mut budget);
  }
}
