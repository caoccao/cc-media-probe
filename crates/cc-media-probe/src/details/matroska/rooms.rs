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

//! The bytes that each warning of a report that is read, or of an error's observations, has for its element, by where
//! the data of the first segment start (JSON guide section 8). An element ends ahead of the next one that something is
//! known of, one of the EBML header ahead of the `Segment` too, and one of the segment by its end. An entry can hold
//! others, so it ends ahead of the next one that lacks something.
//!
//! **What a probe kept was read,** so its element ends by the place where the probe stopped too. One whose length says
//! that it has no value was not, since its header tells that.
//!
//! The review of plan revision 319 read a version of nine bytes whose warning stood eight bytes ahead of those data, and
//! that of plan revision 320 a version of four bytes two bytes ahead of the place where a limit had stopped the probe.
//! It also found a report of a probe that was refused, since the starts to look at were too many, so where they are what
//! is asked instead is less, never more.

use super::constants::{
  BEHIND_A_SETTING, BEYOND_A_NUMBER, FOUR_OCTETS, LEAST_ELEMENT, LEAST_MASTER, LEAST_SETTING, LEAST_UNDECODED_TEXT,
  MOST_WORK, TWO_OCTETS, VERSIONS,
};
use super::content::element;
use super::needs::settle_read;
use crate::utilities::widen;

/// Where the elements stand that warnings tell of, each list in its order, and where they can end.
#[derive(Debug, Default)]
pub(super) struct Marks {
  /// Values that the specification forbids, or of a length that no number has.
  pub(super) values: Vec<u64>,
  /// Elements that lack one.
  pub(super) masters: Vec<u64>,
  /// Texts that were not decoded.
  pub(super) texts: Vec<u64>,
  /// Elements that the index gave.
  pub(super) recovered: Vec<u64>,
  /// What stands behind the first segment.
  pub(super) behind: Vec<u64>,
  /// Where the segment ends at the most.
  pub(super) end: u64,
  /// Where the probe stopped, by which it had read what it kept.
  pub(super) stopped: u64,
  /// Whether it stopped at the start of the last element that it kept.
  pub(super) has_a_last: bool,
  /// The bytes of the segment's data, where they are known.
  pub(super) bytes: Option<u64>,
}

/// The bytes that a warning has for its element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Room {
  /// Those that were read.
  pub(super) read: u64,
  /// All of them.
  pub(super) whole: u64,
}

/// A warning's place and its room.
type Placed = (u64, Room);

/// The rooms of the warnings of one layout, the smallest first.
#[derive(Debug)]
pub(super) struct Rooms {
  /// Those of the values in the segment.
  pub(super) values: Vec<Room>,
  /// Those of the elements that lack one and can be entries, or the `Info` or the `Tracks`.
  pub(super) entries: Vec<Room>,
  pub(super) texts: Vec<Room>,
  /// Whether every start is looked at. Otherwise nothing is asked that a later one could give.
  pub(super) is_exact: bool,
}

/// The rooms wherever the segment starts.
#[derive(Debug)]
pub(super) struct Bounds {
  end: u64,
  bytes: Option<u64>,
  values: Vec<Placed>,
  masters: Vec<Placed>,
  texts: Vec<Placed>,
  /// How many of the values, from the first one on, have room for an element of the EBML header.
  settings: usize,
}

/// One start of the segment's data that suits the places of the warnings.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
  /// Where the data start.
  pub(super) start: u64,
  /// The versions of which no warning ahead of the segment can be.
  pub(super) versions: u64,
  settings: usize,
  entries: usize,
  /// Where the data end at the most.
  end: u64,
  is_exact: bool,
}

/// The start of the first segment's data where one is looked for.
#[derive(Clone, Copy, Debug)]
pub(super) struct Search<'needs> {
  /// The least one and the last one.
  pub(super) starts: (u64, u64),
  /// The octets of the size field of the `Segment` beside the first one.
  pub(super) more: u64,
  /// The bytes in the EBML header that the details tell of.
  pub(super) header: u64,
  /// The bytes of each version that no document can have, the shortest first.
  pub(super) forbidden: &'needs [u64],
  /// How many versions are missing for their length.
  pub(super) missing: u64,
  /// The bytes that an element of the segment with a warning can need.
  pub(super) sizes: &'needs [u64],
  /// What it takes to look at one layout.
  pub(super) work: usize,
}

