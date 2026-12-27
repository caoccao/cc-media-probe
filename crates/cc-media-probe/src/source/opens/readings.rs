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

//! `Openings`, which companions can have been opened beside what a result says of them, and `Reading`, one way of it.
//!
//! The review of plan revision 289 read reports in which each of the needs of `Told` held alone, and not beside the
//! count: a search in a companion that failed beside no source opened, an alias of a companion that no count had, and a
//! request that gave no companion after the last source that the limit allowed. So one count answers them all. One
//! source that can have been opened answers two needs where it can, and otherwise each takes one of the count.
//!
//! What the result leaves open is tried in turn, each way made when it is asked for: whether the companion that failed
//! did so at its opening, which source gave the bytes of an alias, and which companion a header was searched for in. A
//! header was searched for in a companion before its search ended, so one that is known to have been opened serves it
//! better than any behind that one, and another can only where it stands ahead. Of those the first is no better than
//! the others, since the order of everything can need it for something else. But of a row that nothing tells apart
//! (`crate::source::Rows`) as many are tried as there are needs.
//!
//! What the counts rule out is not tried at all: more companions opened than the usage has left, and more bytes given
//! than it counts, whichever companions were opened. The review of plan revision 300 read a report of no source opened
//! whose header was partly read, since there were more pairs of companions than are tried, each of them impossible.

use std::collections::{HashMap, HashSet};

use super::bytes::{Bytes, Given};
use super::count::{known_opens, last_requested};
use super::told::{LastRequest, Need, Told};
use crate::completeness::{Course, Evidence, Tries};
use crate::model::Usage;
use crate::source::{Rows, SourceEntry, SourceIdentifier};
use crate::utilities::widen;

/// Whether the sources that `usage` counts as opened, and the bytes that it counts, can be those that a result needs by
/// what it `told`: each source that it says was opened, the last one requested, where a limit that ended lookup needs
/// it, and one that a header was searched for in, which gave a byte where a part of the header was read.
///
/// The limit of the sources opened refuses a companion once as many were opened as it allows, and allows each request
/// before only while fewer were (`api.md` section 13). So the last request opened the source that reached it, and a
/// probe that requested none has a limit of 0. The limit of the requests refuses one once as many were made, so the
/// last of them was answered, and one that failed then was opened.
///
/// A header can have been searched for in whatever can have been read, which a limit of a newer version can have
/// stopped at any time (the review of plan revision 293, which found such a companion refused as a header's alone).
pub(crate) fn opens_explain(sources: &[SourceEntry], usage: &Usage, told: &Told) -> bool {
  Openings::of(sources, usage, told, None).is_some_and(|openings| {
    let mut readings = openings.readings();
    readings.next().is_some() || readings.is_cut()
  })
}

/// The companions that can have been read, by one way in which the count of the sources opened and what a result told
/// can stand together.
#[derive(Clone, Debug, Default)]
pub(crate) struct Reading {
  /// The first companion that a header can have been searched for in.
  pub(crate) searched: Option<SourceIdentifier>,
  /// The first that can have given a part of one.
  pub(crate) parted: Option<SourceIdentifier>,
  /// Those that were opened to be read, in the order of the requests.
  pub(crate) known: Vec<SourceIdentifier>,
  /// The others that can have been.
  pub(crate) others: Vec<SourceIdentifier>,
  /// How many more openings the usage counts.
  pub(crate) left: u64,
  /// How many of those openings could be declines of a newer outcome, unavailable to read in either case.
  pub(crate) possible_declines: u64,
  /// The one that failed at its opening, so that nothing of it was read.
  pub(crate) unread: Option<SourceIdentifier>,
}

/// What a table, a usage and what is told beside them say of the companions that were opened.
pub(crate) struct Openings<'table> {
  bytes: Bytes<'table>,
  /// The companions that can have been read, in the order of the requests.
  readable: Vec<&'table SourceEntry>,
  /// Those that were opened for certain, and how many more the usage counts.
  known: HashSet<SourceIdentifier>,
  left: u64,
  possible_declines: u64,
  /// The one that failed, where it can have at its opening, and whether it did not.
  failed: Option<SourceIdentifier>,
  failed_later: bool,
  /// What is needed of a companion.
  need: Need,
  /// Those that can have been opened for an alias (`Bytes::that_can_serve`).
  serving: Vec<SourceIdentifier>,
  /// Which of the requests nothing tells apart, and how many of each row can be needed.
  rows: Option<(&'table Rows, usize)>,
}

