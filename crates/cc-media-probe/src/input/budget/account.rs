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

//! `Budget`, the one account of a probe (D16, plan section 7.5): the read allowance, the working memory with its
//! peak, the retained data, the decompressed output and the work units, each held exactly to its limit, and the
//! counters that a walk holds against their limits and marks here when one stops it, the per-stream header bytes,
//! which each header assembler holds for its stream (plan Phase 3, task 16), the nesting depth, the streams and the
//! diagnostics.
//!
//! Plan Phase 3, task 7, grew it from the work units of task 5 and the counts of task 6. The retained payloads and
//! the two counters of companion lookup join it with their first consumer, as the maintainer chose before the task
//! on 2026-11-29, so their usage is 0 until then. The decompressed output joined it with the inflater of task 14.

use super::Room;
use super::constants::COUNTER_FLAGS;
use crate::model::Usage;
use crate::utilities::widen;
use crate::{Limit, Limits};

/// The budget of one probe. Every limit is exact: a read is clamped to the read allowance before it is issued, and a
/// buffer is charged before it is reserved, with its real capacity read back after (plan section 7.5).
///
/// A charge of working memory is an attempt that marks nothing, since a cache block beyond the first is optional
/// and one that does not fit stops nothing. A buffer that the probe requires is charged through `require`, which
/// marks the working memory exhausted only when the buffer still does not fit once the sources gave back their
/// optional memory ("Optional memory gives way"), or through `giving_way`, which marks nothing, where its refusal
/// stops no activity.
#[derive(Clone, Debug, Default)]
pub(crate) struct Budget {
  limits: Limits,
  bytes_read: u64,
  working_memory: u64,
  peak_working_memory: u64,
  retained_data: u64,
  decompressed_output: u64,
  work_units: u64,
  /// Which counters ran out, one flag each of `COUNTER_FLAGS`: a fixed-size record, as section 7.5 asks.
  exhausted: u16,
  /// The type of the entries whose lists the allocator is taken to refuse, in the unit tests alone: no allocator
  /// refuses a list of a report's size, and the tests of a report whose list it refuses need one that does.
  #[cfg(test)]
  refused_lists: Option<std::any::TypeId>,
  /// The counter whose next reservation the allocator is taken to refuse once its charge fits, in the unit tests
  /// alone: no allocator refuses a reason's text of a report's size, and the tests of one that it refuses need one
  /// that does.
  #[cfg(test)]
  refused_reservation: Option<super::growth::Counter>,
}

impl Budget {
  /// A budget with nothing charged.
  pub(crate) fn new(limits: &Limits) -> Budget {
    let limits = limits.clone();
    Budget {
      limits,
      ..Budget::default()
    }
  }