impl Search<'_> {
  /// The least start of the data behind a header with so many elements more than the details tell of.
  fn behind(self, others: u64) -> u64 {
    let own = self.header.saturating_add(others.saturating_mul(LEAST_SETTING));
    element(FOUR_OCTETS, own)
      .saturating_add(LEAST_MASTER)
      .saturating_add(self.more)
  }

  /// How many of the versions have a warning of none of `rooms`.
  fn open(self, mut rooms: Vec<Room>) -> u64 {
    rooms.sort_unstable();
    let long = element(TWO_OCTETS, BEYOND_A_NUMBER);
    let open = |(forbidden, left): (u64, Vec<Room>)| {
      let held = left.iter().filter(|room| room.whole >= long).count();
      forbidden.saturating_add(self.missing.saturating_sub(widen(held)))
    };
    let ways = settle_read(self.forbidden, &rooms).into_iter().map(open);
    ways.min().unwrap_or_default()
  }
}

impl Room {
  fn within(self, bytes: u64) -> Room {
    Room {
      read: self.read.min(bytes),
      whole: self.whole.min(bytes),
    }
  }
}

fn joined(lists: &[&[u64]]) -> Vec<u64> {
  let mut all = lists.concat();
  all.sort_unstable();
  all
}

/// The rooms from the place `first` in the list on, each up to `end` at the most, the smallest first.
fn within(rooms: &[Placed], first: usize, end: u64) -> Vec<Room> {
  let rooms = rooms.get(first..).unwrap_or_default().iter();
  let mut own: Vec<Room> = rooms
    .map(|(place, room)| room.within(end.saturating_sub(*place)))
    .collect();
  own.sort_unstable();
  own
}

impl Marks {
  /// Each of `places` with its room up to the next one of `starts`.
  fn rooms(&self, places: &[u64], starts: &[u64]) -> Vec<Placed> {
    let room = |place: &u64| {
      let next = starts.get(starts.partition_point(|start| start <= place)).copied();
      let whole = next.unwrap_or(self.end).min(self.end).saturating_sub(*place);
      let is_the_last = self.has_a_last && *place == self.stopped;
      let read = if is_the_last {
        whole
      } else {
        self.stopped.saturating_sub(*place).min(whole)
      };
      (*place, Room { read, whole })
    };
    places.iter().map(room).collect()
  }
}

impl Bounds {
  /// Those of `marks`, or nothing where an element has no room.
  pub(super) fn of(marks: &Marks) -> Option<Bounds> {
    let behind = &marks.behind[..];
    let starts = joined(&[&marks.values, &marks.masters, &marks.texts, &marks.recovered, behind]);
    let values = marks.rooms(&marks.values, &starts);
    // A master holds what stands behind it, but the next element that lacks one starts behind an entry.
    let around = joined(&[&marks.masters, &marks.recovered, behind]);
    let masters = marks.rooms(&marks.masters, &around);
    let headers = marks.rooms(&marks.masters, &starts);
    let texts = marks.rooms(&marks.texts, &starts);
    let hold = |own: &[Placed], least: u64| own.iter().all(|(_, room)| room.read >= least);
    let have_room = hold(&values, LEAST_ELEMENT) && hold(&headers, LEAST_ELEMENT) && hold(&texts, LEAST_UNDECODED_TEXT);
    have_room.then(|| Bounds {
      end: marks.end,
      bytes: marks.bytes,
      settings: values.iter().take_while(|(_, room)| room.read >= LEAST_SETTING).count(),
      values,
      masters,
      texts,
    })
  }

  /// How many elements have a room.
  pub(super) fn count(&self) -> usize {
    let all = [&self.values, &self.masters, &self.texts];
    all.iter().map(|own| own.len()).fold(0, usize::saturating_add)
  }

  /// The rooms beside `layout`, or nothing where an element has too few bytes.
  pub(super) fn rooms(&self, layout: Layout) -> Option<Rooms> {
    let rooms = Rooms {
      values: within(&self.values, layout.settings, layout.end),
      entries: within(&self.masters, layout.entries, layout.end),
      texts: within(&self.texts, 0, layout.end),
      is_exact: layout.is_exact,
    };
    let hold = |own: &[Room], least: u64| own.first().is_none_or(|room| room.read >= least);
    let have_room = hold(&rooms.values, LEAST_ELEMENT)
      && hold(&rooms.entries, LEAST_ELEMENT)
      && hold(&rooms.texts, LEAST_UNDECODED_TEXT);
    have_room.then_some(rooms)
  }

