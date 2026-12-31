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

//! Fitting EBML masters around located and unlocated children (RFC 8794
//! sections 6.3 and 7.7, RFC 9559 sections 5.1.2 and 5.1.4). Positions
//! here and in the gap search are absolute offsets in the input.

use super::constants::{FOUR_OCTETS, LEAST_ELEMENT, LEAST_MASTER, ONE_OCTET};
use super::content::{element, size_octets};
use super::entries::Noted;
use super::packing::Fields;
use super::rooms::Rooms;

/// Damage can name a master at its own ID. Unassigned scalar warnings
/// instead occupy all the bytes of their minimum extent, even the first.
#[derive(Clone, Debug, Default)]
pub(super) struct Barriers {
  occupied: Vec<u64>,
  // A missing child identifies a master, which can be a retained
  // one. Its header must still occupy at least two bytes.
  masters: Vec<u64>,
  protected: Vec<u64>,
}

impl Barriers {
  pub(super) fn new(damage: &[u64]) -> Self {
    // The cached notes can be fitted without any further reservations.
    // Count repeated diagnostics at a damaged master just once there too.
    let mut occupied = damage.to_vec();
    occupied.dedup();
    Self {
      occupied,
      ..Self::default()
    }
  }

  pub(super) fn reserve(&mut self, start: u64, bytes: u64, master: bool) -> Option<()> {
    let end = start.checked_add(bytes)?;
    self.occupied.extend(start..end);
    if master {
      self.masters.push(start);
    }
    self.protected.extend(start.checked_add(u64::from(master))?..end);
    Some(())
  }

  pub(super) fn order(&mut self) {
    self.occupied.sort_unstable();
    self.occupied.dedup();
    self.protected.sort_unstable();
    self.masters.sort_unstable();
  }

  fn obstruction(&self, start: u64, data: u64) -> Option<u64> {
    let own = self.masters.binary_search(&start).is_ok();
    let last = start.saturating_add(u64::from(own));
    let next = self.occupied.partition_point(|place| *place <= last);
    if let Some(&place) = self.occupied.get(next).filter(|place| **place < data) {
      return Some(place);
    }
    self.protected.binary_search(&start).is_ok().then_some(start)
  }

  /// Last possible intact master header before a child. A damaged
  /// byte just before the child can belong to the master's payload.
  fn before(&self, mut child: u64) -> Option<u64> {
    loop {
      let start = child.checked_sub(LEAST_MASTER)?;
      let Some(blocked) = self.obstruction(start, child) else {
        return Some(start);
      };
      // Starting on the second header byte rules out this start
      // alone. Moving back one byte can identify the master itself.
      child = if blocked == start
        && start
          .checked_sub(1)
          .is_some_and(|place| self.masters.binary_search(&place).is_ok())
      {
        child.checked_sub(1)?
      } else {
        blocked
      };
    }
  }
}

/// A flag's header can establish the declared end beyond the last byte
/// the probe needed to reach. Only the declared end permits a sibling.
#[derive(Clone, Copy, Debug)]
struct End {
  reached: u64,
  declared: u64,
}

/// The minimum payload excludes the last flag's outstanding data.
#[derive(Clone, Copy, Debug)]
struct Header {
  identifier: u64,
  minimum: u64,
  unread: u64,
  fixed: Option<u64>,
}

impl Header {
  fn bytes(self) -> Option<u64> {
    let payload = self.minimum.checked_add(self.unread)?;
    self.identifier.checked_add(u64::from(size_octets(payload)?))
  }

