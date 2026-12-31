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

//! Positions in the selected Tracks (RFC 9559 sections 5.1.2 and 5.1.4,
//! RFC 8794 section 6.3, JSON guide section 8). Translate warning rooms
//! to input offsets once, before placing related elements together.

use std::collections::BTreeSet;

use super::constants::{LEAST_ELEMENT, LEAST_MASTER, LEAST_UNDECODED_TEXT, ONE_OCTET};
use super::content::element;
use super::entries::Footprint;
use super::masters::{Barriers, Master, Siblings, TrackBounds};
use super::matching::{Code, Demand, Place};
use super::needs::{Growth, Needs};
use super::packing::Fields;
use super::rooms::Rooms;

#[derive(Clone, Debug, Default)]
pub(super) struct Placement {
  entries: Vec<Master>,
  /// Minimum preceding bytes identify a stream throughout assignment.
  keys: Vec<u64>,
  refused: Vec<bool>,
  information: Option<Master>,
  growth: Growth,
  barriers: Barriers,
  bounds: Option<TrackBounds>,
}

fn information(needs: &Needs) -> Option<Master> {
  (needs.information > 0).then(|| Master::new(0, Fields::new(&needs.information_fields)))
}

impl Placement {
  pub(super) fn select(&mut self, growth: Growth) {
    self.growth = growth;
  }

  pub(super) fn add(&mut self, key: u64, payload: u64, footprint: &Footprint, paid: bool, cut: bool) {
    let mut fields = Fields::new(&footprint.fields);
    if cut {
      for &bytes in &footprint.on_cut {
        fields.unlocated(bytes);
      }
    }
    self.entries.push(Master::new(payload, fields));
    self.keys.push(key);
    self.refused.push(paid || footprint.refused);
  }

  /// Unassigned warnings still take space. Omitted diagnostics leave
  /// every retained note pinned. A version already assigned to a flag
  /// uses the stream refusal charged for that flag's missing note.
  pub(super) fn assigned(
    &self,
    needs: &Needs,
    rooms: &Rooms,
    demands: &[Demand],
    places: &[Place],
    (chosen, taken): (&[Option<usize>], &[bool]),
    work: &mut usize,
  ) -> Option<u64> {
    if needs.tracks.is_none() {
      // An observation can precede the inventory entirely.
      return Some(needs.information);
    }
    let base = rooms.start.checked_add(LEAST_MASTER)?;
    let mut own = self.clone();
    own.barriers = Barriers::new(&rooms.damage);
    for (place, used) in places.iter().zip(taken) {
      if !used {
        let bytes = match place.code {
          Code::Early | Code::Value | Code::Master => LEAST_ELEMENT,
          Code::Text => LEAST_UNDECODED_TEXT,
          _ => continue,
        };
        own
          .barriers
          .reserve(base.checked_add(place.position())?, bytes, place.code == Code::Master)?;
      }
    }
    own.barriers.order();
    own.information = information(needs);
    let mut used = BTreeSet::new();
    for (demand, selected) in demands.iter().zip(chosen) {
      let Some(key) = demand.entry else {
        if let Some(index) = selected {
          let position = places.get(*index)?.position().checked_add(base)?;
          own.information.as_mut()?.child(position, demand.bytes, true, None)?;
        }
        continue;
      };
      let index = own.keys.binary_search(&key).ok()?;
      let entry = own.entries.get_mut(index)?;
      let Some(selected) = selected else {
        if !demand.retained && demand.code != Code::Master {
          entry.fields.unlocated(demand.read);
        }
        continue;
      };
      let place = places.get(*selected)?;
      let position = place.position().checked_add(base)?;
      if matches!(place.code, Code::Both | Code::Version) {
        used.insert(position);
      }
      if demand.code == Code::Master {
        entry.position = Some(position);
      } else {
        let note = match demand.code {
          Code::Noted(index) => Some(needs.warnings.noted.get(index)?),
          _ => None,
        };
        entry.child(position, demand.bytes, demand.retained, note)?;
      }
    }
    let remaining: Vec<_> = rooms
      .version_offsets
      .iter()
      .copied()
      .filter(|place| !used.contains(place))
      .collect();
    own.versions(needs, rooms, &remaining, work)
  }

  /// A lost note belongs to one particular entry. Try locating surplus
  /// versions there, or under separate top-level masters. The stream
  /// must pay for its own refusal, at most once for all of its losses.
  fn versions(&mut self, needs: &Needs, rooms: &Rooms, versions: &[u64], work: &mut usize) -> Option<u64> {
    let can_pay = needs.affords(self.growth, 1);
    if versions.is_empty() || (!can_pay && !self.refused.contains(&true)) {
      self.prepare(work)?;
      return self.minimum(rooms, needs, versions, work);
    }
    let mut selection = Owners::new(self, versions, can_pay)?;
    let cost = versions
      .len()
      .saturating_add(self.entries.len())
      .saturating_add(rooms.noted.len())
      .saturating_add(needs.information_fields.len());
    loop {
      if *work < cost {
        *work = 0;
        return Some(0);
      }
      *work = work.checked_sub(cost)?;
      let mut candidate = self.clone();
      let mut outside = Vec::new();
      let mut missing = 0_usize;
      for (&place, owner) in versions.iter().zip(selection.current()) {
        if let Some(index) = owner {
          let paid = candidate.refused.get_mut(index)?;
          missing = missing.saturating_add(usize::from(!*paid));
          *paid = true;
          candidate
            .entries
            .get_mut(index)?
            .child(place, LEAST_ELEMENT, false, None)?;
        } else {
          outside.push(place);
        }
      }
      if needs.affords(self.growth, missing)
        && candidate.prepare(work).is_some()
        && let Some(bytes) = candidate.minimum(rooms, needs, &outside, work)
      {
        return Some(bytes);
      }
      selection.advance()?;
    }
  }

