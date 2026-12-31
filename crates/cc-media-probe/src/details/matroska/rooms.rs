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

use super::constants::{
  BEHIND_A_SETTING, BEYOND_A_NUMBER, FOUR_OCTETS, LEAST_ELEMENT, LEAST_MASTER, LEAST_SETTING, LEAST_UNDECODED_TEXT,
  MOST_WORK, TWO_OCTETS, VERSIONS,
};
use super::content::element;
use super::entries::Required;
use super::matching::settle_read;
use crate::utilities::widen;

/// Where the elements stand that warnings tell of, each list in its order, and where they can end.
#[derive(Debug, Default)]
pub(super) struct Marks {
  pub(super) noted: Vec<u64>,
  pub(super) damage: Vec<u64>,
  /// Values without a version warning, versions without a value warning, and elements with both.
  pub(super) values: Vec<u64>,
  pub(super) versions: Vec<u64>,
  pub(super) paired: Vec<u64>,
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
  /// Space after a minimum Tracks header. For values and versions the
  /// minimum `TrackEntry` header is already deducted. Texts can belong to Info.
  pub(super) before: u64,
}

/// A warning's place and its room.
pub(super) type Placed = (u64, Room);

/// The rooms of the warnings of one layout, the smallest first.
#[derive(Debug)]
#[cfg_attr(test, derive(Default))]
pub(super) struct Rooms {
  pub(super) noted: Vec<Room>,
  /// Bytes after the earliest possible track child through the available input.
  pub(super) extent: u64,
  /// Absolute segment bounds for fitting the same fields at different starts.
  pub(super) start: u64,
  pub(super) limit: u64,
  pub(super) recovered: Vec<u64>,
  pub(super) declared: u64,
  /// Unsampled segment starts can move the trailing gap.
  pub(super) sparse: bool,
  /// Damage can belong to a different master, but cannot split a retained leaf.
  pub(super) damage: Vec<u64>,
  pub(super) version_offsets: Vec<u64>,
  /// How many of those bytes precede a failure.
  pub(super) reached: u64,
  /// Bytes of the segment before a source failure, if one is known.
  pub(super) read: u64,
  /// Version warnings that can be of flags in the first segment.
  pub(super) versions: Vec<Room>,
  /// Versions too early for a flag. Their elements still take space.
  pub(super) earlier: usize,
  /// Elements with a value warning and a version warning at the same offset.
  pub(super) paired: Vec<Room>,
  /// Those of the values in the segment.
  pub(super) values: Vec<Room>,
  /// At most one value fits after a top-level header but before a `TrackEntry` can have a child.
  pub(super) early: Option<Room>,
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
  stopped: u64,
  bytes: Option<u64>,
  /// Only the last element of each kind can gain room as the segment end moves.
  last_offsets: Vec<u64>,
  recovered: Vec<u64>,
  damage: Vec<u64>,
  /// The work of checking a placement, counting both warnings of each pair.
  pub(super) count: usize,
  noted: Vec<Placed>,
  versions: Vec<Placed>,
  paired: Vec<Placed>,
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
  /// End usable by gaps between retained fields.
  gap_end: u64,
  /// Upper bound for an element together with the entries behind it.
  through: u64,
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
  pub(super) tails: Option<&'needs [u64]>,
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
    let needs: Vec<_> = self
      .forbidden
      .iter()
      .map(|&bytes| Required {
        bytes,
        before: 0,
        retained: true,
      })
      .collect();
    let ways = settle_read(&needs, &rooms).into_iter().map(open);
    ways.min().unwrap_or_default()
  }
}

impl Room {
  fn within(self, bytes: u64) -> Room {
    Room {
      read: self.read.min(bytes),
      whole: self.whole.min(bytes),
      before: self.before,
    }
  }
}

fn joined<'places>(lists: impl IntoIterator<Item = &'places [u64]>) -> Vec<u64> {
  let mut all: Vec<u64> = lists.into_iter().flatten().copied().collect();
  all.sort_unstable();
  all
}

/// The rooms from `first` on, each bounded by the layout's end, the smallest first.
fn within(rooms: &[Placed], first: usize, layout: Layout, child: u64) -> Vec<Room> {
  let rooms = rooms.get(first..).unwrap_or_default().iter();
  let mut own: Vec<Room> = rooms
    .map(|(place, room)| Room {
      before: place.saturating_sub(child),
      ..room.within(layout.end.saturating_sub(*place))
    })
    .collect();
  own.sort_unstable();
  own
}