  /// Start with the narrowest possible header. Packing children can
  /// leave holes or force the last child farther out. Either can widen
  /// the size field, so pack again from the new payload start. Moving
  /// the master forward instead cannot make its children start earlier.
  fn fit(
    self,
    earliest: u64,
    barriers: &Barriers,
    work: &mut usize,
    mut pack: impl FnMut(u64, &mut usize) -> Option<End>,
  ) -> Option<End> {
    let mut start = self.fixed.unwrap_or(earliest);
    if start < earliest {
      return None;
    }
    let mut header = self.bytes()?;
    loop {
      let data = start.checked_add(header)?;
      // A damaged master can be identified at its own ID. No other
      // element or bad byte can occur inside the header.
      if let Some(place) = barriers.obstruction(start, data) {
        if self.fixed.is_some() {
          return None;
        }
        start = place.max(start.checked_add(1)?);
        header = self.bytes()?;
        continue;
      }
      let mut end = pack(data, work)?;
      end.reached = end.reached.max(data.checked_add(self.minimum)?);
      end.declared = end
        .declared
        .max(end.reached)
        .max(data.checked_add(self.minimum)?.checked_add(self.unread)?);
      let required = end.declared.checked_sub(data)?;
      let wider = self.identifier.checked_add(u64::from(size_octets(required)?))?;
      if wider <= header {
        return Some(end);
      }
      // A one-byte shift may bring the payload back below a size
      // threshold. Advance only to the next possible payload start.
      header = header.checked_add(1)?;
    }
  }
}

/// One `Info` or `TrackEntry`. A missing-element warning can locate the
/// entry itself in addition to the child positions held in its fields.
#[derive(Clone, Debug)]
pub(super) struct Master {
  pub(super) fields: Fields,
  pub(super) position: Option<u64>,
  minimum: u64,
  unread: u64,
  first: u64,
  end: u64,
}

impl Master {
  pub(super) fn new(minimum: u64, fields: Fields) -> Self {
    Self {
      fields,
      minimum,
      position: None,
      unread: 0,
      first: u64::MAX,
      end: 0,
    }
  }

  pub(super) fn child(&mut self, position: u64, bytes: u64, retained: bool, note: Option<&Noted>) -> Option<()> {
    let start = position.checked_sub(note.map_or(0, |own| own.parents))?;
    self.first = self.first.min(start);
    self.end = self.end.max(position.checked_add(bytes)?);
    if let Some(note) = note {
      self.unread = self.unread.max(note.unread);
    }
    self.fields.pin(position, bytes, retained, note)
  }

  /// Endpoints constrain even unassigned version warnings to the
  /// streams whose entries they could still occupy.
  pub(super) fn known(&self) -> impl Iterator<Item = u64> {
    let first = self.position.or((self.first != u64::MAX).then_some(self.first));
    first.into_iter().chain(self.end.checked_sub(1))
  }

  pub(super) fn prepare(&mut self, barriers: &Barriers, work: &mut usize) -> Option<()> {
    self.fields.prepare();
    self.minimum = self
      .minimum
      .max(self.fields.payload(self.first, self.end, &barriers.occupied, work)?);
    Some(())
  }

  fn header(&self, identifier: u64) -> Header {
    Header {
      identifier,
      minimum: self.minimum,
      unread: self.unread,
      fixed: self.position,
    }
  }

  fn fit(&self, identifier: u64, start: u64, limit: u64, barriers: &Barriers, work: &mut usize) -> Option<End> {
    self.header(identifier).fit(start, barriers, work, |data, work| {
      let reached = if self.first == u64::MAX && barriers.occupied.is_empty() {
        data.checked_add(self.minimum)?
      } else {
        self.fields.earliest(data, limit, &barriers.occupied, work)?
      };
      Some(End {
        reached,
        declared: reached.max(self.end.checked_add(self.unread)?),
      })
    })
  }
}

/// The same entries have the same header and independently required
/// extent at every segment start. Keep these bounds even when searching
/// for a joint placement exhausts the allowance.
#[derive(Clone, Copy, Debug)]
pub(super) struct TrackBounds {
  header: Header,
  latest_start: u64,
  earliest_end: u64,
}

