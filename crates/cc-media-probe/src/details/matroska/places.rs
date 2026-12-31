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

//! Where the warnings of a report that is read, or of an error's observations, stand (JSON guide section 8). Each tells
//! of an element at its offset, so all of them have to fit into one input: the EBML header, the first segment, and what
//! follows it. Nothing in a report says where the data of that segment start, but each warning bounds it, as do the
//! length of the input and the bytes that give the bit rate. So reading looks for a start that suits them all, and what
//! a warning can tell of hangs on the side of it that the warning is on.
//!
//! The review of plan revision 315 read reports in which a warning of a version and one of trailing data stood inside
//! the segment, those of a duration and of a bit rate at two starts of it, and two elements at one offset. That of
//! revision 319 read warnings of elements that had no room there (`rooms`), and a segment behind which nothing had room
//! for the one that a reason told of.

use super::constants::{LEAST_DOCUMENT, LEAST_ELEMENT, LEAST_MASTER};
use super::entries::Noted;
use super::needs::Held;
use super::rooms::{Bounds, Layout, Marks, Placed, Room, Rooms, Search};
use crate::constants::{
  BEYOND_EXACT_RANGE_CODE, DAMAGED_STRUCTURE_CODE, ELEMENT_VERSION_CODE, INCOMPLETE_HEADER_CODE, INVALID_VALUE_CODE,
  MISSING_ELEMENT_CODE, REPEATED_SEGMENT_CODE, SEEK_RECOVERY_CODE, TRAILING_DATA_CODE,
};
use crate::diagnostics::Diagnostic;
use crate::source::SourceIdentifier;
use crate::utilities::{NOT_DECODED_CODE, widen};

/// Where a probe stopped, for an error: nothing that it told of starts behind that, and it had read what it kept.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stop {
  pub(super) offset: u64,
  /// Whether a read failed there, of a byte that nothing told of then.
  pub(super) has_failed: bool,
  /// The bytes of the longest element that the probe can have kept behind the offset. The warning of its last one found
  /// no room then, and the walk stopped at the start of that one.
  pub(super) last: Option<u64>,
}

/// What else tells where the first segment lies.
#[derive(Debug, Default)]
pub(super) struct Extent {
  /// The fewest bytes ahead of its data.
  pub(super) ahead: u64,
  /// The fewest bytes of its data, by what is known to be in them.
  pub(super) least: u64,
  /// The bytes of its data, where they are known.
  pub(super) bytes: Option<u64>,
  /// Whether the input holds all of them, since the probe walked them to their end.
  pub(super) has_ended: bool,
  /// Where the probe stopped, for an error.
  pub(super) stop: Option<Stop>,
  /// The fewest bytes of a segment behind the first one that is known to be there and of which nothing says where.
  pub(super) hidden: u64,
  /// The length of the input, where it is known.
  pub(super) length: Option<u64>,
  /// Where the documents behind it start, in their order.
  pub(super) further: Vec<u64>,
  /// How many warnings of a length beyond the exact range there can be at the most.
  pub(super) sizes: u64,
  /// How many of a time or a rate beyond it.
  pub(super) times: u64,
}

/// The offsets of the warnings of one input, each list in its order, and where the first segment's data can start
/// beside them.
#[derive(Debug)]
pub(super) struct Places {
  bounds: Bounds,
  /// How many warnings tell of a length beyond the exact range.
  pub(super) sizes: u64,
  /// How many tell of a time or a rate beyond it.
  pub(super) times: u64,
  /// Whether one tells that the probe ended inside the EBML header.
  pub(super) has_a_cut_header: bool,
  /// Where the last element of the first segment that a warning names ends at the least.
  pub(super) reached: u64,
  /// Where the segment ends at the most.
  pub(super) end: u64,
  /// Where what was read of it ends at the most.
  within: u64,
  /// How far an element that the probe kept last can reach behind that.
  beyond: u64,
  /// Whether nothing says that the probe came to the first segment.
  pub(super) can_lack_the_segment: bool,
  first: u64,
  last: u64,
}

/// The offsets of the warnings of `code`, in their order. Value and version checks precede selection of the
/// winning copy of Tracks, so these structural warnings never identify a stream.
fn offsets(kept: &[Diagnostic], code: &str) -> Option<Vec<u64>> {
  let own = kept.iter().filter(|entry| entry.warns_of(code));
  let structural = matches!(code, INVALID_VALUE_CODE | ELEMENT_VERSION_CODE);
  let place = |entry: &Diagnostic| {
    let is_of_the_input = entry.source_identifier() == SourceIdentifier::primary();
    entry
      .offset()
      .filter(|_| is_of_the_input && (!structural || entry.stream().is_none()))
  };
  let mut offsets = own.map(place).collect::<Option<Vec<u64>>>()?;
  offsets.sort_unstable();
  Some(offsets)
}

