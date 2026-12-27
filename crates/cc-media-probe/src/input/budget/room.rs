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

//! `Room`, what gives back optional memory when a buffer that the probe requires does not fit (plan section 7.5,
//! "Optional memory gives way"): every internal source, whose block cache holds its blocks beyond the first only to
//! save reads, and `Sparing`, a source's room for the buffer of a read, which spares the read's bytes where the
//! source asks its input nothing more; the record of a walk's parts (`completeness::Shortfalls`), whose reasons that wait for the stream
//! inventory hold their details' texts only for the report; `Rooms`, two rooms that give back in order; and
//! `NoOptionalMemory`, for a conversion that runs where no source is open, as the values' fuzzing entry point
//! converts.

use super::Budget;
use crate::input::InternalSource;

/// What can give back optional memory.
pub(crate) trait Room {
  /// Gives back optional memory, with its charge, and says whether it gave any. A room may give back in steps, the
  /// next at each call, so a buffer that still does not fit asks again until it fits or the room gives none.
  fn make_room(&mut self, budget: &mut Budget) -> bool;
}

impl<Source: InternalSource> Room for Source {
  fn make_room(&mut self, budget: &mut Budget) -> bool {
    self.reclaim(budget)
  }
}

/// The room of a source for a buffer that the read of the bytes from `from` to `to` requires: its optional memory,
/// which a source that asks its input nothing more gives back one block at a time, sparing those bytes
/// (`InternalSource::reclaim_for`), as the second review of G3.6's items asked of detection's reads.
pub(crate) struct Sparing<'source, Source> {
  source: &'source mut Source,
  from: u64,
  to: u64,
}

impl<'source, Source> Sparing<'source, Source> {
  /// The room of `source` for a buffer of the read of the bytes from `from` to `to`.
  pub(crate) fn new(source: &'source mut Source, from: u64, to: u64) -> Sparing<'source, Source> {
    Sparing { source, from, to }
  }
}

impl<Source: InternalSource> Room for Sparing<'_, Source> {
  fn make_room(&mut self, budget: &mut Budget) -> bool {
    self.source.reclaim_for(budget, self.from, self.to)
  }
}

/// The room where no source is open: it holds no optional memory, so it gives none back.
#[derive(Debug)]
pub(crate) struct NoOptionalMemory;

impl Room for NoOptionalMemory {
  fn make_room(&mut self, _budget: &mut Budget) -> bool {
    false
  }
}

/// Two rooms, of which the first gives back its optional memory before the second gives back any (plan section 7.5,
/// "Optional memory gives way"): a walk's sources, whose optional blocks cost only reads to take again, before the
/// texts of the reasons that wait for the stream inventory, which cost their details, as the fourth review of plan
/// Phase 3, task 13, asked, which read a text that waited end a walk whose diagnostic its working memory left out.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) struct Rooms<'room> {
  /// The room that gives back first.
  first: &'room mut dyn Room,
  /// The room that gives back once the first has nothing left to give.
  then: &'room mut dyn Room,
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl<'room> Rooms<'room> {
  /// The rooms `first` and `then`, which give back in that order.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(first: &'room mut dyn Room, then: &'room mut dyn Room) -> Rooms<'room> {
    Rooms { first, then }
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Room for Rooms<'_> {
  fn make_room(&mut self, budget: &mut Budget) -> bool {
    self.first.make_room(budget) || self.then.make_room(budget)
  }
}

#[cfg(test)]
mod tests {
  use super::{NoOptionalMemory, Room, Rooms};
  use crate::input::Budget;
  use crate::{Limit, Limits};

  /// Optional memory held in steps of `bytes`, which gives back one step at each call and counts the calls.
  struct Steps {
    steps: Vec<u64>,
    calls: usize,
  }

  impl Room for Steps {
    fn make_room(&mut self, budget: &mut Budget) -> bool {
      self.calls = self.calls.saturating_add(1);
      self
        .steps
        .pop()
        .inspect(|bytes| budget.release_memory(*bytes))
        .is_some()
    }
  }

  #[test]
  fn gives_back_the_first_room_s_memory_before_any_of_the_second_s() {
    let mut budget = Budget::new(&Limits::new().with_working_memory(10));
    budget.try_charge_memory(10).unwrap();
    let mut blocks = Steps {
      steps: vec![4],
      calls: 0,
    };
    let mut texts = Steps {
      steps: vec![1, 2, 3],
      calls: 0,
    };
    let mut rooms = Rooms::new(&mut blocks, &mut texts);
    // The blocks give back 4 bytes, enough for 4: the texts give back none.
    let taken = budget.require(Some(&mut rooms), |budget| budget.try_charge_memory(4));
    assert_eq!((taken, budget.exhausted()), (Ok(()), vec![]));
    assert_eq!((blocks.steps.len(), texts.steps.len()), (0, 3));
    // 5 bytes need the texts' last two steps, one at a time, and leave the first.
    let mut rooms = Rooms::new(&mut blocks, &mut texts);
    let taken = budget.require(Some(&mut rooms), |budget| budget.try_charge_memory(5));
    assert_eq!((taken, texts.steps.as_slice(), texts.calls), (Ok(()), &[1][..], 2));
    // What both cannot hold names the limit once neither gives any more.
    let mut rooms = Rooms::new(&mut blocks, &mut texts);
    let refused = budget.require(Some(&mut rooms), |budget| budget.try_charge_memory(2));
    assert_eq!(
      (refused, budget.exhausted()),
      (Err(Limit::WorkingMemory), vec![Limit::WorkingMemory])
    );
    assert_eq!((texts.steps.len(), texts.calls), (0, 4));
    assert!(!NoOptionalMemory.make_room(&mut budget));
  }
}