impl TrackBounds {
  pub(super) fn of(entries: &[Master]) -> Option<Self> {
    let mut latest = u64::MAX;
    let mut earliest = 0_u64;
    let mut minimum = 0_u64;
    for entry in entries {
      let bytes = entry.header(ONE_OCTET).bytes()?;
      let total = bytes.checked_add(entry.minimum)?;
      if let Some(position) = entry.position {
        latest = latest.min(position.checked_sub(minimum)?);
      }
      minimum = minimum.checked_add(bytes)?;
      latest = latest.min(entry.first.checked_sub(minimum)?);
      minimum = minimum.checked_add(entry.minimum)?;
      earliest = earliest
        .max(entry.position.unwrap_or_default())
        .checked_add(total)?
        .max(entry.end);
    }
    let header = Header {
      identifier: FOUR_OCTETS,
      minimum,
      unread: entries.last().map_or(0, |entry| entry.unread),
      fixed: None,
    };
    Some(Self {
      header,
      latest_start: latest.checked_sub(header.bytes()?)?,
      earliest_end: earliest,
    })
  }
}

/// All children of Tracks are ordered. For each of the two sibling
/// orders, take the earliest possible end of each master. A later end
/// cannot give a following master any more room.
pub(super) struct Siblings<'layout> {
  pub(super) information: Option<&'layout Master>,
  pub(super) entries: &'layout [Master],
  pub(super) bounds: TrackBounds,
  pub(super) outside: &'layout [u64],
  pub(super) rooms: &'layout Rooms,
  pub(super) barriers: &'layout Barriers,
  pub(super) interrupted: bool,
}

