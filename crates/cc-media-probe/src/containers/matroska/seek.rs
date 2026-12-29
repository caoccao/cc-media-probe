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

//! `SeekHead` evidence (RFC 9559 sections 5.1.1 and 6.3). Enumeration has priority over the index.
//! Recovery considers only positions strictly beyond the last byte reached by the damaged enumeration, and none behind
//! an element whose end nothing tells: every such position can lie in that element's payload. An ID says that an
//! element starts, whatever became of its size, one that the end cuts included (the review of plan revision 309).
//!
//! An entry is wrong where the walk or recovery knows what stands at its position, and that is another element or none.
//! Nothing is said of an entry whose position neither of them reached. The elements of a segment stand one behind the
//! other, so an entry that leads between two known ones is wrong too. In doubt is only an entry that can name one of
//! those that say nothing and that the working memory had no room for (the review of plan revision 310).
//!
//! **Every byte that was read counts,** whatever kept the walk from the next one. The bytes of an ID rule an entry out
//! that names another one, and where the ID is whole, no other element starts in its header, or ahead of its end where
//! the size was read too (that of revision 311, which lost the ID ahead of a size that a limit refused).

use super::Walk;
use super::constants::{BOUNDED, SHARE_OF_PADDING};
use super::ebml::constants::LONGEST_HEADER;
use super::ebml::{Element, ElementHeader, HeaderStop, Step};
use super::reading::Stop;
use super::schema::constants::{ATTACHMENTS, CHAPTERS, EBML_HEADER, INFORMATION, SEEK_HEAD, SEGMENT, TAGS, TRACKS};
use super::schema::find;
use crate::Limit;
use crate::input::{Budget, InternalSource, Room};
use crate::utilities::widen;
use std::ops::Range;

/// What an element at the top level asks of an index.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Demand {
  /// The index has to name it.
  Needed,
  /// The index can name it and does not have to: it says nothing where it stands, or is the first `SeekHead`.
  Unneeded,
  /// It is as `Unneeded`, and those behind it up to the next known one are so too, which there was no room for.
  Unkept,
}

/// An element at the top level, or the first of several (`Demand::Unkept`).
#[derive(Clone, Copy)]
struct Met {
  position: u64,
  identifier: u32,
  demand: Demand,
}

#[derive(Default)]
pub(super) struct Index {
  pub(super) identifier: Option<u32>,
  pub(super) position: Option<u64>,
  entries: Vec<(u64, u32)>,
  /// The elements that the enumeration met, in file order.
  met: Vec<Met>,
  /// The first of those behind the last one of the list that it has no room for.
  unkept: Option<Met>,
  /// How far the enumeration went. Every element that starts ahead of that is known.
  passed: u64,
  first: Option<u64>,
  /// How many of the entries are in order, all of them unless one joined them since.
  ordered: usize,
  cursor: usize,
  pub(super) recovered_end: Option<u64>,
  /// Whether a part of the index was not read, which can hold what it seems to lack.
  is_cut: bool,
  /// Whether an entry names another element than stands at its position, or a position that has none.
  is_wrong: bool,
}

impl Index {
  /// Takes a top-level element of `identifier` that lies from its position to where it `reaches` at the least, and that
  /// the index has to name, but for the first `SeekHead`.
  pub(super) fn observe(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    (position, reaches): (u64, u64),
    identifier: u32,
  ) -> Result<(), Limit> {
    if identifier == SEEK_HEAD && self.first.is_none() {
      self.first = Some(position);
      self.observe_unneeded(budget, room, (position, reaches), identifier);
      return Ok(());
    }
    let kept = budget.require(Some(room), |budget| self.make_room(budget));
    if let Err(limit) = kept {
      // The walk ends here, and knows of this element what it read.
      self.stop((position, reaches), |label| label == identifier);
      return Err(limit);
    }
    self.pass(reaches);
    self.met.push(Met {
      position,
      identifier,
      demand: Demand::Needed,
    });
    Ok(())
  }

  /// Takes one as `observe` does that says nothing where it stands. One beyond its share of the working memory ends
  /// nothing, and leaves an entry in doubt that can lead to it.
  pub(super) fn observe_unneeded(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    (position, reaches): (u64, u64),
    identifier: u32,
  ) {
    self.pass(reaches);
    let mut met = Met {
      position,
      identifier,
      demand: Demand::Unneeded,
    };
    let taken = widen(self.met.len()).saturating_mul(widen(size_of::<Met>()));
    let has_a_share = taken < budget.limits().working_memory() / SHARE_OF_PADDING;
    let mut make_room = || {
      budget
        .giving_way(Some(&mut *room), |budget| self.make_room(budget))
        .is_ok()
    };
    if has_a_share && make_room() {
      self.met.push(met);
    } else if self.met.last().is_none_or(|last| last.demand != Demand::Unkept) {
      met.demand = Demand::Unkept;
      self.unkept.get_or_insert(met);
    }
  }