  /// The limits of the probe.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn limits(&self) -> &Limits {
    &self.limits
  }

  /// The bytes of a read of `wanted` bytes that the read allowance still allows: all of them, fewer, or none, in
  /// which case no read is issued ("Limits are exact").
  pub(crate) fn allowance(&self, wanted: usize) -> usize {
    left_of(self.limits.bytes_read(), self.bytes_read, wanted)
  }

  /// Counts `bytes` more bytes that a source delivered, which its allowance allowed.
  pub(crate) fn count_read(&mut self, bytes: usize) {
    self.bytes_read = self.bytes_read.saturating_add(widen(bytes));
  }

  /// The bytes of `wanted` bytes of output that the decompressed output still allows an inflate to write: all of
  /// them, fewer, or none, in which case it writes nothing ("Limits are exact").
  #[cfg(feature = "zlib")]
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn output_allowance(&self, wanted: usize) -> usize {
    left_of(self.limits.decompressed_output(), self.decompressed_output, wanted)
  }

  /// Counts `bytes` more bytes that an inflate wrote, which its allowance allowed.
  #[cfg(feature = "zlib")]
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn count_output(&mut self, bytes: usize) {
    self.decompressed_output = self.decompressed_output.saturating_add(widen(bytes));
  }

  /// The work units that the limit still allows, which a parser's call may examine at most (plan section 7.4, "Bound
  /// on repeated work").
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn remaining_work(&self) -> u64 {
    self.limits.work_units().saturating_sub(self.work_units)
  }

  /// Charges `units` work units, or marks them exhausted and names the limit when they would not fit, so that an
  /// allowance of exactly the work present completes it.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn charge_work(&mut self, units: u64) -> Result<(), Limit> {
    let Some(total) = self
      .work_units
      .checked_add(units)
      .filter(|total| *total <= self.limits.work_units())
    else {
      self.exhaust(&Limit::WorkUnits);
      return Err(Limit::WorkUnits);
    };
    self.work_units = total;
    Ok(())
  }

  /// Charges `bytes` of retained data, which the report or an error's partial data will keep, or marks it exhausted
  /// and names the limit when they would not fit, since what they are for is then not kept.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn charge_retained(&mut self, bytes: u64) -> Result<(), Limit> {
    self.try_charge_retained(bytes).inspect_err(|limit| self.exhaust(limit))
  }

  /// Charges `bytes` of retained data, or names the limit when they would not fit, without marking it.
  pub(crate) fn try_charge_retained(&mut self, bytes: u64) -> Result<(), Limit> {
    let total = self
      .retained_data
      .checked_add(bytes)
      .filter(|total| *total <= self.limits.retained_data())
      .ok_or(Limit::RetainedData)?;
    self.retained_data = total;
    Ok(())
  }

  /// Returns a charge of retained data whose data was not kept after all.
  pub(crate) fn release_retained(&mut self, bytes: u64) {
    self.retained_data = self.retained_data.saturating_sub(bytes);
  }

  /// What `keep` gives, whose parts it charges to the retained data one by one, kept whole or not at all, as a
  /// header's fields with its details are: where a limit refuses a part, whether the retained data cannot hold it or
  /// the allocator refuses it, every charge that `keep` made returns, since none of what it charged for is kept, and
  /// the limit is marked exhausted, since what `keep` was for falls short for it (the review of revision 243 of plan
  /// Phase 4, task 8).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn keep_whole<Value>(
    &mut self,
    keep: impl FnOnce(&mut Budget) -> Result<Value, Limit>,
  ) -> Result<Value, Limit> {
    let before = self.retained_data;
    keep(self).inspect_err(|limit| {
      self.retained_data = before;
      self.exhaust(limit);
    })
  }

  /// Charges `bytes` of working memory, or names the limit when they would not fit, without marking it.
  pub(crate) fn try_charge_memory(&mut self, bytes: u64) -> Result<(), Limit> {
    let total = self
      .working_memory
      .checked_add(bytes)
      .filter(|total| *total <= self.limits.working_memory())
      .ok_or(Limit::WorkingMemory)?;
    self.working_memory = total;
    self.peak_working_memory = self.peak_working_memory.max(total);
    Ok(())
  }

  /// Returns a charge of working memory.
  pub(crate) fn release_memory(&mut self, bytes: u64) {
    self.working_memory = self.working_memory.saturating_sub(bytes);
  }

  /// The working memory charged now, which a probe returns whole by its end, as the tests check.
  #[cfg(test)]
  pub(crate) fn working_memory(&self) -> u64 {
    self.working_memory
  }

  /// Has the allocator refuse every list of `Entry` that would allocate from now on, as `try_list` asks it.
  #[cfg(test)]
  pub(crate) fn refuse_lists_of<Entry: 'static>(&mut self) {
    self.refused_lists = Some(std::any::TypeId::of::<Entry>());
  }

  /// Has the allocator refuse the next reservation charged to the retained data at a size above 0, once its charge
  /// fits, as `try_retain_copy` asks it: a text or bytes that need an allocation. A reservation of nothing, such as
  /// an empty text, and a list, which is charged only for the room beyond its entries and which `refuse_lists_of`
  /// refuses, leave the refusal for the next, as the fourth review of plan Phase 3, task 13, asked, which read an
  /// empty list use it up and the text after it kept.
  #[cfg(test)]
  pub(crate) fn refuse_next_retained_reservation(&mut self) {
    self.refused_reservation = Some(super::growth::Counter::RetainedData);
  }

  /// Has the allocator refuse the next reservation charged to the working memory at a size above 0, once its charge
  /// fits, as `refuse_next_retained_reservation` does for the retained data.
  #[cfg(test)]
  pub(crate) fn refuse_next_working_reservation(&mut self) {
    self.refused_reservation = Some(super::growth::Counter::WorkingMemory);
  }

  /// Whether the allocator is taken to refuse this reservation charged to `counter`, which uses the refusal up.
  #[cfg(test)]
  pub(super) fn takes_refusal(&mut self, counter: super::growth::Counter) -> bool {
    self
      .refused_reservation
      .take_if(|refused| *refused == counter)
      .is_some()
  }

  /// Whether the allocator is taken to refuse a list of `Entry`.
  #[cfg(test)]
  pub(crate) fn refuses_lists_of<Entry: 'static>(&self) -> bool {
    self.refused_lists == Some(std::any::TypeId::of::<Entry>())
  }

  /// Runs `charge` for a buffer that the probe requires. Where the working memory refuses it, `room` gives back
  /// optional memory a step at a time, and the charge runs again after each step that gave some, until it fits or
  /// the room gives no more, as the fourth review of plan Phase 3, task 13, asked, whose rooms give back in two
  /// steps at the least (`Rooms`); a charge that still fails, or whose reservation the allocator refused, marks its
  /// limit exhausted (plan section 7.5, "Optional memory gives way"). Each step gives back memory that the room
  /// held, so the steps end.
  pub(crate) fn require<Value>(
    &mut self,
    room: Option<&mut dyn Room>,
    charge: impl FnMut(&mut Budget) -> Result<Value, Limit>,
  ) -> Result<Value, Limit> {
    let result = self.giving_way(room, charge);
    if let Err(limit) = &result {
      self.exhaust(limit);
    }
    result
  }

  /// Runs `charge` as `require` does, `room` giving back optional memory a step at a time while the working memory
  /// refuses it, but marks nothing where it still fails: for a buffer whose refusal stops no activity, as detection's
  /// store of the bytes that it read, which then only lacks the bytes that the buffer would have held, and whose
  /// outcome names the limit where those bytes decide (plan section 7.5, "Optional memory gives way").
  pub(crate) fn giving_way<Value>(
    &mut self,
    room: Option<&mut dyn Room>,
    mut charge: impl FnMut(&mut Budget) -> Result<Value, Limit>,
  ) -> Result<Value, Limit> {
    let mut result = charge(self);
    if let Some(room) = room {
      while matches!(result, Err(Limit::WorkingMemory)) && room.make_room(self) {
        result = charge(self);
      }
    }
    result
  }

  /// Marks `limit` exhausted, one of the counters that the budget keeps; another limit is not this budget's to mark.
  pub(crate) fn exhaust(&mut self, limit: &Limit) {
    if let Some((_, flag)) = COUNTER_FLAGS.iter().find(|(counter, _)| counter == limit) {
      self.exhausted |= flag;
    }
  }

  /// The counters that ran out, in the order of `Limit`, which the record keeps.
  pub(crate) fn exhausted(&self) -> Vec<Limit> {
    COUNTER_FLAGS
      .iter()
      .filter(|(_, flag)| self.exhausted & flag != 0)
      .map(|(limit, _)| limit.clone())
      .collect()
  }

  /// The usage so far, with the peak of the working memory.
  pub(crate) fn usage(&self) -> Usage {
    Usage::counted(
      self.bytes_read,
      self.peak_working_memory,
      self.retained_data,
      self.decompressed_output,
      self.work_units,
    )
  }
}

