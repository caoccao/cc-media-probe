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

//! Order of warning locations in a single Tracks inventory (RFC 9559 section 5.1.4.1,
//! JSON guide section 8). `TrackEntry` elements are disjoint. Within an entry, the
//! master comes first but the order of its fields is free.

use super::constants::LEAST_ELEMENT;
use super::matching::{Code, Demand, Place};

/// A late warning can move subsequent entries past their minimum starts. Keep
/// the current entry's displacement separate until all its fields have a place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Order {
  entry: Option<u64>,
  displacement: u64,
  following: u64,
  /// Room before the earliest assigned entry and child for size-field growth.
  margin: u64,
  child: u64,
  absolute_child: u64,
}

impl Default for Order {
  fn default() -> Self {
    Self {
      entry: None,
      displacement: 0,
      following: 0,
      margin: u64::MAX,
      child: u64::MAX,
      absolute_child: u64::MAX,
    }
  }
}

impl Order {
  fn including(mut self, need: Demand, place: Place, end: u64) -> Option<Self> {
    let Some(entry) = need.entry else {
      return Some(self);
    };
    if self.entry != Some(entry) {
      self.displacement = self.following;
      self.entry = Some(entry);
    }
    let spare = place.room.before.checked_sub(need.before)?;
    let free = spare.checked_sub(self.displacement)?;
    self.margin = self.margin.min(spare);
    if need.code == Code::Master {
      // A retained master pins the entry start, including for its own children.
      self.displacement = spare;
    } else {
      self.child = self.child.min(free);
      self.absolute_child = self.absolute_child.min(spare);
    }
    // Both endpoints are measured from the first possible TrackEntry.
    let minimum_end = end.saturating_sub(need.after);
    let actual_end = place.position().checked_add(need.bytes)?;
    self.following = self.following.max(actual_end.saturating_sub(minimum_end));
    Some(self)
  }

  /// A wider Tracks header shifts every minimum. A wider entry header
  /// shifts children even when the entry itself has a known offset.
  pub(super) fn permits(self, tracks: u64, entry: u64) -> bool {
    self.margin >= tracks && self.child >= entry && self.absolute_child >= tracks.saturating_add(entry)
  }
}

impl Place {
  /// Masters and texts can start immediately after a top-level header. For
  /// all other rooms the two bytes of a minimum entry header are implicit.
  pub(super) fn position(self) -> u64 {
    match self.code {
      Code::Master | Code::Text | Code::Early => self.room.before,
      _ => self.room.before.saturating_add(LEAST_ELEMENT),
    }
  }
}

/// One level of the iterative search. The final candidate omits the warning.
#[derive(Clone, Copy)]
struct Step {
  order: Order,
  spare: u64,
  next: usize,
  taken: Option<usize>,
}

/// Visit feasible assignments until one reaches the independent minimum.
/// Choosing by entry keeps even a surviving half of a pair in track order.
/// A warning displaced by an earlier choice remains available on backtracking.
pub(super) fn search(
  demands: &[Demand],
  places: &[Place],
  end: u64,
  fields_and_entries: usize,
  omitted: u64,
  work: &mut usize,
  mut accept: impl FnMut(Order, &[bool], &[Option<usize>], &mut usize) -> bool,
) -> Result<(), ()> {
  let mut used = vec![false; places.len()];
  let mut chosen = vec![None; demands.len()];
  let mut stack = vec![Step {
    order: Order::default(),
    spare: omitted,
    next: 0,
    taken: None,
  }];
  'steps: while let Some(step) = stack.pop() {
    *work = work.checked_sub(1).ok_or(())?;
    if let Some(need) = demands.get(stack.len()).copied() {
      let mut next = step;
      while next.next <= places.len() {
        *work = work.checked_sub(1).ok_or(())?;
        let index = next.next;
        next.next = index.saturating_add(1);
        let mut order = step.order;
        let mut missing = need.code.count();
        let mut taken = None;
        if let Some(&place) = places.get(index) {
          let occupied = used.get_mut(index).ok_or(())?;
          if *occupied || !place.fits(need) {
            continue;
          }
          let Some(extended) = order.including(need, place, end) else {
            continue;
          };
          order = extended;
          missing = missing.saturating_sub(place.code.count());
          taken = Some(index);
        }
        if taken.is_none() && matches!(need.code, Code::Noted(_)) {
          continue;
        }
        let Some(spare) = step.spare.checked_sub(missing) else {
          continue;
        };
        if let Some(index) = taken {
          *used.get_mut(index).ok_or(())? = true;
        }
        *chosen.get_mut(stack.len()).ok_or(())? = taken;
        stack.push(next);
        stack.push(Step {
          order,
          spare,
          next: 0,
          taken,
        });
        continue 'steps;
      }
    } else {
      let cost = places
        .len()
        .saturating_add(demands.len())
        .saturating_add(fields_and_entries);
      *work = work.checked_sub(cost).ok_or(())?;
      if accept(step.order, &used, &chosen, work) {
        return Ok(());
      }
    }
    if let Some(index) = step.taken {
      *used.get_mut(index).ok_or(())? = false;
    }
  }
  Ok(())
}
