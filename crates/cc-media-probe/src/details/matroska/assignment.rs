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

//! One assignment of warnings to the elements of a report (JSON guide section 8).
//! Compute the entry sizes first, including each chosen explanation of missing fields.
//! A warning can then serve only one element, between the entries on either side of it.

use std::collections::BTreeMap;

use super::constants::{
  BEYOND_A_NUMBER, ENTRY_ALTERNATIVES, FOUR_OCTETS, LEAST_ELEMENT, LEAST_MASTER, LEAST_UNDECODED_TEXT, LONGEST_SIZE,
  MOST_ENTRIES, MOST_WORK, ONE_OCTET, TWO_OCTETS,
};
use super::content::{element, largest_size, size_octets};
use super::entries::{EntryChoice, Required};
use super::matching::{Code, Demand, Matching, Place};
use super::needs::{Growth, Held, Needs};
use super::order::{Order, search};
use super::placement::Placement;
use super::rooms::{Room, Rooms};
use crate::utilities::widen;

/// Space around an entry, measured from the first possible child with minimum headers.
#[derive(Clone, Copy, Debug, Default)]
struct Position {
  entry: Option<u64>,
  after: u64,
  following_read: u64,
  header: u64,
}

impl Position {
  fn demand(self, code: Code, bytes: u64, read: u64) -> Demand {
    let extra = match code {
      Code::Master => 0,
      Code::Text if self.entry.is_some() => self.header.saturating_add(LEAST_ELEMENT),
      _ => self.header,
    };
    Demand {
      entry: self.entry,
      retained: false,
      code,
      bytes,
      read,
      before: self.entry.unwrap_or_default().saturating_add(extra),
      after: self.after,
      following_read: self.following_read,
    }
  }
}

#[derive(Clone, Copy, Debug)]
struct Selected {
  entry: EntryChoice,
  lengths: bool,
}

impl Selected {
  fn sizes(self) -> impl Iterator<Item = u64> {
    (0..self.entry.numbers).map(move |index| {
      let octets = if index < self.entry.wide { TWO_OCTETS } else { ONE_OCTET };
      element(octets, BEYOND_A_NUMBER)
    })
  }

  /// The minimum already includes the cheaper of the cut and whole payloads.
  fn extra(self) -> u64 {
    let long = self.sizes().fold(0_u64, u64::saturating_add);
    let empty = self.entry.cut.map_or(0, |cut| cut.empty);
    if self.lengths {
      long.saturating_sub(empty)
    } else {
      empty.saturating_sub(long)
    }
  }

  fn require(self, position: Position, demands: &mut Vec<Demand>) {
    if self.entry.cut.is_some_and(|cut| cut.newer) && !self.lengths {
      demands.push(position.demand(Code::Version, LEAST_ELEMENT, LEAST_ELEMENT));
    }
    if self.entry.bytes > 0 && (self.entry.cut.is_some() == self.lengths) {
      demands.push(position.demand(Code::Master, self.entry.bytes, self.entry.bytes));
    }
    if self.lengths {
      for bytes in self.sizes() {
        // The header can establish an impossible identity length before a failure.
        // A flag inferred from the end of the entry needs the entire element.
        let read = if self.entry.cut.is_some() {
          bytes
        } else {
          bytes.saturating_sub(BEYOND_A_NUMBER)
        };
        demands.push(position.demand(Code::Value, bytes, read));
      }
    }
  }
}

/// Extra version warnings cost at least an empty element apiece. Count how many fit
/// without widening any entry's size field (RFC 8794 section 6.3). If none of the
/// distributions fit, at least one entry grows. A separate copy or another top-level
/// master would itself cost more than the extra header octets.
#[derive(Debug, Default)]
struct Inventory {
  positions: BTreeMap<u64, Position>,
  placement: Placement,
  demands: Vec<Demand>,
  available: u64,
  /// Minimum end of Tracks relative to the first possible entry.
  end: u64,
  /// Only the final numeric element can extend past a forward failure.
  unread: u64,
  /// Width beyond a two-byte `TrackEntry` header if its first child is an extra empty element.
  first_header: u64,
}