/// The part of `wanted` that `used` leaves of `limit`: all of it, less, or nothing.
fn left_of(limit: u64, used: u64, wanted: usize) -> usize {
  let remaining = limit.saturating_sub(used);
  usize::try_from(remaining).map_or(wanted, |remaining| remaining.min(wanted))
}

#[cfg(test)]
mod tests {
  use super::Budget;
  use crate::input::Room;
  use crate::{Limit, Limits};

  /// Optional memory of `bytes` that a source can give back once.
  struct Optional {
    bytes: u64,
  }

  impl Room for Optional {
    fn make_room(&mut self, budget: &mut Budget) -> bool {
      budget.release_memory(self.bytes);
      std::mem::take(&mut self.bytes) > 0
    }
  }

  #[test]
  fn charges_work_up_to_its_limit_exactly() {
    let mut budget = Budget::new(&Limits::new().with_work_units(3));
    assert_eq!(budget.charge_work(2), Ok(()));
    assert_eq!(budget.charge_work(1), Ok(()));
    assert_eq!(budget.exhausted(), []);
    assert_eq!(budget.charge_work(1), Err(Limit::WorkUnits));
    assert_eq!(budget.charge_work(u64::MAX), Err(Limit::WorkUnits));
    assert_eq!(budget.usage().work_units(), 3);
    assert_eq!(budget.exhausted(), [Limit::WorkUnits]);
  }