  fn prepare(&mut self, work: &mut usize) -> Option<()> {
    for master in self.entries.iter_mut().chain(&mut self.information) {
      master.prepare(&self.barriers, work)?;
    }
    self.bounds = Some(TrackBounds::of(&self.entries)?);
    Some(())
  }

  fn minimum(&self, rooms: &Rooms, needs: &Needs, outside: &[u64], work: &mut usize) -> Option<u64> {
    let siblings = Siblings {
      bounds: self.bounds?,
      barriers: &self.barriers,
      entries: &self.entries,
      information: self.information.as_ref(),
      outside,
      rooms,
      interrupted: needs.warnings.noted.last().is_some_and(|note| note.invalid.is_none()),
    };
    siblings.minimum(work)
  }
}

impl Needs {
  /// Absolute note positions, the unlocated fields and the minimum
  /// payloads are invariant across candidate starts. Prepare them once.
  fn note_placement(&self, rooms: &Rooms, work: &mut usize) -> Option<Placement> {
    let mut notes = self.warnings.noted.iter().peekable();
    let mut placement = Placement {
      information: information(self),
      barriers: Barriers::new(&rooms.damage),
      ..Placement::default()
    };
    let mut before = 0_u64;
    for (&payload, footprint) in self.payloads.iter().zip(&self.warnings.footprints) {
      placement.add(before, payload, footprint, false, false);
      let entry = placement.entries.last_mut()?;
      while let Some(note) = notes.next_if(|note| note.required.before == before) {
        entry.child(note.offset, note.required.bytes, note.required.retained, Some(note))?;
      }
      before = before.checked_add(element(ONE_OCTET, payload))?;
    }
    notes.next().is_none().then_some(())?;
    placement.prepare(work)?;
    Some(placement)
  }

  /// Notes alone establish positions even outside the assignment bounds.
  pub(super) fn note_minimum(&self, rooms: &Rooms, cached: &mut Option<Placement>, work: &mut usize) -> Option<u64> {
    let notes = &self.warnings.noted;
    if notes.is_empty() {
      return Some(0);
    }
    if notes.len() != rooms.noted.len()
      || notes
        .iter()
        .zip(&rooms.noted)
        .any(|(note, room)| room.read < note.required.bytes)
    {
      return None;
    }
    if cached.is_none() {
      *cached = Some(self.note_placement(rooms, work)?);
    }
    cached.as_ref()?.minimum(rooms, self, &[], work)
  }
}

/// In physical order, surplus warnings can come from masters before
/// Tracks, then a run for each eligible stream, then masters after
/// Tracks. Never try an interleaving or cross a known entry boundary.
struct Owners {
  streams: Vec<Option<usize>>,
  limits: Vec<std::ops::Range<usize>>,
  selected: Vec<usize>,
}

impl Owners {
  fn new(placement: &Placement, versions: &[u64], can_pay: bool) -> Option<Self> {
    let mut streams = vec![None];
    let mut bounds = Vec::new();
    for (index, entry) in placement.entries.iter().enumerate() {
      let lower = streams.len();
      if can_pay || *placement.refused.get(index)? {
        streams.push(Some(index));
      }
      // When the stream has no refusal these bounds meet, leaving
      // no possible owner between two positions in that stream.
      let upper = streams.len();
      bounds.extend(entry.known().map(|position| (position, lower, upper)));
    }
    streams.push(None);
    if !bounds.is_sorted_by_key(|bound| bound.0) {
      return None;
    }
    let mut limits = Vec::with_capacity(versions.len());
    for place in versions {
      let next = bounds.partition_point(|(position, _, _)| position < place);
      let start = next
        .checked_sub(1)
        .and_then(|index| bounds.get(index))
        .map_or(0, |bound| bound.1);
      let end = bounds.get(next).map_or(streams.len(), |bound| bound.2);
      if start >= end {
        return None;
      }
      limits.push(start..end);
    }
    let selected = limits.iter().map(|range| range.start).collect();
    Some(Self {
      streams,
      limits,
      selected,
    })
  }

  fn current(&self) -> impl Iterator<Item = Option<usize>> {
    self
      .selected
      .iter()
      .map(|index| self.streams.get(*index).copied().flatten())
  }

  /// Advance to the next nondecreasing assignment. The lower and
  /// upper bounds are themselves nondecreasing with the offsets.
  fn advance(&mut self) -> Option<()> {
    let index = self
      .selected
      .iter()
      .zip(&self.limits)
      .rposition(|(choice, range)| choice.saturating_add(1) < range.end)?;
    let next = self.selected.get(index)?.checked_add(1)?;
    for (choice, range) in self
      .selected
      .get_mut(index..)?
      .iter_mut()
      .zip(self.limits.get(index..)?)
    {
      *choice = next.max(range.start);
    }
    Some(())
  }
}
