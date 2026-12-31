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

//! Version warnings and the selected track's record of them (RFC 9559 sections 7
//! and 18.10, RFC 8794 sections 11.1.17 and 15.2).

use super::Walk;
use super::notices::Notice;
use super::schema::{Standing, find};
use super::staging::Group;
use crate::Limit;
use crate::details::ElementVersionNote;
use crate::input::{Budget, Room, Rooms, VERSION_NOTE_CHARGE, bytes_of};
use crate::utilities::narrow;

impl Walk {
  /// A warning belongs to the physical occurrence even if a different copy
  /// of Tracks eventually wins. Only that copy contributes notes.
  pub(super) fn version_warning(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    identifier: u32,
    position: u64,
    standing: Standing,
  ) -> Result<(), Limit> {
    // The failed diagnostic has already released its reservation. The note
    // can still fit even when allocating the diagnostic would end the walk.
    let warning = self.warn(budget, room, position, Notice::Version);
    if self.current.entries.last().is_some_and(|track| !track.closed)
      && let Some(entry) = find(identifier)
      && let Some(note) = ElementVersionNote::at(entry.definition, position, standing)
    {
      self
        .current
        .note(budget, &mut Rooms::new(room, &mut self.shortfalls), note);
    }
    warning
  }
}

impl Group {
  /// Grow in working memory, within the space reserved for the report. A
  /// failed growth returns only what this copy added to the shared charge.
  fn note(&mut self, budget: &mut Budget, room: &mut dyn Room, note: ElementVersionNote) {
    let previous = self.charged;
    let charge = self.charge(budget, VERSION_NOTE_CHARGE);
    let Some(track) = self.entries.last_mut() else {
      return;
    };
    if let Err(limit) = charge {
      track.refused.add(limit);
      return;
    }
    let notes = &mut track.details.version_notes;
    let previous_capacity = notes.capacity();
    let count = notes.len().saturating_add(1);
    let most = narrow(VERSION_NOTE_CHARGE)
      .saturating_mul(count)
      .checked_div(size_of::<ElementVersionNote>())
      .unwrap_or(count);
    if let Err(limit) = budget.giving_way(Some(room), |budget| budget.try_grow(notes, count, most)) {
      budget.release_retained(self.charged.saturating_sub(previous.max(self.shared)));
      self.charged = previous;
      track.refused.add(limit);
      return;
    }
    let growth = notes.capacity().saturating_sub(previous_capacity);
    self.held = self.held.saturating_add(bytes_of::<ElementVersionNote>(growth));
    notes.push(note);
  }
}