impl Bounds {
  /// Those of `marks`, or nothing where an element has no room.
  pub(super) fn of(marks: &Marks) -> Option<Bounds> {
    let behind = &marks.behind[..];
    let starts = joined(marks.inside().chain([behind, &marks.damage]));
    let values = marks.rooms(&marks.values, &starts);
    let versions = marks.rooms(&marks.versions, &starts);
    let paired = marks.rooms(&marks.paired, &starts);
    // A master holds what stands behind it, but the next element that lacks one starts behind an entry.
    let around = joined([&marks.masters[..], &marks.recovered, behind]);
    let masters = marks.rooms(&marks.masters, &around);
    let headers = marks.rooms(&marks.masters, &starts);
    let texts = marks.rooms(&marks.texts, &starts);
    let hold = |own: &[Placed], least: u64| own.iter().all(|(_, room)| room.read >= least);
    let have_room = [&values, &versions, &paired, &headers]
      .into_iter()
      .all(|own| hold(own, LEAST_ELEMENT))
      && hold(&texts, LEAST_UNDECODED_TEXT);
    have_room.then(|| Bounds {
      end: marks.end,
      stopped: if marks.has_a_last { u64::MAX } else { marks.stopped },
      bytes: marks.bytes,
      damage: marks.damage.clone(),
      recovered: marks.recovered.clone(),
      last_offsets: marks.elements().filter_map(|own| own.last().copied()).collect(),
      count: marks.elements().map(<[u64]>::len).fold(
        paired
          .len()
          .saturating_add(marks.damage.len())
          .saturating_add(marks.recovered.len()),
        usize::saturating_add,
      ),
      noted: marks.rooms(&marks.noted, &starts),
      versions,
      paired,
      settings: values.iter().take_while(|(_, room)| room.read >= LEAST_SETTING).count(),
      values,
      masters,
      texts,
    })
  }

  /// The rooms beside `layout`, or nothing where an element has too few bytes.
  pub(super) fn rooms(&self, layout: Layout) -> Option<Rooms> {
    // A flag comes after the headers of `Tracks` and `TrackEntry`.
    let first = layout.start.saturating_add(LEAST_MASTER).saturating_add(LEAST_ELEMENT);
    let before = self.versions.partition_point(|(offset, _)| *offset < first);
    let early = self
      .values
      .get(layout.settings)
      .filter(|(offset, _)| *offset < first)
      .map(|(offset, room)| Room {
        before: offset.saturating_sub(layout.start.saturating_add(LEAST_MASTER)),
        ..room.within(layout.end.saturating_sub(*offset))
      });
    let mut noted = within(&self.noted, 0, layout, first);
    noted.sort_unstable_by_key(|room| room.before);
    let mut version_offsets: Vec<_> = self
      .versions
      .iter()
      .chain(&self.paired)
      .map(|(place, _)| *place)
      .collect();
    version_offsets.sort_unstable();
    let rooms = Rooms {
      sparse: layout.gap_end > layout.end,
      declared: if layout.is_exact {
        self.bytes.unwrap_or(u64::MAX)
      } else {
        u64::MAX
      },
      version_offsets,
      damage: self.damage.clone(),
      recovered: self.recovered.clone(),
      noted,
      extent: layout.through.saturating_sub(first),
      start: layout.start,
      limit: layout.gap_end.min(self.stopped),
      reached: self.stopped.saturating_sub(first),
      read: self.stopped.saturating_sub(layout.start),
      versions: within(&self.versions, before, layout, first),
      earlier: before,
      paired: within(&self.paired, 0, layout, first),
      values: within(
        &self.values,
        layout.settings.saturating_add(usize::from(early.is_some())),
        layout,
        first,
      ),
      early,
      entries: within(
        &self.masters,
        layout.entries,
        layout,
        layout.start.saturating_add(LEAST_MASTER),
      ),
      // An Info text can start two bytes earlier than a CodecName.
      texts: within(&self.texts, 0, layout, layout.start.saturating_add(LEAST_MASTER)),
      is_exact: layout.is_exact,
    };
    let hold = |own: &[Room], least: u64| own.first().is_none_or(|room| room.read >= least);
    let have_room = early.is_none_or(|room| room.read >= LEAST_ELEMENT)
      && [&rooms.values, &rooms.entries, &rooms.versions, &rooms.paired]
        .into_iter()
        .all(|own| hold(own, LEAST_ELEMENT))
      && hold(&rooms.texts, LEAST_UNDECODED_TEXT);
    have_room.then_some(rooms)
  }