impl Siblings<'_> {
  /// Room for Info on at least one side of the known track children,
  /// without trying to pack any of the unlocated fields into gaps.
  fn independent(&self) -> Option<u64> {
    let minimum = self.compact()?;
    let start = self.rooms.start;
    let limit = self.rooms.limit;
    let information = self.information.map_or(0, |own| element(FOUR_OCTETS, own.minimum));
    let before = start.checked_add(information)? <= self.bounds.latest_start;
    let after = !self.interrupted
      && self
        .bounds
        .earliest_end
        .checked_add(self.bounds.header.unread)?
        .checked_add(information)?
        <= limit;
    (start <= self.bounds.latest_start && self.bounds.earliest_end <= limit && (before || after)).then_some(minimum)
  }

  /// With a sparse set of segment starts, the fields can extend
  /// beyond the declared end for this start but must still fit in
  /// the declared byte count at some start. Count the fields and
  /// any gaps forced by the relative positions of their siblings.
  fn compact(&self) -> Option<u64> {
    let tracks = self.bounds.header;
    let information = self.information.map_or(0, |own| element(FOUR_OCTETS, own.minimum));
    let separate = if self.outside.is_empty() {
      0
    } else {
      LEAST_MASTER.checked_add(crate::utilities::widen(self.outside.len()).checked_mul(LEAST_ELEMENT)?)?
    };
    let minimum = tracks
      .bytes()?
      .checked_add(tracks.minimum)?
      .checked_add(information)?
      .checked_add(separate)?;
    (minimum.checked_add(tracks.unread)? <= self.rooms.declared).then_some(minimum)
  }

  fn tracks(&self, start: u64, limit: u64, work: &mut usize) -> Option<End> {
    self.bounds.header.fit(start, self.barriers, work, |data, work| {
      // A wider size field can cause another pass over every entry.
      *work = work.saturating_sub(self.entries.len());
      if *work == 0 {
        return None;
      }
      let mut end = End {
        reached: data,
        declared: data,
      };
      for entry in self.entries {
        end = entry.fit(ONE_OCTET, end.declared, limit, self.barriers, work)?;
        if end.reached > limit {
          return None;
        }
      }
      Some(end)
    })
  }

  /// Split the segment at external children and recovered top-level
  /// IDs. A selected sibling can itself begin at a recovery, but cannot
  /// span it. Several external children can share one enclosing master.
  fn next(&self, information: bool, earliest: u64, work: &mut usize) -> Option<End> {
    let mut lower = self.rooms.start;
    let mut children = self.outside.iter().copied().peekable();
    let mut recoveries = self.rooms.recovered.iter().copied().peekable();
    loop {
      let (limit, following) = match (children.peek(), recoveries.peek()) {
        (None, None) => (self.rooms.limit, None),
        (Some(child), recovery) if recovery.is_none_or(|place| child < place) => {
          let place = children.next()?;
          (self.barriers.before(place)?, Some(place.checked_add(LEAST_ELEMENT)?))
        }
        _ => {
          let position = recoveries.next()?;
          (position, Some(position))
        }
      };
      let start = earliest.max(lower);
      if start < limit && (!self.interrupted || information || following.is_none()) {
        *work = work.saturating_sub(1);
        if *work == 0 {
          return None;
        }
        let candidate = if information {
          self.information?.fit(FOUR_OCTETS, start, limit, self.barriers, work)
        } else {
          self.tracks(start, limit, work)
        };
        if let Some(end) = candidate
          && end.reached <= limit
          && (following.is_none() || end.declared <= limit)
          && (self.rooms.sparse || end.declared.saturating_sub(self.rooms.start) <= self.rooms.declared)
        {
          return Some(end);
        }
      }
      lower = following?;
    }
  }

  pub(super) fn minimum(&self, work: &mut usize) -> Option<u64> {
    let outside = self
      .outside
      .last()
      .map_or(0, |place| place.saturating_add(LEAST_ELEMENT));
    if outside > self.rooms.limit
      || self.outside.first().is_some_and(|place| {
        self
          .barriers
          .before(*place)
          .is_none_or(|start| start < self.rooms.start)
      })
      || self
        .rooms
        .recovered
        .last()
        .is_some_and(|place| place.saturating_add(LEAST_MASTER) > self.rooms.limit)
    {
      return None;
    }
    let information_first = self.information.is_some();
    let first = |work: &mut usize| {
      let start = if information_first {
        self.next(true, 0, work)?.declared
      } else {
        0
      };
      self.next(false, start, work)
    };
    let last = |work: &mut usize| {
      let start = self.next(false, 0, work)?.declared;
      self.next(true, start, work)
    };
    let result = first(work).or_else(|| {
      if self.interrupted || !information_first {
        None
      } else {
        last(work)
      }
    });
    // Work exhaustion leaves the independent lower bounds in force.
    if *work == 0 {
      return self.independent();
    }
    let reached = result?.reached;
    if self.rooms.sparse {
      self.compact()
    } else {
      outside.max(reached).checked_sub(self.rooms.start)
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{Barriers, Fields, Master, Rooms, Siblings, TrackBounds};

  #[test]
  fn an_exhausted_search_still_leaves_space_for_information() {
    let rooms = Rooms {
      start: 25,
      limit: 83,
      declared: 58,
      ..Rooms::default()
    };
    let barriers = Barriers::default();
    let mut information = Master::new(0, Fields::new(&[25]));
    information.prepare(&barriers, &mut 100).unwrap();
    for position in [50, 56, 62] {
      let mut entry = Master::new(21, Fields::new(&[8, 4, 3, 3]));
      entry.child(position, 3, false, None).unwrap();
      entry.prepare(&barriers, &mut 100).unwrap();
      let entries = [entry];
      let siblings = Siblings {
        information: Some(&information),
        entries: &entries,
        bounds: TrackBounds::of(&entries).unwrap(),
        outside: &[],
        rooms: &rooms,
        barriers: &barriers,
        interrupted: false,
      };
      for mut work in [0, 1, 1000] {
        assert_eq!(siblings.minimum(&mut work).is_some(), position != 56, "{position}");
      }
    }
  }

  #[test]
  fn a_missing_child_can_identify_a_master_but_a_scalar_cannot() {
    let mut barriers = Barriers::new(&[12]);
    barriers.reserve(20, 2, true).unwrap();
    barriers.reserve(30, 4, false).unwrap();
    barriers.order();
    assert_eq!(barriers.before(18), Some(13));
    assert_eq!(barriers.before(16), Some(7));
    assert_eq!(barriers.before(25), Some(20));
    assert_eq!(barriers.before(26), Some(20));
    assert_eq!(barriers.before(37), Some(25));
  }
}
