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
//! `Workspace`, the working memory of a conversion that runs during a walk: the probe's budget and the source's
//! `Room`. Each list of limbs of the exact fractions' naturals, and each list of a declared media type's parameter
//! names, is a buffer that the probe requires, charged to the working memory before it is reserved and returned when
//! it is given back; where the working memory refuses it, the source gives back its optional cache blocks first, and
//! the limit is named only where the list still does not fit (plan section 7.5, "Optional memory gives way"), as the
//! second review of plan Phase 3, task 10, asked, which found 1/2 refused with half of the working memory held by
//! optional blocks.

use super::{Budget, Room};
use crate::Limit;
use crate::utilities::LimbSource;

/// The budget of a conversion and what gives back optional memory where a buffer that it requires does not fit.
pub(crate) struct Workspace<'walk> {
  /// The probe's budget.
  budget: &'walk mut Budget,
  /// What gives back optional memory: the source.
  room: &'walk mut dyn Room,
}

impl<'walk> Workspace<'walk> {
  /// The workspace of `budget`, whose optional memory `room` gives back.
  pub(crate) fn new(budget: &'walk mut Budget, room: &'walk mut dyn Room) -> Workspace<'walk> {
    Workspace { budget, room }
  }

  /// The budget, for what the conversion charges to the retained data, which nothing optional holds.
  pub(crate) fn budget(&mut self) -> &mut Budget {
    self.budget
  }

  /// Runs `charge` for a buffer that the conversion requires, with the room's optional memory given back first
  /// where the working memory refuses it, as `Budget::require` does.
  pub(crate) fn require<Value>(
    &mut self,
    charge: impl FnMut(&mut Budget) -> Result<Value, Limit>,
  ) -> Result<Value, Limit> {
    self.budget.require(Some(&mut *self.room), charge)
  }
}

impl LimbSource for Workspace<'_> {
  type Refusal = Limit;

  fn take(&mut self, capacity: usize) -> Result<Vec<u64>, Limit> {
    self.require(|budget| budget.try_allocate(capacity))
  }

  fn give_back(&mut self, limbs: Vec<u64>) {
    self.budget.free(limbs);
  }
}