  /// Include each shift that can enlarge a trailing gap for whole
  /// fields. For a wide range retain the individual size thresholds.
  fn starts(&self, search: Search<'_>) -> (impl Iterator<Item = u64> + Clone, bool) {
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
    let by_the_end = self.last_offsets.iter().flat_map(|place| {
      let start = |size: &u64| Some(place.saturating_add(*size).saturating_sub(self.bytes?));
      search.sizes.iter().filter_map(start)
    });
    let others = (0..=widen(self.values.len())).map(|others| search.behind(others));
    let (first, last) = search.starts;
    let first = first.max(search.behind(0));
    let own = self.values.iter().flat_map(behind).chain(masters).chain(by_the_end);
    // Keep the dense prefix as a range. A large Void can move the last
    // viable start by many bytes without adding a single reported field.
    let mut through = first.saturating_sub(1);
    let mut complete = true;
    if let Some(bytes) = self.bytes
      && self.count > 0
    {
      let end = last.min(self.end.saturating_sub(bytes));
      let count = end.saturating_sub(first).saturating_add(1);
      complete = count.saturating_mul(widen(search.work)) <= widen(MOST_WORK);
      if complete {
        through = end;
      }
    }
    if through >= last {
      return ((first..=last).chain(Vec::new()), complete);
    }
    let mut starts: Vec<u64> = own.chain(others).chain([first]).collect();
    if !complete && let (Some(bytes), Some(tails)) = (self.bytes, search.tails) {
      let tracks = self
        .values
        .iter()
        .chain(&self.noted)
        .chain(&self.versions)
        .chain(&self.paired)
        .chain(&self.masters)
        .chain(&self.texts);
      for (place, _) in tracks {
        starts.extend(
          tails
            .iter()
            .map(|tail| place.saturating_add(*tail).saturating_sub(bytes)),
        );
      }
    }
    starts.retain(|start| *start > through && *start <= last);
    starts.sort_unstable();
    starts.dedup();
    ((first..=through).chain(starts), complete)
  }

  /// The layouts of the warnings by the starts of the segment's data, in their order. Where they take too much work, only
  /// the first one is there with each number of versions that have a warning, and what the others could give is not asked:
  /// it leaves the segment the most room and the most warnings.
  pub(super) fn layouts(&self, mut search: Search<'_>) -> impl Iterator<Item = Layout> {
    if search
      .tails
      .is_some_and(|tails| tails.len().saturating_mul(self.count) > MOST_WORK)
    {
      search.tails = None;
    }
    // The largest rooms of the header's elements but the last one, as many as there are versions.
    let (mut largest, mut passed) = ([0; VERSIONS], 0);
    let (starts, complete) = self.starts(search);
    let limit = MOST_WORK.checked_div(search.work).unwrap_or(usize::MAX);
    let may_exceed = starts.size_hint().1.is_none_or(|count| count > limit);
    let layouts = starts.filter_map(move |start| {
      let settings = self
        .values
        .partition_point(|(place, _)| place.saturating_add(BEHIND_A_SETTING) <= start);
      let own = self.values.get(passed..settings.saturating_sub(1)).unwrap_or_default();
      for (_, room) in own {
        let [least, most] = largest;
        largest = [least.max(room.whole).min(most), most.max(room.whole)];
      }
      passed = passed.max(settings.saturating_sub(1));
      let mut layout = self.beside(start, settings, largest, search)?;
      if complete {
        layout.gap_end = layout.end;
        layout.through = layout.end;
      }
      Some(layout)
    });
    // Count only if even the filtered starts might cross the bound.
    // The usual search stops as soon as the caller finds a layout.
    let bounded = may_exceed && layouts.clone().nth(limit).is_some();
    let mut open = u64::MAX;
    layouts.filter_map(move |mut layout| {
      if bounded {
        if layout.versions >= open {
          return None;
        }
        open = layout.versions;
        layout.end = self.end;
        layout.gap_end = self.end;
        layout.is_exact = false;
      }
      Some(layout)
    })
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
    let rooms = largest.map(|whole| Room {
      read: whole,
      whole,
      before: 0,
    });
    let versions = search.open(rooms.into_iter().chain(nearest).collect());
    // The others are of elements of the header that the details do not have.
    let all = widen(search.forbidden.len()).saturating_add(search.missing);
    let others = widen(settings).saturating_sub(all.saturating_sub(versions));
    let has_room = nearest.is_none_or(|room| room.whole >= LEAST_SETTING) && search.behind(others) <= start;
    let end = self
      .bytes
      .map_or(self.end, |bytes| start.saturating_add(bytes).min(self.end));
    (has_a_place && has_room).then_some(Layout {
      start,
      versions,
      settings,
      entries: self.masters.partition_point(|(place, _)| *place < child),
      end,
      gap_end: self.end,
      through: if search.tails.is_some() { end } else { self.end },
      is_exact: true,
    })
  }
}