impl<'table> Openings<'table> {
  /// Those of `sources` beside `usage` and what is `told`, or nothing where these contradict each other.
  pub(crate) fn of(
    sources: &'table [SourceEntry],
    usage: &Usage,
    told: &Told,
    rows: Option<(&'table Rows, usize)>,
  ) -> Option<Openings<'table>> {
    let companions = || sources.iter().filter(|entry| entry.was_requested());
    let bytes = Bytes::of(sources, usage.bytes_read(), &told.read)?;
    if !sources.iter().all(|entry| told.fits(entry)) {
      return None;
    }
    let mut known = known_opens(sources);
    let last = last_requested(sources);
    let is_ahead = |entry: &SourceEntry| Some(entry.identifier()) < last.map(SourceEntry::identifier);
    let failed_later = |entry: &SourceEntry| told.has_failed(entry) && (is_ahead(entry) || told.failed_later);
    known.extend(
      companions()
        .filter(|entry| told.opened.contains(&entry.identifier()) || failed_later(entry))
        .map(SourceEntry::identifier),
    );
    known.extend(bytes.giving());
    let needs_an_open = |last: &&SourceEntry| match told.last {
      LastRequest::Any => false,
      LastRequest::Answered => told.has_failed(last),
      LastRequest::Opened => true,
    };
    if let Some(last) = last.filter(needs_an_open) {
      known.insert(last.identifier());
    }
    let entries: HashMap<SourceIdentifier, &SourceEntry> =
      companions().map(|entry| (entry.identifier(), entry)).collect();
    let can_have = |source: &SourceIdentifier| entries.get(source).is_some_and(|entry| entry.can_have_opened());
    if !known.iter().all(can_have) {
      return None;
    }
    let left = usage.sources_opened().checked_sub(widen(known.len()))?;
    // A newer outcome with a known decline can account for an opening without ever serving a header.
    // If the last request had to open its source, that opening is already in the known count.
    let possible_declines = companions()
      .filter(|entry| entry.can_have_opened() && !entry.can_have_been_read() && !known.contains(&entry.identifier()))
      .count();
    let failed = companions()
      .find(|entry| told.has_failed(entry))
      .map(SourceEntry::identifier);
    let mut readable: Vec<&SourceEntry> = companions().filter(|entry| entry.can_have_been_read()).collect();
    readable.sort_unstable_by_key(|entry| entry.identifier());
    if told.need == Need::Part && !readable.iter().any(|entry| bytes.can_have_been_read(entry)) {
      return None;
    }
    let mut serving = bytes.that_can_serve(told.need == Need::Part);
    serving.retain(|source| !known.contains(source));
    // Those that serve the most aliases come first, so where the bytes are too few beside them, they always are.
    let most = usize::try_from(left).unwrap_or(usize::MAX);
    let opened = known.iter().chain(serving.iter().take(most)).copied().collect();
    bytes.given(&opened)?;
    Some(Openings {
      failed: failed.filter(|failed| !known.contains(failed)),
      failed_later: told.failed_later,
      need: told.need,
      bytes,
      readable,
      known,
      left,
      possible_declines: widen(possible_declines),
      serving,
      rows,
    })
  }

  /// What was read where the headers were searched for in the first companions that can have served them, whether or
  /// not both can have been opened. The requests are made in their order, so that where these come too late for
  /// something, all the others do: what contradicts this contradicts every reading, however many there are. The check
  /// of revision 301 asked for it, with more requests than the review of revision 300 had, which read a header that had
  /// ended at the first of them.
  fn earliest(&self) -> Reading {
    let first = |serves: &dyn Fn(&SourceEntry) -> bool| {
      let mut readable = self.readable.iter();
      readable.find(|entry| serves(entry)).map(|entry| entry.identifier())
    };
    Reading {
      searched: first(&|_| true).filter(|_| self.need >= Need::Searched),
      parted: first(&|entry| self.bytes.can_have_been_read(entry)).filter(|_| self.need == Need::Part),
      ..Reading::default()
    }
  }

  /// Whether the events of the `evidence` can have come in some order by the `earliest` reading.
  pub(crate) fn can_be_in_order(&self, evidence: &Evidence<'_>) -> bool {
    let earliest = self.earliest();
    let mut evidence = evidence.clone();
    evidence.reading = Some(&earliest);
    Course::can_be(&evidence)
  }