  /// Makes room for one element more, behind the first of those that had none.
  fn make_room(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    if let Some(unkept) = self.unkept {
      budget.try_reserve_one(&mut self.met)?;
      self.met.push(unkept);
      self.unkept = None;
    }
    budget.try_reserve_one(&mut self.met)
  }

  /// Takes that the enumeration knows every element that starts ahead of `position`.
  pub(super) fn pass(&mut self, position: u64) {
    self.passed = self.passed.max(position);
  }

  /// Holds the entries that name `position`, where the enumeration stopped, to the IDs that can stand there by what it
  /// read, and those behind it up to `end`, which these bytes are known to take, to no element.
  pub(super) fn stop(&mut self, (position, end): (u64, u64), can_be: impl Fn(u32) -> bool) {
    self.order();
    let start = self.entries.partition_point(|(other, _)| *other < position);
    self.hold(self.places(start, position), end, can_be);
  }

  /// Holds the entries at `places`, which name one position, to the IDs that `can_be` there, and those behind them to
  /// none ahead of `end`.
  fn hold(&mut self, places: Range<usize>, end: u64, can_be: impl Fn(u32) -> bool) {
    let next = self.entries.get(places.end);
    let leads_inside = next.is_some_and(|(next, _)| *next < end);
    let mut labels = self.entries.get(places).unwrap_or_default().iter();
    self.is_wrong |= leads_inside || labels.any(|(_, label)| !can_be(*label));
  }

  /// Whether an entry names an element of `identifier` at `position`. The entries are in order.
  fn has(&self, position: u64, identifier: u32) -> bool {
    self.entries.binary_search(&(position, identifier)).is_ok()
  }

  pub(super) fn store(&mut self, budget: &mut Budget, room: &mut dyn Room, data: u64) -> Result<(), Limit> {
    let (Some(identifier), Some(position)) = (self.identifier.take(), self.position.take()) else {
      return Ok(());
    };
    let absolute = data.checked_add(position);
    let Some(absolute) = absolute.filter(|_| ElementHeader::is_identifier(identifier)) else {
      // No element starts beyond the largest offset, and none has a number for its ID that is no Element ID.
      self.is_wrong = true;
      return Ok(());
    };
    budget.require(Some(room), |budget| budget.try_reserve_one(&mut self.entries))?;
    self.entries.push((absolute, identifier));
    Ok(())
  }

  /// Takes that a `SeekHead` or an entry of it was not read whole.
  pub(super) fn lose(&mut self) {
    (self.identifier, self.position, self.is_cut) = (None, None, true);
  }

  fn order(&mut self) {
    if self.ordered < self.entries.len() {
      self.entries.sort_unstable();
      self.entries.dedup();
      self.ordered = self.entries.len();
    }
  }

  /// The places of the entries from `start` on that name `position`.
  fn places(&self, start: usize, position: u64) -> Range<usize> {
    let behind = self.entries.iter().skip(start);
    let here = behind.take_while(|(same, _)| *same == position);
    start..start.saturating_add(here.count())
  }

  /// The next position that the index names, with the places of the entries that name it.
  fn next_position(&mut self) -> Option<(u64, Range<usize>)> {
    let (position, _) = *self.entries.get(self.cursor)?;
    let places = self.places(self.cursor, position);
    self.cursor = places.end;
    Some((position, places))
  }