  /// Every start at which something changes: a warning more can be ahead of the segment or tell of a version, the header
  /// has the bytes of one element more that the details do not have, and the end of the data moves behind an element,
  /// where their bytes are known. No start between two of these gives more than the one ahead of it.
  fn starts(&self, search: Search<'_>) -> Vec<u64> {
    let headed = LEAST_MASTER.saturating_add(search.more);
    let versions = [
      LEAST_SETTING,
      element(TWO_OCTETS, 1),
      element(TWO_OCTETS, BEYOND_A_NUMBER),
    ];
    let behind = |(place, _): &Placed| versions.map(|bytes| place.saturating_add(bytes).saturating_add(headed));
    let masters = self.masters.iter().flat_map(|(place, _)| {
      let own = [LEAST_MASTER, headed];
      own.map(|bytes| place.saturating_add(bytes))
    });
    let last = [&self.values, &self.masters, &self.texts].map(|own| own.last());
    let by_the_end = last.into_iter().flatten().flat_map(|(place, _)| {
      let start = |size: &u64| Some(place.saturating_add(*size).saturating_sub(self.bytes?));
      search.sizes.iter().filter_map(start)
    });
    let others = (0..=widen(self.values.len())).map(|others| search.behind(others));
    let (first, last) = search.starts;
    let first = first.max(search.behind(0));
    let own = self.values.iter().flat_map(behind).chain(masters).chain(by_the_end);
    let mut starts: Vec<u64> = own.chain(others).chain([first]).collect();
    starts.retain(|start| (first..=last).contains(start));
    starts.sort_unstable();
    starts.dedup();
    starts
  }

  /// The layouts of the warnings by the starts of the segment's data, in their order. Where they take too much work, only
  /// the first one is there with each number of versions that have a warning, and what the others could give is not asked:
  /// it leaves the segment the most room and the most warnings.
  pub(super) fn layouts(&self, search: Search<'_>) -> Vec<Layout> {
    let mut found: Vec<Layout> = Vec::new();
    // The largest rooms of the header's elements but the last one, as many as there are versions.
    let (mut largest, mut passed) = ([0; VERSIONS], 0);
    for start in self.starts(search) {
      let settings = self
        .values
        .partition_point(|(place, _)| place.saturating_add(BEHIND_A_SETTING) <= start);
      let own = self.values.get(passed..settings.saturating_sub(1)).unwrap_or_default();
      for (_, room) in own {
        let [least, most] = largest;
        largest = [least.max(room.whole).min(most), most.max(room.whole)];
      }
      passed = passed.max(settings.saturating_sub(1));
      found.extend(self.beside(start, settings, largest, search));
    }
    if found.len().saturating_mul(search.work) > MOST_WORK {
      let mut open = u64::MAX;
      found.retain(|layout| {
        let is_better = layout.versions < open;
        open = open.min(layout.versions);
        is_better
      });
      for layout in &mut found {
        (layout.end, layout.is_exact) = (self.end, false);
      }
    }
    found
  }

  /// The layout of the warnings where the data start at `start`, with so many values in the header, or nothing where one
  /// is of no element then: a value is in the header or in an element of the segment, and what lacks an element is there
  /// too, or is the `Segment`.
  fn beside(&self, start: u64, settings: usize, largest: [u64; VERSIONS], search: Search<'_>) -> Option<Layout> {
    let child = start.saturating_add(LEAST_MASTER);
    let ahead = self
      .masters
      .partition_point(|(place, _)| place.saturating_add(LEAST_MASTER) <= start);
    let has_a_place = self.values.get(settings).is_none_or(|(place, _)| *place >= child)
      && self.masters.get(ahead).is_none_or(|(place, _)| *place >= start)
      && settings <= self.settings;
    let header = start.saturating_sub(LEAST_MASTER.saturating_add(search.more));
    let nearest = settings.checked_sub(1).and_then(|place| self.values.get(place));
    let nearest = nearest.map(|(place, room)| room.within(header.saturating_sub(*place)));
    let rooms = largest.map(|whole| Room { read: whole, whole });
    let versions = search.open(rooms.into_iter().chain(nearest).collect());
    // The others are of elements of the header that the details do not have.
    let all = widen(search.forbidden.len()).saturating_add(search.missing);
    let others = widen(settings).saturating_sub(all.saturating_sub(versions));
    let has_room = nearest.is_none_or(|room| room.whole >= LEAST_SETTING) && search.behind(others) <= start;
    (has_a_place && has_room).then(|| Layout {
      start,
      versions,
      settings,
      entries: self.masters.partition_point(|(place, _)| *place < child),
      end: self
        .bytes
        .map_or(self.end, |bytes| start.saturating_add(bytes).min(self.end)),
      is_exact: true,
    })
  }
}