  /// Every way in which these can have been opened, each made when it is asked for.
  pub(crate) fn readings(&self) -> Readings<'_> {
    let at_its_opening = self.failed.filter(|_| !self.failed_later).map(Some);
    let steps = std::iter::once(None)
      .chain(at_its_opening)
      .flat_map(move |unread| self.readings_beside(unread));
    Readings {
      steps: Box::new(steps),
      tries: Tries::of(self.readable.len().saturating_add(1)),
      is_cut: false,
    }
  }

  /// Those where the companion that failed did so at its opening, `unread`, or later. A step that comes to none gives
  /// nothing.
  fn readings_beside(&self, unread: Option<SourceIdentifier>) -> impl Iterator<Item = Option<Reading>> {
    let later = self.failed.filter(|_| unread.is_none());
    let left = self.left.checked_sub(u64::from(later.is_some()));
    let most = left.map(|left| usize::try_from(left).unwrap_or(usize::MAX));
    let sets = most.into_iter().flat_map(|most| Sets::of(&self.serving, most));
    sets.flat_map(move |serving| {
      let mut known = self.known.clone();
      known.extend(later.iter().chain(&serving));
      let left = left.unwrap_or_default().saturating_sub(widen(serving.len()));
      let served = self
        .bytes
        .given(&known)
        .map(|given| self.served(&given, &known, (left, unread)));
      let steps = served.as_ref().map_or(1, Served::count);
      (0..steps).map(move |number| served.as_ref()?.reading(number, self.possible_declines))
    })
  }

  /// What the headers can have been searched for in, where the `known` companions were opened and `left` others.
  fn served(
    &self,
    given: &Given<'_>,
    known: &HashSet<SourceIdentifier>,
    (left, unread): (u64, Option<SourceIdentifier>),
  ) -> Served {
    let readable = self
      .readable
      .iter()
      .filter(|entry| Some(entry.identifier()) != unread)
      .map(|entry| (entry.identifier(), given.can_have_given(entry)));
    let (known, others): (Vec<Companion>, Vec<Companion>) = readable.partition(|(source, _)| known.contains(source));
    let ahead = |first: Option<SourceIdentifier>, serves: &dyn Fn(bool) -> bool| -> Vec<SourceIdentifier> {
      let own = others.iter().filter(|(_, gives)| serves(*gives));
      let own = own.map(|(source, _)| *source);
      let own = own.filter(|source| first.is_none_or(|first| *source < first));
      match self.rows {
        Some((rows, count)) => rows.first_of_each(own, |source| *source, count),
        None => own.collect(),
      }
    };
    // Where a part is needed too, one that can have given it serves both, so the search alone needs only the others.
    let needs_a_part = self.need == Need::Part;
    let searched = if self.need >= Need::Searched {
      ahead(first_of(&known), &|gives| !(needs_a_part && gives))
    } else {
      Vec::new()
    };
    let parted = if needs_a_part {
      ahead(first_giving(&known), &|gives| gives)
    } else {
      Vec::new()
    };
    // Without one that is known to have given a byte, the search alone leaves the part without a companion.
    let is_enough = !needs_a_part || first_giving(&known).is_some();
    let alone = parted.iter().chain(searched.iter().filter(|_| is_enough));
    Served {
      need: self.need,
      alone: alone.copied().collect(),
      known,
      others,
      searched,
      parted,
      left,
      unread,
    }
  }
}

/// A companion that can have been read, with whether it can have given a part of a header.
type Companion = (SourceIdentifier, bool);

/// The first of them.
fn first_of(all: &[Companion]) -> Option<SourceIdentifier> {
  all.first().map(|(source, _)| *source)
}

/// The first of them that can have given a part of a header.
fn first_giving(all: &[Companion]) -> Option<SourceIdentifier> {
  all.iter().find(|(_, gives)| *gives).map(|(source, _)| *source)
}

/// Which companions the headers can have been searched for in, beside those that were opened.
struct Served {
  need: Need,
  known: Vec<Companion>,
  others: Vec<Companion>,
  /// Those of the others one of which can have been opened for all that the headers need.
  alone: Vec<SourceIdentifier>,
  /// Those that can have been for the search of a header, and for a part of one.
  searched: Vec<SourceIdentifier>,
  parted: Vec<SourceIdentifier>,
  /// How many of the others were opened.
  left: u64,
  unread: Option<SourceIdentifier>,
}

