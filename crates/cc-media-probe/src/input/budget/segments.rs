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

//! `Segments`, a list whose size is not known first and whose order does not need contiguous memory (plan section
//! 7.5, "Growth is bounded by design"): fixed-size segments, each charged to the working memory before it is
//! reserved, and never moved once full, so no second copy of an item ever exists. The list of segments itself is a
//! small contiguous buffer, which grows as one. A list that gives up some of its items moves the others toward its
//! start within the segments that it holds, and releases those left empty (`retain`), and a walk back over it keeps a
//! cursor (`before_mut`), as the review of plan revision 115 asked.

use super::constants::SEGMENT_LENGTH;
use super::{Budget, Room};
use crate::Limit;

/// A list of items in fixed-size segments, charged to the working memory.
#[derive(Debug)]
pub(crate) struct Segments<Item> {
  segments: Vec<Vec<Item>>,
  length: usize,
}

/// A place between two items of a list in segments, where a walk back over it stands: the segment, and the items of
/// that segment before the place. The default is the list's start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cursor {
  segment: usize,
  item: usize,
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
    let open = self
      .segments
      .last_mut()
      .filter(|segment| segment.len() < segment.capacity());
    if let Some(segment) = open {
      segment.push(item);
    } else {
      let segments = &mut self.segments;
      budget.require(Some(&mut *room), |budget| budget.try_reserve_one(segments))?;
      let mut segment: Vec<Item> = budget.require(Some(room), |budget| budget.try_allocate(SEGMENT_LENGTH))?;
      segment.push(item);
      self.segments.push(segment);
    }
    self.length = self.length.saturating_add(1);
    Ok(())
  }

  /// The number of items.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn len(&self) -> usize {
    self.length
  }

  /// Whether the list holds no item.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn is_empty(&self) -> bool {
    self.length == 0
  }

  /// The items in order.
  pub(crate) fn iter(&self) -> impl Iterator<Item = &Item> {
    self.segments.iter().flatten()
  }

  /// The items in order, each to change in place, from either end.
  pub(crate) fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut Item> {
    self.segments.iter_mut().flatten()
  }

  /// The item appended last, to change in place.
  pub(crate) fn last_mut(&mut self) -> Option<&mut Item> {
    self.segments.last_mut().and_then(|segment| segment.last_mut())
  }

  /// The place just past the item appended last.
  pub(crate) fn end_cursor(&self) -> Cursor {
    let segment = self.segments.len().saturating_sub(1);
    let item = self.segments.last().map_or(0, Vec::len);
    Cursor { segment, item }
  }

  /// The item just before `cursor`, to change in place, with the place just before it, from which a walk back goes
  /// on: each segment and each item is passed once however many steps the walk takes, as the review of plan revision
  /// 115 asked, which read a walk back that passed again the items that it had passed cost more with each step.
  pub(crate) fn before_mut(&mut self, cursor: Cursor) -> Option<(Cursor, &mut Item)> {
    let Cursor { mut segment, mut item } = cursor;
    loop {
      if let Some(previous) = item.checked_sub(1) {
        let found = self.segments.get_mut(segment)?.get_mut(previous)?;
        return Some((
          Cursor {
            segment,
            item: previous,
          },
          found,
        ));
      }
      segment = segment.checked_sub(1)?;
      item = self.segments.get(segment).map_or(0, Vec::len);
    }
  }

  /// Keeps the items that `keep` accepts, in order, each moved toward the list's start within the segments' storage,
  /// which makes no second copy of it, and releases each segment left empty, with the list of them once no item is
  /// left, so that the list holds the segments that a list of the kept items alone would, as the review of plan
  /// revision 115 asked, which read the segments of the reasons that a report omits held after the walk needed the
  /// memory. Every segment before the last stays full.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn retain(&mut self, budget: &mut Budget, mut keep: impl FnMut(&mut Item) -> bool) {
    // the segment that the items kept are moved into: those before it are full, and those after it empty
    let (mut filling, mut index) = (0_usize, 0_usize);
    while let Some((before, [segment, ..])) = self.segments.split_at_mut_checked(index) {
      segment.retain_mut(&mut keep);
      while let Some(target) = before.get_mut(filling) {
        let moving = target.capacity().saturating_sub(target.len()).min(segment.len());
        target.extend(segment.drain(..moving));
        if segment.is_empty() {
          break;
        }
        filling = filling.saturating_add(1);
      }
      index = index.saturating_add(1);
    }
    while let Some(empty) = self.segments.pop_if(|segment| segment.is_empty()) {
      budget.free(empty);
    }
    self.length = self.segments.iter().map(Vec::len).sum();
    if self.segments.is_empty() {
      self.release(budget);
    }
  }

  /// The items in order, moved out of the list, whose segments keep their storage and their charges until it is
  /// released, so that the peak of a move into the report is seen (plan section 7.5, "Changing owner"). The
  /// drain knows its length, so a list collected from it is reserved at exactly its length.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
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
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) struct Drain<'list, Item> {
  segments: std::slice::IterMut<'list, Vec<Item>>,
  current: Option<std::vec::Drain<'list, Item>>,
  remaining: usize,
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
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

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl<Item> ExactSizeIterator for Drain<'_, Item> {}