  /// Where the first `SeekHead` starts, if the index disagrees with the enumeration, `whole` or not, of a segment that
  /// ends at `end`, where that is known.
  pub(super) fn disagreement(&mut self, budget: &mut Budget, whole: bool, end: Option<u64>) -> Option<u64> {
    self.order();
    // The segment has no element past its end.
    let leads_out = end.is_some_and(|end| self.entries.last().is_some_and(|(position, _)| *position >= end));
    // An entry beyond what the walk passed is untested, unless recovery tested it, and so is what the index lacks
    // where the walk can have missed a part of it, such as the second `SeekHead`.
    let tested = if whole {
      self.entries.len()
    } else {
      self.entries.partition_point(|(position, _)| *position < self.passed)
    };
    let spent = BOUNDED.map(|identifier| (identifier, self.spent(identifier)));
    let mut tested = self.entries.get(..tested).unwrap_or_default().iter();
    let is_right = tested.all(|(position, identifier)| {
      self.last_ahead_of(*position).is_some_and(|met| {
        let is_own = (met.position, met.identifier) == (*position, *identifier);
        is_own || (met.demand == Demand::Unkept && self.can_be_unkept(*position, *identifier, &spent))
      })
    });
    let mut needed = self.met.iter().filter(|met| met.demand == Demand::Needed);
    let has_all = !whole || self.is_cut || needed.all(|met| self.has(met.position, met.identifier));
    let result = self
      .first
      .filter(|_| self.is_wrong || leads_out || !is_right || !has_all);
    budget.free(std::mem::take(&mut self.entries));
    budget.free(std::mem::take(&mut self.met));
    result
  }

  /// Where the last element of `identifier`, one of those that are `BOUNDED`, stands that the segment can have. The
  /// index has to name each up to it but the first `SeekHead`, so it is the first of these.
  fn spent(&self, identifier: u32) -> Option<u64> {
    let mut needed = self.met.iter().filter(|met| met.demand == Demand::Needed);
    needed.find(|met| met.identifier == identifier).map(|met| met.position)
  }

  /// Whether an element of `identifier` can have been met at `position` that says nothing there, where the list had no
  /// room for it: one that no segment holds, the first `SeekHead`, or one more of those that are `BOUNDED`, behind the
  /// last that the segment can have, as `spent` says of each (the review of plan revision 311).
  fn can_be_unkept(&self, position: u64, identifier: u32, spent: &[(u32, Option<u64>)]) -> bool {
    let is_of_a_segment = find(identifier).is_some_and(|entry| entry.definition.parent == SEGMENT);
    let is_the_first = identifier == SEEK_HEAD && self.first == Some(position);
    let is_one_more = |(own, last): &(u32, Option<u64>)| *own == identifier && last.is_some_and(|last| last < position);
    !is_of_a_segment || is_the_first || spent.iter().any(is_one_more)
  }

  /// The last element that the enumeration met at `position` or ahead of it.
  fn last_ahead_of(&self, position: u64) -> Option<&Met> {
    let known = self.met.partition_point(|met| met.position <= position);
    let unkept = self.unkept.as_ref().filter(|unkept| unkept.position <= position);
    unkept.or_else(|| self.met.get(..known)?.last())
  }
}

/// What stands at an indexed position.
enum Found {
  /// An element with that header.
  Element(ElementHeader),
  /// An element whose ID was read and whose size is damaged or cut, so that nothing tells where it ends.
  Endless,
  /// Bytes that are no Element ID, or too few ahead of the declared end of the segment for one with a size, so that no
  /// element of it starts there.
  Nothing,
  /// An ID that ends past what the walk can read, which tells nothing but what it cannot be.
  Cut,
}