  #[test]
  fn allows_reads_up_to_the_read_limit_exactly() {
    let mut budget = Budget::new(&Limits::new().with_bytes_read(10));
    assert_eq!(budget.allowance(4), 4);
    budget.count_read(4);
    assert_eq!(budget.allowance(64), 6);
    budget.count_read(6);
    assert_eq!((budget.allowance(1), budget.allowance(0)), (0, 0));
    assert_eq!(budget.usage().bytes_read(), 10);
    let unbounded = Budget::new(&Limits::new().with_bytes_read(u64::MAX));
    assert_eq!(unbounded.allowance(usize::MAX), usize::MAX);
    assert_eq!(unbounded.exhausted(), []);
  }

  #[test]
  fn holds_the_retained_data_to_its_limit_and_returns_a_charge() {
    let mut budget = Budget::new(&Limits::new().with_retained_data(10));
    assert_eq!(budget.charge_retained(10), Ok(()));
    assert_eq!(budget.exhausted(), []);
    assert_eq!(budget.charge_retained(1), Err(Limit::RetainedData));
    assert_eq!(budget.charge_retained(u64::MAX), Err(Limit::RetainedData));
    budget.release_retained(4);
    assert_eq!(budget.usage().retained_data(), 6);
    assert_eq!(budget.exhausted(), [Limit::RetainedData]);
  }

  #[test]
  fn keeps_what_is_charged_in_parts_whole_or_not_at_all() {
    let mut budget = Budget::new(&Limits::new().with_retained_data(10));
    budget.charge_retained(3).unwrap();
    let kept = budget.keep_whole(|budget| budget.charge_retained(4).map(|()| 'a'));
    assert_eq!((kept, budget.usage().retained_data()), (Ok('a'), 7));
    // The part that fits returns with the one that does not, whose limit is marked although the charge marks none.
    let refused = budget.keep_whole(|budget| {
      budget.try_charge_retained(2)?;
      budget.try_charge_retained(2)
    });
    assert_eq!((refused, budget.usage().retained_data()), (Err(Limit::RetainedData), 7));
    assert_eq!(budget.exhausted(), [Limit::RetainedData]);
    let refused: Result<(), Limit> = budget.keep_whole(|budget| {
      budget.try_charge_retained(3)?;
      Err(Limit::WorkingMemory)
    });
    assert_eq!(
      (refused, budget.usage().retained_data()),
      (Err(Limit::WorkingMemory), 7)
    );
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory, Limit::RetainedData]);
  }

  #[test]
  fn keeps_the_peak_of_the_working_memory_and_marks_only_a_required_buffer() {
    let mut budget = Budget::new(&Limits::new().with_working_memory(10));
    assert_eq!(budget.try_charge_memory(8), Ok(()));
    assert_eq!(budget.try_charge_memory(3), Err(Limit::WorkingMemory));
    assert_eq!(budget.exhausted(), []);
    budget.release_memory(8);
    assert_eq!(budget.try_charge_memory(u64::MAX), Err(Limit::WorkingMemory));
    assert_eq!((budget.working_memory(), budget.usage().peak_working_memory()), (0, 8));
    // A required buffer takes back the optional memory before it names the limit.
    assert_eq!(budget.try_charge_memory(6), Ok(()));
    let mut optional = Optional { bytes: 6 };
    let taken = budget.require(Some(&mut optional), |budget| budget.try_charge_memory(9));
    assert_eq!((taken, budget.working_memory()), (Ok(()), 9));
    assert_eq!(budget.exhausted(), []);
    let refused = budget.require(Some(&mut optional), |budget| budget.try_charge_memory(2));
    assert_eq!(refused, Err(Limit::WorkingMemory));
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
    assert_eq!(budget.require(None, |budget| budget.try_charge_memory(1)), Ok(()));
  }

  #[test]
  fn keeps_the_exhausted_counters_in_the_order_of_the_record() {
    let mut budget = Budget::new(&Limits::new());
    budget.exhaust(&Limit::Diagnostics);
    budget.exhaust(&Limit::NestingDepth);
    budget.exhaust(&Limit::NestingDepth);
    budget.exhaust(&Limit::BytesRead);
    budget.exhaust(&Limit::SourcesOpened);
    assert_eq!(
      budget.exhausted(),
      [Limit::BytesRead, Limit::NestingDepth, Limit::Diagnostics]
    );
    assert_eq!(budget.limits(), &Limits::new());
  }
}