impl Inventory {
  fn of(needs: &Needs, growth: Growth) -> Self {
    let mut selected = BTreeMap::new();
    let mut bits = growth.selected;
    for &entry in needs.entries.iter().rev() {
      let lengths = !bits.is_multiple_of(ENTRY_ALTERNATIVES);
      bits /= ENTRY_ALTERNATIVES;
      selected.insert(entry.before, Selected { entry, lengths });
    }
    let mut own = Self::default();
    let total = needs.tracks.unwrap_or_default().saturating_add(growth.whole);
    let header = element(FOUR_OCTETS, total)
      .saturating_sub(total)
      .saturating_sub(LEAST_MASTER);
    own.end = total.saturating_add(header);
    if let Some(&payload) = needs.payloads.last() {
      let last = needs
        .tracks
        .unwrap_or_default()
        .saturating_sub(element(ONE_OCTET, payload));
      if selected
        .get(&last)
        .is_some_and(|choice| choice.lengths && choice.entry.cut.is_none())
      {
        own.unread = BEYOND_A_NUMBER;
      }
    }
    let (mut original, mut before) = (0_u64, 0_u64);
    for (&minimum, footprint) in needs.payloads.iter().zip(&needs.warnings.footprints) {
      let span = footprint.span;
      let choice = selected.get(&original).copied();
      let payload = minimum.saturating_add(choice.map_or(0, Selected::extra));
      let bytes = element(ONE_OCTET, payload);
      if original == 0 {
        let more = payload.saturating_add(LEAST_ELEMENT);
        own.first_header = element(ONE_OCTET, more)
          .saturating_sub(more)
          .saturating_sub(LEAST_ELEMENT);
      }
      let maximum = largest_size(size_octets(payload).unwrap_or(LONGEST_SIZE));
      own.available = own
        .available
        .saturating_add(maximum.saturating_sub(payload) / LEAST_ELEMENT);
      let after = total.saturating_sub(before.saturating_add(bytes));
      let position = Position {
        entry: Some(header.saturating_add(before)),
        after,
        following_read: after.saturating_sub(own.unread),
        header: u64::from(size_octets(payload.max(span)).unwrap_or(LONGEST_SIZE)).saturating_sub(1),
      };
      if let Some(choice) = choice {
        choice.require(position, &mut own.demands);
      }
      let paid = choice.is_some_and(|own| !own.lengths && own.entry.cut.is_some_and(|cut| cut.missing_note));
      own.placement.add(
        header.saturating_add(before),
        payload,
        footprint,
        paid,
        choice.is_some_and(|own| !own.lengths && own.entry.cut.is_some()),
      );
      own.positions.insert(original, position);
      original = original.saturating_add(element(ONE_OCTET, minimum));
      before = before.saturating_add(bytes);
    }
    let warnings = &needs.warnings;
    for (index, note) in warnings.noted.iter().enumerate() {
      let need = note.required;
      if let Some(position) = own.positions.get(&need.before) {
        let mut demand = position.demand(Code::Noted(index), need.bytes, need.bytes);
        demand.before = demand.before.saturating_add(note.parents);
        demand.retained = need.retained;
        own.demands.push(demand);
      }
    }
    let mut add = |code: Code, list: &[Required]| {
      for need in list {
        if let Some(position) = own.positions.get(&need.before) {
          let mut demand = position.demand(code, need.bytes, need.bytes);
          demand.retained = need.retained;
          own.demands.push(demand);
        }
      }
    };
    add(Code::Text, &warnings.texts);
    add(Code::Both, &warnings.paired);
    add(Code::Version, &warnings.versions);
    add(Code::Value, &warnings.values);
    own.demands.sort_by_key(|need| (need.entry, need.code != Code::Master));
    for &bytes in &needs.texts {
      own.demands.push(Position::default().demand(Code::Text, bytes, bytes));
    }
    own
  }
}

/// Unassigned places still identify elements in the segment. An unused master
/// can be one of the masters already represented in the details.
#[derive(Clone, Copy, Default)]
struct Surplus {
  versions: u64,
  before_entries: bool,
  first_version: Option<u64>,
  other: u64,
}

