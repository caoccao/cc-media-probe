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

//! The lists that the report keeps (plan section 7.5, "Charge before reserving" and "Changing owner"): each
//! reserved fallibly at exactly the number of its entries, which the walk charged to the retained data as it kept
//! them, with room beyond them that the allocator hands out charged too. A list collected from an iterator would
//! reserve room for four entries at the least, uncharged, and abort where the allocator refused it, as the review of
//! plan Phase 3, task 7, measured. A list that cannot be reserved is not kept: each entry's charge is returned, its
//! limit marked, and its entries counted for the caller, who records what the report lacks.

use super::Budget;
use super::growth::{Counter, bytes_of};
use crate::Limit;
use crate::utilities::widen;

/// The entries of a list that the report could not keep: the limit that refused the list, and their number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unlisted {
  /// The limit that refused the list: the working memory where the allocator refused it, or the retained data
  /// where it could not hold the room beyond the entries that the allocator handed out.
  pub(crate) limit: Limit,
  /// The entries not kept.
  pub(crate) count: u64,
}

impl Budget {
  /// A list of room for exactly `count` entries, reserved fallibly: room beyond them that the allocator hands out is
  /// charged to the retained data, and a reservation that the allocator refuses names the working memory, as plan
  /// section 7.5 asks of a reservation refused after its charge fit. Every entry of a report is owned, so `Entry` is
  /// `'static`, which lets the unit tests name the lists that the allocator is taken to refuse: each that would
  /// allocate, since an empty list allocates nothing, as the review of plan Phase 3, task 9, found.
  pub(crate) fn try_list<Entry: 'static>(&mut self, count: usize) -> Result<Vec<Entry>, Limit> {
    #[cfg(test)]
    if bytes_of::<Entry>(count) > 0 && self.refuses_lists_of::<Entry>() {
      return Err(Limit::WorkingMemory);
    }
    let mut list = Vec::new();
    self.try_charge_capacity(Counter::RetainedData, 0, || {
      list.try_reserve_exact(count).ok()?;
      Some(bytes_of::<Entry>(list.capacity().saturating_sub(count)))
    })?;
    Ok(list)
  }

  /// Makes room for one more entry in `list`, one of the few entries that a report's fixed parts give, such as the
  /// links of a segment: its entries move into a list of exactly one more, which the entry's own charge pays for.
  pub(crate) fn try_lengthen<Entry: 'static>(&mut self, list: &mut Vec<Entry>) -> Result<(), Limit> {
    let count = list.len();
    let mut longer = self.try_list(count.saturating_add(1))?;
    longer.append(list);
    let shorter = std::mem::replace(list, longer);
    self.drop_list(shorter, count);
    Ok(())
  }

  /// Drops a list reserved for `count` entries that the report does not keep after all, and returns the charge of
  /// the room beyond them.
  pub(crate) fn drop_list<Entry>(&mut self, list: Vec<Entry>, count: usize) {
    self.release_retained(bytes_of::<Entry>(list.capacity().saturating_sub(count)));
    drop(list);
  }

  /// The entries that `entry` makes of `items`, each charged at what `charge` gives, in a list reserved at exactly
  /// their number; or, where it cannot be reserved, none of them, as `unlisted` says.
  pub(crate) fn listed<Item, Entry: 'static>(
    &mut self,
    items: impl ExactSizeIterator<Item = Item>,
    charge: impl Fn(&Item) -> u64,
    entry: impl FnMut(Item) -> Entry,
  ) -> Result<Vec<Entry>, Unlisted> {
    match self.try_list(items.len()) {
      Ok(mut list) => {
        list.extend(items.map(entry));
        Ok(list)
      }
      Err(limit) => Err(self.unlisted(items, charge, limit)),
    }
  }

  /// Gives up `items`, which a list that `limit` refused would have held: each item's charge, which `charge` gives,
  /// is returned and the limit is marked exhausted, since it kept them from being stored.
  pub(crate) fn unlisted<Item>(
    &mut self,
    items: impl ExactSizeIterator<Item = Item>,
    charge: impl Fn(&Item) -> u64,
    limit: Limit,
  ) -> Unlisted {
    let count = widen(items.len());
    for item in items {
      self.release_retained(charge(&item));
    }
    self.exhaust(&limit);
    Unlisted { limit, count }
  }
}

#[cfg(test)]
mod tests {
  use crate::input::Budget;
  use crate::{Limit, Limits};

  #[test]
  fn reserves_a_list_at_exactly_its_entries_and_gives_up_one_that_it_cannot_reserve() {
    let mut budget = Budget::new(&Limits::new().with_retained_data(30));
    budget.charge_retained(30).unwrap();
    let list = budget
      .listed([10_u64, 20].into_iter(), |charge| *charge, |charge| charge * 2)
      .unwrap();
    assert_eq!((list.capacity(), list), (2, vec![20, 40]));
    let one: Vec<u8> = budget.try_list(1).unwrap();
    assert_eq!(one.capacity(), 1);
    budget.drop_list(one, 1);
    // A list that grows by one entry at a time has room for no more, and what it holds moves with it.
    let mut few = Vec::new();
    for entry in [1_u8, 2, 3] {
      budget.try_lengthen(&mut few).unwrap();
      few.push(entry);
      assert_eq!(few.capacity(), few.len());
    }
    assert_eq!((few, budget.usage().retained_data()), (vec![1, 2, 3], 30));
    // A list that the allocator refuses names the working memory, and its entries' charges are returned.
    let refused = budget.try_list::<u64>(usize::MAX).unwrap_err();
    assert_eq!(refused, Limit::WorkingMemory);
    let unlisted = budget.unlisted([10_u64, 20].into_iter(), |charge| *charge, refused);
    assert_eq!((unlisted.limit, unlisted.count), (Limit::WorkingMemory, 2));
    assert_eq!(budget.usage().retained_data(), 0);
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
  }
}