/// Whether the primary input has each of the diagnostics `kept` that names a place by `end`, whatever its code, or ahead
/// of it where a read `has_failed` there. The start of the input is that of what tells of the whole.
fn were_reached(kept: &[Diagnostic], end: u64, has_failed: bool) -> bool {
  let is_of_the_input = |entry: &&Diagnostic| entry.source_identifier() == SourceIdentifier::primary();
  let mut places = kept.iter().filter(is_of_the_input).filter_map(Diagnostic::offset);
  places.all(|place| place < end || (place == end && (!has_failed || place == 0)))
}

/// Whether the probe came to what it told of before it stopped, and ahead of the end of the `input`.
fn is_ahead_of_the_stop(kept: &[Diagnostic], extent: &Extent, input: u64) -> bool {
  let stopped = extent.stop.map_or(u64::MAX, |stop| stop.offset);
  let has_failed = extent.stop.is_some_and(|stop| stop.has_failed);
  were_reached(kept, stopped.min(input), has_failed) && end_by(&extent.further, LEAST_MASTER, stopped)
}

/// Whether so many `bytes` from the last of `offsets` on end by `end`.
fn end_by(offsets: &[u64], bytes: u64, end: u64) -> bool {
  let reached = offsets.last().map(|offset| offset.checked_add(bytes));
  reached.is_none_or(|own| own.is_some_and(|own| own <= end))
}

/// Whether the segments behind the first one stand one behind the other and end by `end` and ahead of the `trailing` data,
/// of which there is a byte at the least: those `repeated` behind the header of another one, and the `documents` with a
/// header of their own (the review of plan revision 316).
fn follow_each_other((repeated, trailing): (&[u64], &[u64]), documents: &[u64], end: u64) -> bool {
  let is_there = trailing.len() <= 1 && end_by(trailing, 1, end);
  let end = trailing.first().copied().unwrap_or(end).min(end);
  let repeated = repeated.iter().map(|offset| (*offset, LEAST_MASTER));
  let documents = documents.iter().map(|offset| (*offset, LEAST_DOCUMENT));
  let mut segments: Vec<(u64, u64)> = repeated.chain(documents).collect();
  segments.sort_unstable();
  let reached = segments.into_iter().try_fold(0_u64, |reached, (offset, bytes)| {
    offset.checked_add(bytes).filter(|_| offset >= reached)
  });
  is_there && reached.is_some_and(|reached| reached <= end)
}

/// Only a version and a value warning may describe the same element. Separate those pairs before
/// checking distances so that both warnings have one room and neither can serve another element.
fn element_marks(
  kept: &[Diagnostic],
  repeated: &[u64],
  trailing: &[u64],
  occurrences: &[Noted],
  omitted: &mut u64,
) -> Option<Marks> {
  let mut versions = offsets(kept, ELEMENT_VERSION_CODE)?;
  let mut values = offsets(kept, INVALID_VALUE_CODE)?;
  let mut noted = Vec::with_capacity(occurrences.len());
  for note in occurrences {
    let place = note.offset;
    let version = versions.binary_search(&place).is_ok();
    let value = values.binary_search(&place).is_ok();
    if value && note.invalid == Some(false) {
      return None;
    }
    let missing = u64::from(!version).saturating_add(u64::from(note.invalid == Some(true) && !value));
    *omitted = omitted.checked_sub(missing)?;
    noted.push(place);
  }
  // These occurrences have their own places even when their diagnostics
  // were omitted. Neither a warning nor an omission can serve twice.
  for list in [&mut versions, &mut values] {
    if !list.is_sorted_by(|left, right| left < right) {
      return None;
    }
    list.retain(|place| noted.binary_search(place).is_err());
  }
  // Damage may identify a master already warned of or just a single bad
  // byte. In either case it bounds the preceding element. A noted flag
  // cannot itself be a duplicate skipped before a version decision.
  let damage = offsets(kept, DAMAGED_STRUCTURE_CODE)?;
  let masters = offsets(kept, MISSING_ELEMENT_CODE)?;
  let recovered = offsets(kept, SEEK_RECOVERY_CODE)?;
  let texts = offsets(kept, NOT_DECODED_CODE)?;
  if noted
    .iter()
    .chain(&values)
    .chain(&texts)
    .any(|place| damage.binary_search(place).is_ok())
  {
    return None;
  }
  let (paired, values): (Vec<u64>, Vec<u64>) = values
    .into_iter()
    .partition(|place| versions.binary_search(place).is_ok());
  let mut elements = [&values[..], &versions, &masters, &texts, &noted, repeated, trailing].concat();
  elements.sort_unstable();
  // A recovered top-level master can itself lack a child, but
  // no other element can start inside its ID and size field.
  let mut previous_end = 0;
  for &place in &recovered {
    let end = place.checked_add(LEAST_MASTER)?;
    let next_damage = damage.partition_point(|offset| *offset <= place);
    if place < previous_end || damage.get(next_damage).is_some_and(|offset| *offset < end) {
      return None;
    }
    previous_end = end;
    let first = elements.partition_point(|offset| *offset < place);
    if elements
      .get(first)
      .is_some_and(|offset| *offset == place && masters.binary_search(offset).is_err())
    {
      return None;
    }
    let next = elements.partition_point(|offset| *offset <= place);
    if elements
      .get(next)
      .is_some_and(|offset| offset.saturating_sub(place) < LEAST_MASTER)
    {
      return None;
    }
  }
  let apart = elements.is_sorted_by(|left, right| right.saturating_sub(*left) >= LEAST_ELEMENT);
  if !apart || !paired.is_sorted_by(|left, right| left < right) {
    return None;
  }
  let versions = versions
    .into_iter()
    .filter(|place| paired.binary_search(place).is_err())
    .collect();
  Some(Marks {
    noted,
    damage,
    values,
    versions,
    paired,
    masters,
    texts,
    recovered,
    ..Marks::default()
  })
}