impl<Item: Ord> Segments<Item> {
  /// Whether the list, whose items rise in order, holds `item`: a binary search of the segments' last items finds
  /// the one segment whose range can hold it, and a second searches that segment, so a lookup stays logarithmic
  /// in the list's length and the work that it costs stays bounded, as the review of plan Phase 3, task 7, asked.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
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

  use super::{Cursor, Segments};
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

  /// The review of plan revision 115 read the segments of items given up held: the items kept move toward the start,
  /// in order, the segments left empty are released, the list of them too once no item is left, and a push goes on
  /// after the last item kept.
  #[test]
  fn keeps_the_items_accepted_toward_the_start_and_releases_the_segments_left_empty() {
    let segment = widened(SEGMENT_LENGTH * size_of::<u64>());
    let spine = widened(MINIMUM_CAPACITY * size_of::<Vec<u64>>());
    let mut budget = Budget::new(&Limits::new());
    let mut list = Segments::default();
    let count = widened(3 * SEGMENT_LENGTH + 3);
    for value in 0..count {
      list.push(&mut budget, &mut Optional(0), value).unwrap();
    }
    assert_eq!(budget.working_memory(), spine + 4 * segment);
    // a third of the items fill one segment and one item of a second
    list.retain(&mut budget, |value| *value % 3 == 0);
    let kept: Vec<u64> = (0..count).filter(|value| value % 3 == 0).collect();
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), kept);
    assert_eq!((list.len(), budget.working_memory()), (kept.len(), spine + 2 * segment));
    list.push(&mut budget, &mut Optional(0), count).unwrap();
    assert_eq!(
      (list.iter().nth(kept.len()), list.len()),
      (Some(&count), kept.len() + 1)
    );
    list.retain(&mut budget, |_| false);
    assert!(list.is_empty());
    assert_eq!(budget.working_memory(), 0);
  }

  /// The review of plan revision 115 read a walk back that passed again the items that it had passed: a cursor walks
  /// back over every item of many segments once, each to change in place, and stops at the list's start.
  #[test]
  fn walks_back_over_every_item_of_many_segments_from_a_cursor() {
    let mut budget = Budget::new(&Limits::new());
    let mut list = Segments::default();
    assert!(list.before_mut(list.end_cursor()).is_none());
    let count = widened(2 * SEGMENT_LENGTH + 1);
    for value in 0..count {
      list.push(&mut budget, &mut Optional(0), value).unwrap();
    }
    let mut cursor = list.end_cursor();
    let mut walked = Vec::new();
    while let Some((before, value)) = list.before_mut(cursor) {
      walked.push(std::mem::take(value));
      cursor = before;
    }
    assert_eq!(walked, (0..count).rev().collect::<Vec<_>>());
    assert_eq!(cursor, Cursor::default());
    assert!(list.iter().all(|value| *value == 0));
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