impl Surplus {
  fn add(&mut self, place: Place) {
    match place.code {
      Code::Both | Code::Version => {
        self.versions = self.versions.saturating_add(1);
        let before = place.room.before;
        self.first_version = Some(self.first_version.map_or(before, |first| first.min(before)));
      }
      Code::Value | Code::Early => self.other = self.other.saturating_add(LEAST_ELEMENT),
      Code::Text => self.other = self.other.saturating_add(LEAST_UNDECODED_TEXT),
      Code::Master | Code::Noted(_) => {}
    }
  }

  /// A maximum matching without relative order gives a lower bound. Stop
  /// searching as soon as an ordered assignment reaches that bound.
  fn minimum(
    mut self,
    demands: &[Demand],
    places: &[Place],
    omitted: u64,
    work: &mut usize,
  ) -> Result<Option<Self>, ()> {
    let mut matching = Matching::new(demands);
    let mut missing = demands
      .iter()
      .map(|need| need.code.count())
      .fold(0_u64, u64::saturating_add);
    for &place in places {
      if matching.insert(place, work)? {
        missing = missing.saturating_sub(place.code.count());
      } else {
        self.add(place);
      }
    }
    // Another assignment may give a required flag the earliest version.
    self.first_version = None;
    Ok((missing <= omitted).then_some(self))
  }

  fn held(&self, needs: &Needs, growth: Growth, inventory: &Inventory, order: Order) -> Held {
    let versions = self.versions.saturating_mul(LEAST_ELEMENT);
    let elements = self.other.saturating_add(needs.information);
    let Some(base) = needs.tracks else {
      let whole = elements.saturating_add(versions);
      return Held { whole, read: whole };
    };
    let wider = u64::from(self.versions > inventory.available && !needs.payloads.is_empty());
    let base = base.saturating_add(growth.whole);
    let entries = base.saturating_add(versions).saturating_add(wider);
    let tracks = element(FOUR_OCTETS, entries);
    let header = tracks.saturating_sub(entries).saturating_sub(LEAST_MASTER);
    let first = header.saturating_add(inventory.first_header);
    let increase = header.saturating_sub(inventory.end.saturating_sub(base));
    // With just one entry every extra element inside this Tracks must
    // widen that entry if it exceeds the remaining capacity.
    let entry = if needs.payloads.len() == 1 { wider } else { 0 };
    let outside =
      self.before_entries || self.first_version.is_some_and(|place| place < first) || !order.permits(increase, entry);
    // A different master can keep the earlier widths, at the cost of at
    // least its own ID and size in addition to the extra elements.
    let bytes = if outside {
      element(FOUR_OCTETS, base)
        .saturating_add(versions)
        .saturating_add(LEAST_ELEMENT)
    } else {
      tracks
    };
    let whole = elements.saturating_add(bytes);
    let read = whole.saturating_sub(inventory.unread);
    Held { whole, read }
  }
}

impl Rooms {
  /// In decreasing order of credit, preferring version warnings among
  /// single warnings because their elements can widen both parents.
  fn places(&self) -> Vec<Place> {
    let mut places = Vec::new();
    let mut add = |code: Code, rooms: &[Room]| {
      let earlier = if matches!(code, Code::Master | Code::Text | Code::Early) {
        LEAST_ELEMENT
      } else {
        0
      };
      let first = places.len();
      for &room in rooms {
        places.push(Place {
          code,
          room,
          left: self.extent.saturating_add(earlier).saturating_sub(room.before),
          reached: self.reached.saturating_add(earlier).saturating_sub(room.before),
        });
      }
      // Try the earliest compatible place first for each code.
      if let Some(added) = places.get_mut(first..) {
        added.sort_unstable_by_key(|place| place.room.before);
      }
    };
    for (index, room) in self.noted.iter().enumerate() {
      add(Code::Noted(index), std::slice::from_ref(room));
    }
    add(Code::Both, &self.paired);
    add(Code::Version, &self.versions);
    add(Code::Early, self.early.as_slice());
    add(Code::Value, &self.values);
    add(Code::Text, &self.texts);
    add(Code::Master, &self.entries);
    places
  }
}

