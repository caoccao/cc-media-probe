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

//! The buffers of working memory (plan section 7.5, "Charge before reserving" and "Growth is bounded by design"):
//! each is charged before it is reserved, fallibly, and its real capacity is read back, since an allocator may hand
//! out more than was asked for. A buffer whose size is known first is reserved once at that size
//! (`try_allocate`); a contiguous buffer that grows is charged at its new capacity while its old one is still
//! charged, so the peak of the move is seen (`try_reserve_one`). The third case, a list of fixed-size segments, is
//! `Segments`.

use std::collections::VecDeque;
use std::mem::size_of;

use super::Budget;
use super::constants::{GROWTH_FACTOR, MINIMUM_CAPACITY};
use crate::Limit;
use crate::utilities::widen;

/// The counter that a reservation is charged to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Counter {
  /// The working memory, of the probe's own buffers.
  WorkingMemory,
  /// The retained data, of what the report keeps.
  RetainedData,
}

/// A charge to a counter, which names its limit when it would not fit.
type Charge = fn(&mut Budget, u64) -> Result<(), Limit>;
/// The return of a charge to a counter.
type Release = fn(&mut Budget, u64);

impl Counter {
  /// How the counter is charged, without marking its limit, and how a charge is returned.
  fn operations(self) -> (Charge, Release) {
    match self {
      Counter::WorkingMemory => (Budget::try_charge_memory, Budget::release_memory),
      Counter::RetainedData => (Budget::try_charge_retained, Budget::release_retained),
    }
  }
}

/// A buffer that reserves its storage at once, fallibly, and knows its capacity.
pub(crate) trait Storage: Default {
  /// The item that the storage holds.
  type Item;

  /// Reserves room for exactly `additional` more items, or says that the allocator refused it.
  fn reserve_exactly(&mut self, additional: usize) -> bool;

  /// The bytes of the storage's capacity.
  fn capacity_bytes(&self) -> u64;
}

impl<Item> Storage for Vec<Item> {
  type Item = Item;

  fn reserve_exactly(&mut self, additional: usize) -> bool {
    self.try_reserve_exact(additional).is_ok()
  }

  fn capacity_bytes(&self) -> u64 {
    bytes_of::<Item>(self.capacity())
  }
}

impl<Item> Storage for VecDeque<Item> {
  type Item = Item;

  fn reserve_exactly(&mut self, additional: usize) -> bool {
    self.try_reserve_exact(additional).is_ok()
  }

  fn capacity_bytes(&self) -> u64 {
    bytes_of::<Item>(self.capacity())
  }
}

impl Storage for String {
  type Item = u8;

  fn reserve_exactly(&mut self, additional: usize) -> bool {
    self.try_reserve_exact(additional).is_ok()
  }

  fn capacity_bytes(&self) -> u64 {
    widen(self.capacity())
  }
}

/// The bytes of `count` items of `Item`, saturated where they do not fit, which no limit then holds.
pub(crate) fn bytes_of<Item>(count: usize) -> u64 {
  widen(count).saturating_mul(widen(size_of::<Item>()))
}

impl Budget {
  /// Charges `wanted` bytes to `counter`, lets `reserve` reserve them and give back the real capacity in bytes, and
  /// corrects the charge to it. A reservation that the allocator refuses returns the whole charge and names the
  /// working memory, as plan section 7.5 asks of a reservation refused after its charge fit; a real capacity that
  /// the limit cannot hold returns it too and names the counter's limit.
  pub(super) fn try_charge_capacity(
    &mut self,
    counter: Counter,
    wanted: u64,
    reserve: impl FnOnce() -> Option<u64>,
  ) -> Result<(), Limit> {
    let (charge, release) = counter.operations();
    charge(self, wanted)?;
    let reserved = reserve();
    #[cfg(test)]
    let reserved = reserved.filter(|_| wanted == 0 || !self.takes_refusal(counter));
    let Some(real) = reserved else {
      release(self, wanted);
      return Err(Limit::WorkingMemory);
    };
    if real < wanted {
      release(self, wanted.saturating_sub(real));
    } else if let Err(limit) = charge(self, real.saturating_sub(wanted)) {
      release(self, wanted);
      return Err(limit);
    }
    Ok(())
  }

  /// A buffer of `capacity` items, charged to `counter` by their bytes before it is reserved; the size is known
  /// first, so it is reserved once and never grows.
  pub(super) fn reserve_counted<Buffer: Storage>(
    &mut self,
    counter: Counter,
    capacity: usize,
  ) -> Result<Buffer, Limit> {
    let mut items = Buffer::default();
    self.try_charge_capacity(counter, bytes_of::<Buffer::Item>(capacity), || {
      items.reserve_exactly(capacity).then(|| items.capacity_bytes())
    })?;
    Ok(items)
  }

  /// A buffer of `capacity` items, a list or a ring, charged to the working memory by their bytes before it is
  /// reserved once.
  pub(crate) fn try_allocate<Buffer: Storage>(&mut self, capacity: usize) -> Result<Buffer, Limit> {
    self.reserve_counted(Counter::WorkingMemory, capacity)
  }

  /// Releases a buffer, a list or a ring, and returns its charge, the bytes of its capacity.
  pub(crate) fn free<Buffer: Storage>(&mut self, items: Buffer) {
    self.release_memory(items.capacity_bytes());
    drop(items);
  }