impl Served {
  /// How many ways there are to open none of the others for the headers, one, or one for the search and one for a part,
  /// as far as so many are left.
  fn count(&self) -> usize {
    let pairs = self.searched.len().saturating_mul(self.parted.len());
    let of_the_others = match self.left {
      0 => 0,
      1 => self.alone.len(),
      _ => self.alone.len().saturating_add(pairs),
    };
    of_the_others.saturating_add(1)
  }

  /// Those that are opened by the way of that `number`, the first by which none is.
  fn taken(&self, number: usize) -> HashSet<SourceIdentifier> {
    let Some(place) = number.checked_sub(1) else {
      return HashSet::new();
    };
    if let Some(one) = self.alone.get(place) {
      return HashSet::from([*one]);
    }
    let (pair, width) = (place.saturating_sub(self.alone.len()), self.parted.len());
    let searched = pair.checked_div(width).and_then(|place| self.searched.get(place));
    let parted = pair.checked_rem(width).and_then(|place| self.parted.get(place));
    searched.into_iter().chain(parted).copied().collect()
  }

  /// What was read by the way of that `number`, or nothing where a header is left without a companion.
  fn reading(&self, number: usize, possible_declines: u64) -> Option<Reading> {
    let taken = self.taken(number);
    let left = self.left.checked_sub(widen(taken.len()))?;
    let (more, rest): (Vec<Companion>, Vec<Companion>) =
      self.others.iter().partition(|(source, _)| taken.contains(source));
    let mut read = [self.known.as_slice(), &more].concat();
    read.sort_unstable();
    let reading = Reading {
      searched: first_of(&read),
      parted: first_giving(&read),
      known: read.into_iter().map(|(source, _)| source).collect(),
      others: rest.into_iter().map(|(source, _)| source).collect(),
      left,
      possible_declines,
      unread: self.unread,
    };
    let is_met = match self.need {
      Need::Nothing => true,
      Need::Searched => reading.searched.is_some(),
      Need::Part => reading.parted.is_some(),
    };
    is_met.then_some(reading)
  }
}

/// The walk over the readings.
pub(crate) struct Readings<'openings> {
  steps: Box<dyn Iterator<Item = Option<Reading>> + 'openings>,
  /// How many more steps are made that come to none.
  tries: Tries,
  is_cut: bool,
}

impl Readings<'_> {
  /// Whether the walk ended ahead of the last one.
  pub(crate) fn is_cut(&self) -> bool {
    self.is_cut
  }
}

impl Iterator for Readings<'_> {
  type Item = Reading;

  fn next(&mut self) -> Option<Reading> {
    while !self.is_cut {
      let step = self.steps.next()?;
      if step.is_some() {
        return step;
      }
      self.is_cut = !self.tries.take();
    }
    None
  }
}

/// The sets of some sources, the smaller ones first, and of one size those of the first ones.
struct Sets<'all> {
  all: &'all [SourceIdentifier],
  /// The places of the next set, or nothing behind the last one.
  next: Option<Vec<usize>>,
  most: usize,
}

impl<'all> Sets<'all> {
  /// Those of `all` that have `most` of them at the most.
  fn of(all: &'all [SourceIdentifier], most: usize) -> Sets<'all> {
    Sets {
      all,
      next: Some(Vec::new()),
      most: most.min(all.len()),
    }
  }

  /// The places of the set behind that one: the last place that can move does, with those behind it at its heels, or
  /// the first set of one more.
  fn behind(&self, places: &[usize]) -> Option<Vec<usize>> {
    let size = places.len();
    let can_move = |at: &usize| {
      let behind = size.saturating_sub(*at);
      places
        .get(*at)
        .is_some_and(|place| place.saturating_add(behind) < self.all.len())
    };
    if let Some(at) = (0..size).rev().find(can_move) {
      let (still, moved) = places.split_at_checked(at)?;
      let first = moved.first()?.saturating_add(1);
      return Some(still.iter().copied().chain((first..).take(moved.len())).collect());
    }
    (size < self.most).then(|| (0..=size).collect())
  }
}

impl Iterator for Sets<'_> {
  type Item = Vec<SourceIdentifier>;

  fn next(&mut self) -> Option<Vec<SourceIdentifier>> {
    let places = self.next.take()?;
    self.next = self.behind(&places);
    Some(
      places
        .iter()
        .filter_map(|place| self.all.get(*place).copied())
        .collect(),
    )
  }
}