impl Walk {
  /// Reads the header at `position`, which costs a work unit however many entries name it, into `bytes`, of which it
  /// has `read` so many, also where it ends in an error.
  async fn indexed<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
    (position, end): (u64, u64),
    (bytes, read): (&mut [u8; LONGEST_HEADER], &mut usize),
  ) -> Result<Found, Stop> {
    self.position = position;
    budget.charge_work(1)?;
    loop {
      let known = bytes.get(..*read).unwrap_or_default();
      let endless = ElementHeader::begin(known).map(|_| Found::Endless);
      match ElementHeader::read(known) {
        Ok(header) => return Ok(Found::Element(header)),
        Err(HeaderStop::Damaged(_)) => return Ok(endless.unwrap_or(Found::Nothing)),
        Err(HeaderStop::Short(least)) => {
          let reaches = position.saturating_add(widen(least));
          let start = position.saturating_add(widen(*read));
          let result = match bytes.get_mut(*read..least).filter(|_| reaches <= end) {
            Some(rest) => self.read(source, budget, start, rest).await,
            None => Err(Stop::End),
          };
          match result {
            // An input that tells no length ends here as one that does. Too few bytes are left behind an ID that is cut
            // for another element.
            Err(Stop::End) => {
              let is_past_the_segment = self.segment_end.is_some_and(|end| reaches > end);
              let cut = if is_past_the_segment {
                Found::Nothing
              } else {
                Found::Cut
              };
              return Ok(endless.unwrap_or(cut));
            }
            result => result?,
          }
          *read = least;
        }
      }
    }
  }

  /// How far the element at `position` reaches at the least whose header starts with `bytes`: to its end, where it has
  /// one in the segment, and else through its header. No element of the top level starts ahead of that but this one.
  pub(super) fn reaches(&self, position: u64, bytes: &[u8]) -> u64 {
    let whole = ElementHeader::read(bytes).ok();
    let end = whole.and_then(|header| header.end(position));
    let end = end.filter(|end| self.segment_end.is_none_or(|segment| *end <= segment));
    let length = ElementHeader::begin(bytes).map_or(0, |(_, length)| length);
    end.unwrap_or_else(|| position.saturating_add(widen(length)))
  }

  /// Only try to rejoin the walk at a structure it needs. Never search arbitrary payload bytes for a signature.
  pub(super) async fn recover<Source: InternalSource>(
    &mut self,
    source: &mut Source,
    budget: &mut Budget,
  ) -> Result<Option<Element>, Stop> {
    self.index.order();
    let end = self
      .segment_end
      .unwrap_or(u64::MAX)
      .min(self.length.unwrap_or(u64::MAX));
    // Seek entries need not be in file order. Verify earlier headers first, including those
    // we will skip. A later target may be a coincidental match inside a block or other payload.
    let mut lower = self
      .index
      .recovered_end
      .unwrap_or_else(|| self.position.saturating_add(1));
    while let Some((position, places)) = self.index.next_position() {
      if position < lower || position >= end {
        continue;
      }
      let (mut bytes, mut read) = ([0; LONGEST_HEADER], 0);
      let place = (position, end);
      let found = self.indexed(source, budget, place, (&mut bytes, &mut read)).await;
      // What was read says what stands here, whatever kept the walk from the rest of the header, and the extent counts
      // even where the index names the wrong element.
      let known = bytes.get(..read).unwrap_or_default();
      let reaches = self.reaches(position, known);
      self
        .index
        .hold(places, reaches, |label| ElementHeader::can_start(label, known));
      let header = match found? {
        Found::Element(header) => header,
        Found::Endless => return Ok(None),
        Found::Nothing => {
          self.index.is_wrong = true;
          continue;
        }
        Found::Cut => continue,
      };
      // Never cross a document boundary. An unbounded or overrunning indexed payload gives no safe next position. One
      // that the input's end cuts is bounded all the same, as where the enumeration meets it, so that a source that
      // tells no length ahead gives what every other one does (the review of plan revision 312).
      let is_a_boundary = matches!(header.identifier, EBML_HEADER | SEGMENT);
      let fits = |reaches: &u64| self.segment_end.is_none_or(|end| *reaches <= end);
      let ends = header.end(position).filter(|reaches| fits(reaches) && !is_a_boundary);
      let Some(reaches) = ends else {
        return Ok(None);
      };
      lower = reaches;
      let missing = match header.identifier {
        TRACKS => !self.shortfalls.reached_inventory(),
        INFORMATION => !self.seen.information,
        CHAPTERS => !self.seen.chapters,
        ATTACHMENTS => !self.seen.attachments,
        TAGS => true,
        _ => false,
      };
      if missing
        && self.index.has(position, header.identifier)
        && let Step::Element(element) = self.navigator.resume_segment(position, &header, &bytes)
      {
        self.index.recovered_end = Some(reaches);
        return Ok(Some(element));
      }
    }
    Ok(None)
  }
}

#[cfg(test)]
mod tests {
  use super::{SEEK_HEAD, SEGMENT};
  use crate::containers::matroska::constants::BOUNDED;
  use crate::containers::matroska::schema::{Standing, children};

  /// The rules ask for the occurrence of an element alone, so no version of the document may take one away. The first
  /// one that the index has to name is the last that the segment can have.
  #[test]
  fn the_elements_that_can_say_nothing_are_those_beyond_a_bound() {
    let mut bounded = Vec::new();
    for definition in children(SEGMENT).map(|entry| entry.definition) {
      let name = definition.name;
      for version in 1..=5 {
        assert_ne!(definition.standing(Some(version)), Standing::Obsolete, "{name}");
      }
      if let Some(most) = definition.occurrence.most.filter(|_| !definition.is_recurring) {
        let ahead = u8::from(definition.identifier == SEEK_HEAD);
        assert_eq!(u64::from(most), u64::from(ahead) + 1, "{name}");
        bounded.push(definition.identifier);
      }
    }
    assert_eq!(bounded, BOUNDED);
  }
}