  /// Makes room for one more item in `items`, a contiguous buffer: a full one grows by `GROWTH_FACTOR` into a new
  /// buffer, charged at its real capacity while the old one is still charged, and the old one is freed after the
  /// move, so a buffer that grows with the input stays within the working memory at its peak. The new buffer is
  /// reserved apart from the old, so a real capacity that the limit cannot hold is dropped with its charge and
  /// leaves `items` as they were, as the review of plan Phase 3, task 7, asked.
  pub(crate) fn try_reserve_one<Item>(&mut self, items: &mut Vec<Item>) -> Result<(), Limit> {
    if items.len() < items.capacity() {
      return Ok(());
    }
    let wanted = items.capacity().saturating_mul(GROWTH_FACTOR).max(MINIMUM_CAPACITY);
    self.try_move_into(items, wanted)
  }

  /// Makes room in `items`, a contiguous buffer, for `wanted` items in all, as `try_reserve_one` does for one more:
  /// a buffer that holds fewer moves into a new one of `GROWTH_FACTOR` times its capacity, held to `most`, and of
  /// `wanted` items at least, so that a buffer that grows a piece at a time moves a number of times that is
  /// logarithmic in its size, never past `most` where `wanted` is within it (plan section 7.5, "Growth is bounded by
  /// design"). The header assemblers of plan Phase 3, task 16, hold their bytes so.
  pub(crate) fn try_grow<Item>(&mut self, items: &mut Vec<Item>, wanted: usize, most: usize) -> Result<(), Limit> {
    if wanted <= items.capacity() {
      return Ok(());
    }
    let grown = items.capacity().saturating_mul(GROWTH_FACTOR).min(most).max(wanted);
    self.try_move_into(items, grown)
  }

  /// Moves `items` into a new buffer of `capacity` items, charged at its real capacity while the old one is still
  /// charged, and frees the old one after the move; a new buffer that does not fit leaves `items` as they were.
  fn try_move_into<Item>(&mut self, items: &mut Vec<Item>, capacity: usize) -> Result<(), Limit> {
    let mut grown: Vec<Item> = self.try_allocate(capacity)?;
    grown.append(items);
    let old = std::mem::replace(items, grown);
    self.free(old);
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::collections::VecDeque;
  use std::mem::size_of;

  use super::bytes_of;
  use crate::completeness::PartReason;
  use crate::input::Budget;
  use crate::{Limit, Limits};

  #[test]
  fn charges_a_buffer_at_its_real_capacity_before_and_returns_it_when_freed() {
    let mut budget = Budget::new(&Limits::new().with_working_memory(64));
    let buffer: Vec<u32> = budget.try_allocate(16).unwrap();
    assert_eq!(budget.working_memory(), bytes_of::<u32>(buffer.capacity()));
    assert_eq!(budget.working_memory(), 64);
    assert_eq!(budget.try_allocate::<Vec<u8>>(1).err(), Some(Limit::WorkingMemory));
    budget.free(buffer);
    let ring: VecDeque<u8> = budget.try_allocate(64).unwrap();
    assert!(ring.capacity() >= 64);
    budget.free(ring);
    assert_eq!((budget.working_memory(), budget.usage().peak_working_memory()), (0, 64));
    // A charge that fits but whose reservation the allocator refuses is returned whole.
    let mut unbounded = Budget::new(&Limits::new().with_working_memory(u64::MAX));
    assert_eq!(
      unbounded.try_allocate::<Vec<u8>>(usize::MAX).err(),
      Some(Limit::WorkingMemory)
    );
    assert_eq!(
      unbounded.try_allocate::<VecDeque<u8>>(usize::MAX).err(),
      Some(Limit::WorkingMemory)
    );
    assert_eq!(unbounded.working_memory(), 0);
    assert_eq!(bytes_of::<u64>(usize::MAX), u64::MAX);
  }

  #[test]
  fn charges_a_contiguous_buffer_s_growth_with_both_capacities_and_returns_the_old_one() {
    let item = u64::try_from(size_of::<u64>()).unwrap();
    // Room for the four items of the first reservation and the eight of the next beside them.
    let mut budget = Budget::new(&Limits::new().with_working_memory(12 * item));
    let mut items: Vec<u64> = Vec::new();
    for value in 0..8 {
      budget.try_reserve_one(&mut items).unwrap();
      items.push(value);
    }
    assert_eq!(items.capacity(), 8);
    assert_eq!(budget.working_memory(), 8 * item);
    assert_eq!(budget.usage().peak_working_memory(), 12 * item);
    // The next growth needs 16 items beside the 8 held, which do not fit; the buffer keeps its items and its charge.
    assert_eq!(budget.try_reserve_one(&mut items), Err(Limit::WorkingMemory));
    assert_eq!(
      (items.len(), items.capacity(), budget.working_memory()),
      (8, 8, 8 * item)
    );
    assert_eq!(items, (0..8).collect::<Vec<u64>>());
    budget.free(items);
    assert_eq!(budget.working_memory(), 0);
  }

  /// The fourth review of plan Phase 3, task 13, read an empty list use up the refusal of the test hook, so that the
  /// text after it was kept.
  #[test]
  fn has_the_allocator_refuse_only_a_retained_reservation_that_needs_an_allocation() {
    let mut budget = Budget::new(&Limits::new());
    budget.refuse_next_retained_reservation();
    // Neither a list, empty or not, nor an empty text takes the refusal up.
    assert_eq!(budget.try_list::<PartReason>(0).map(|list| list.capacity()), Ok(0));
    assert_eq!(budget.try_list::<PartReason>(2).map(|list| list.capacity()), Ok(2));
    assert_eq!(budget.try_retain_copy("").as_deref(), Ok(""));
    // The text that needs an allocation is refused with its charge returned, and the next is kept.
    let retained = budget.usage().retained_data();
    assert_eq!(budget.try_retain_copy("bad field"), Err(Limit::WorkingMemory));
    assert_eq!(budget.usage().retained_data(), retained);
    assert_eq!(budget.try_retain_copy("bad field").as_deref(), Ok("bad field"));
  }
}