impl Marks {
  /// Each of `places` with its room up to the next one of `starts`.
  pub(super) fn rooms(&self, places: &[u64], starts: &[u64]) -> Vec<Placed> {
    let room = |place: &u64| {
      let next = starts.get(starts.partition_point(|start| start <= place)).copied();
      let whole = next.unwrap_or(self.end).min(self.end).saturating_sub(*place);
      let is_the_last = self.has_a_last && *place == self.stopped;
      let read = if is_the_last {
        whole
      } else {
        self.stopped.saturating_sub(*place).min(whole)
      };
      (*place, Room { read, whole, before: 0 })
    };
    places.iter().map(room).collect()
  }
}

impl Marks {
  pub(super) fn elements(&self) -> impl Iterator<Item = &[u64]> {
    [
      &self.values,
      &self.versions,
      &self.paired,
      &self.masters,
      &self.texts,
      &self.noted,
    ]
    .into_iter()
    .map(Vec::as_slice)
  }

  /// Offsets inside the first document, up through its first segment.
  pub(super) fn inside(&self) -> impl Iterator<Item = &[u64]> {
    self.elements().chain([self.recovered.as_slice()])
  }
}

impl Places {
  /// Those of the warnings `kept`, or nothing where no input has them beside that `extent`.
  pub(super) fn of(kept: &[Diagnostic], extent: &Extent, notes: &[Noted], omitted: &mut u64) -> Option<Places> {
    let of = |code: &str| offsets(kept, code);
    let repeated = of(REPEATED_SEGMENT_CODE)?;
    let (trailing, headers) = (of(TRAILING_DATA_CODE)?, of(INCOMPLETE_HEADER_CODE)?);
    let marks = element_marks(kept, &repeated, &trailing, notes, omitted)?;
    let mut times = of(BEYOND_EXACT_RANGE_CODE)?;
    let sizes = times.partition_point(|offset| *offset == 0);
    times.drain(..sizes);

    let input = extent.length.unwrap_or(u64::MAX);

    let stop = extent.stop;
    // What stands behind the segment is told by bytes that were read.
    let seen = stop
      .filter(|stop| stop.has_failed)
      .map_or(input, |stop| stop.offset.min(input));

    let is_in_order = follow_each_other((&repeated, &trailing), &extent.further, seen)
      && widen(sizes) <= extent.sizes
      && widen(times.len()) <= extent.times;

    let next = extent.further.first();
    let behind = [repeated.first(), trailing.first(), next].map(Option::<&u64>::copied);
    let behind = behind.into_iter().flatten().min();
    let end = behind.unwrap_or(input).min(input).checked_sub(extent.hidden)?;
    let within = stop.map_or(end, |stop| stop.offset.min(end));
    let beyond = stop.and_then(|stop| stop.last).unwrap_or(0);
    let furthest_end = within.saturating_add(beyond).min(end);
    let furthest = marks.inside().filter_map(|own| own.last()).max();
    let reached = furthest.map_or(0, |own| own.saturating_add(LEAST_ELEMENT));
    let are_inside = marks.inside().all(|own| end_by(own, LEAST_ELEMENT, furthest_end));
    let are_settings = headers.iter().all(|offset| *offset == 0);
    let mut lowest = marks.values.first().into_iter().chain(marks.masters.first());
    let have_a_parent = lowest.all(|first| *first >= LEAST_MASTER);
    let is_ahead_of_the_stop = is_ahead_of_the_stop(kept, extent, input);
    if !(is_in_order && are_inside && are_settings && have_a_parent && is_ahead_of_the_stop) {
      return None;
    }

    // What the warnings and the extent say of the start of the data, at the least and at the most.
    let size = extent.bytes.unwrap_or(extent.least).max(extent.least);
    let held = if extent.has_ended { size } else { extent.least };
    let from = |offset: u64| Some(offset.saturating_add(LEAST_ELEMENT).saturating_sub(extent.bytes?));
    let starts = marks.inside().filter_map(|own| from(*own.last()?));
    let first = starts.chain(times.last().copied()).fold(extent.ahead, u64::max);
    let ahead_of = |place: Option<u64>, least: u64| place.map_or(Some(u64::MAX), |place| place.checked_sub(least));
    let last = [
      behind
        .unwrap_or(u64::MAX)
        .checked_sub(extent.hidden)?
        .checked_sub(size)?,
      ahead_of(Some(end), held)?,
      ahead_of(Some(furthest_end), extent.least)?,
      ahead_of(marks.texts.first().copied(), LEAST_MASTER)?,
      ahead_of(marks.versions.first().copied(), LEAST_MASTER)?,
      ahead_of(marks.noted.first().copied(), LEAST_MASTER.saturating_add(LEAST_ELEMENT))?,
      ahead_of(
        marks.paired.first().copied(),
        LEAST_MASTER.saturating_add(LEAST_ELEMENT),
      )?,
      ahead_of(marks.recovered.first().copied(), 0)?,
      ahead_of(times.first().copied(), 0)?,
    ];
    let can_lack_the_segment = behind.is_none()
      && extent.hidden == 0
      && extent.least == 0
      && marks.texts.is_empty()
      && marks.noted.is_empty()
      && marks.versions.is_empty()
      && marks.paired.is_empty()
      && marks.recovered.is_empty()
      && times.is_empty();
    // A probe that ended ahead of the segment never came to its data.
    let has_a_cut_header = !headers.is_empty();
    if has_a_cut_header && !can_lack_the_segment {
      return None;
    }
    let first = if has_a_cut_header { u64::MAX } else { first };
    let last = if can_lack_the_segment {
      u64::MAX
    } else {
      last.into_iter().fold(u64::MAX, u64::min)
    };
    let marks = Marks {
      behind: [&repeated[..], &trailing, &extent.further].concat(),
      end,
      stopped: stop.map_or(u64::MAX, |stop| stop.offset),
      has_a_last: beyond > 0,
      bytes: extent.bytes,
      ..marks
    };
    Some(Places {
      bounds: Bounds::of(&marks)?,
      sizes: widen(sizes),
      times: widen(times.len()),
      has_a_cut_header,
      can_lack_the_segment,
      reached,
      end,
      within,
      beyond,
      first,
      last,
    })
  }

  /// What the warnings can tell of, by the starts of the segment's data that suit them all and that `search` can take.
  pub(super) fn layouts(&self, search: Search<'_>) -> impl Iterator<Item = Layout> {
    let (first, last) = search.starts;
    let starts = (self.first.max(first), self.last.min(last));
    self.bounds.layouts(Search { starts, ..search })
  }

  /// How many warnings and what else has a place there.
  pub(super) fn count(&self) -> usize {
    self.bounds.count
  }

  /// The rooms of the warnings beside `layout`, or nothing where one has too few bytes.
  pub(super) fn rooms(&self, layout: Layout) -> Option<Rooms> {
    self.bounds.rooms(layout)
  }

  /// Whether data that start at `start` can have what is `held`, and by where they were read.
  pub(super) fn hold(&self, start: u64, held: Held) -> bool {
    let ends_by = |bytes: u64, end: u64| start.checked_add(bytes).is_some_and(|own| own <= end);
    self.can_lack_the_segment
      || (ends_by(held.whole, self.end) && ends_by(held.read.saturating_sub(self.beyond), self.within))
  }
}