impl Needs {
  /// Bytes from each required warning through the last entry. For a known segment
  /// size, moving the start of the segment can first make room for a later entry
  /// at any of these distances. Keep each distinct suffix growth only once.
  pub(super) fn tails(&self) -> Option<Vec<u64>> {
    let mut before = self.tracks?;
    if self.entries.len() > MOST_ENTRIES || self.payloads.len() <= 1 {
      return None;
    }
    let mut sizes = BTreeMap::<u64, Vec<u64>>::new();
    for need in self.warnings.all() {
      sizes.entry(need.before).or_default().push(need.bytes);
    }
    let mut growths = BTreeMap::new();
    for &entry in &self.entries {
      let own = sizes.entry(entry.before).or_default();
      own.extend((entry.bytes > 0).then_some(entry.bytes));
      own.extend(entry.cut.filter(|cut| cut.newer).map(|_| LEAST_ELEMENT));
      own.extend(Selected { entry, lengths: true }.sizes());
      let extra = entry.cut.map_or(entry.growth, |cut| cut.growth.max(entry.growth));
      growths.insert(entry.before, extra);
    }
    let mut tails = Vec::new();
    let mut work = MOST_WORK;
    let mut following = vec![0_u64];
    for &payload in self.payloads.iter().rev() {
      work = work.checked_sub(following.len())?;
      let bytes = element(ONE_OCTET, payload);
      before = before.saturating_sub(bytes);
      for &size in sizes.get(&before).into_iter().flatten() {
        if tails.len().saturating_add(following.len()) > MOST_WORK {
          return None;
        }
        tails.extend(
          following
            .iter()
            .filter(|after| **after > 0)
            .map(|after| size.saturating_add(*after)),
        );
      }
      for after in &mut following {
        *after = after.saturating_add(bytes);
      }
      if let Some(extra) = growths.get(&before).filter(|extra| **extra > 0) {
        let more = following
          .iter()
          .map(|value| value.saturating_add(*extra))
          .collect::<Vec<_>>();
        following.extend(more);
        following.sort_unstable();
        following.dedup();
      }
    }
    tails.sort_unstable();
    tails.dedup();
    Some(tails)
  }

  /// Charge the common work bound for matching each viable interpretation. On exhaustion
  /// use the independent bounds, never a failure based on an incomplete search.
  pub(super) fn assigned(&self, rooms: &Rooms, omitted: u64, work: &mut usize) -> Result<Option<Held>, ()> {
    let other = widen(rooms.entries.len())
      .saturating_sub(self.masters)
      .saturating_mul(LEAST_ELEMENT);
    let places = rooms.places();
    let initial = Surplus {
      versions: widen(rooms.earlier),
      before_entries: rooms.earlier != 0,
      first_version: None,
      other,
    };
    let mut best: Option<Held> = None;
    for growth in self.growths(&rooms.entries, omitted, &rooms.values, widen(rooms.versions.len())) {
      *work = work.checked_sub(self.payloads.len()).ok_or(())?;
      let mut inventory = Inventory::of(self, growth);
      inventory.placement.select(growth);
      for &bytes in &self.values {
        inventory
          .demands
          .push(Position::default().demand(Code::Value, bytes, bytes));
      }
      let demands = &inventory.demands;
      let Some(minimum) = initial.minimum(demands, &places, omitted, work)? else {
        continue;
      };
      let lower = minimum.held(self, growth, &inventory, Order::default());
      if lower.read > rooms.read || best.is_some_and(|own| own.whole <= lower.whole) {
        continue;
      }
      search(
        demands,
        &places,
        inventory.end,
        self.payloads.len().saturating_add(self.information_fields.len()),
        omitted,
        work,
        |order, used, chosen, work| {
          let Some(minimum) = inventory
            .placement
            .assigned(self, rooms, demands, &places, (chosen, used), work)
          else {
            return false;
          };
          let mut extra = initial;
          for (&place, &taken) in places.iter().zip(used) {
            if !taken {
              extra.add(place);
            }
          }
          let mut held = extra.held(self, growth, &inventory, order);
          held.whole = held.whole.max(minimum);
          held.read = held.read.max(minimum.saturating_sub(inventory.unread));
          if held.read <= rooms.read && best.is_none_or(|own| held.whole < own.whole) {
            best = Some(held);
          }
          held.whole == lower.whole
        },
      )?;
    }
    Ok(best)
  }
}
