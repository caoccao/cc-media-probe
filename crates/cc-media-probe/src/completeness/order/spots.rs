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

//! Where a reason more can stand that names a limit, which was counted (`super::stops`): another than each that is
//! given, since a cause is recorded once. It names no source, or one that was opened by then, or a stream, as far as
//! its part has one that is not given.
//!
//! What it says of a companion or of a header is held to what a kept reason of the same is, as the review of plan
//! revision 297 asked:
//!
//! - **A request has one ending** (`Taken`). One that the reason answers was not read, and no other limit answered it.
//! - **An answer** came behind the companions' first reason, ahead of the next request, of a failure and of what else
//!   ended lookup, and no limit refused another companion between the two (`Course::take_an_answer`).
//! - **A header loses its fields once,** to one limit.
//!
//! Of the requests that can serve and that no limit took, as many of each row are tried as there are limits left
//! (`crate::source::Rows`), since each of the others takes one at the most.
//!
//! A reason of the companions can name any stream, whatever the state of its header says: a second header of the stream
//! can have ended inside a companion where the first was read whole (`api.md` section 5.4; the review of plan revision
//! 298, which found such a report refused).

use std::collections::HashSet;

use super::course::{Course, Evidence};
use super::graph::Event;
use super::stops::Contest;
use crate::Limit;
use crate::completeness::Part;
use crate::completeness::constants::{AFTER_REQUEST_LIMITS, STORAGE_LIMITS};
use crate::source::{Reading, SourceEntry, SourceIdentifier};
use crate::utilities::widen;

/// Where a reason more of the paired part can stand that names the limit.
#[derive(Clone, Copy)]
pub(super) enum Spot {
  /// Anywhere behind the part's first one.
  Anywhere,
  /// Behind the request of a companion that was opened to be read.
  Behind(Event),
  /// Behind the reason that ended the header of that stream, whose fields the limit then refused.
  LossOf(usize, Event),
  /// Behind the request of that companion, which was then one of those that can have been opened.
  OfAnother(SourceIdentifier, Event),
  /// Between the request of that companion and the next, as an answer that nothing else tells.
  AnswerOf(SourceIdentifier, Event),
}

/// What the settled stops took of the requests and of the headers, by one reading of the sources.
#[derive(Clone, Default)]
pub(super) struct Taken {
  /// The companions that were opened to be read.
  read: HashSet<SourceIdentifier>,
  /// Those that were answered, and how many of these were opened for it.
  answered: HashSet<SourceIdentifier>,
  closed_again: usize,
  /// The streams whose header lost its fields.
  lost: HashSet<usize>,
}

impl Taken {
  /// Whether something was taken already that leaves nothing at that spot.
  fn has(&self, spot: &Spot) -> bool {
    match spot {
      Spot::Anywhere | Spot::Behind(_) => false,
      Spot::LossOf(stream, _) => self.lost.contains(stream),
      Spot::OfAnother(source, _) => self.answered.contains(source),
      Spot::AnswerOf(source, _) => self.answered.contains(source) || self.read.contains(source),
    }
  }

  /// Takes that `limit` stopped its part at that spot, where the `reading` allows it beside the others.
  fn take(&mut self, spot: Spot, limit: &Limit, reading: Option<&Reading>) -> bool {
    match spot {
      Spot::Anywhere | Spot::Behind(_) => return true,
      Spot::LossOf(stream, _) => return self.lost.insert(stream),
      Spot::OfAnother(source, _) => {
        self.read.insert(source);
      }
      Spot::AnswerOf(source, _) => {
        self.answered.insert(source);
        // The working memory answers one that was found and could not hold its identity.
        let was_found = usize::from(*limit == Limit::WorkingMemory);
        self.closed_again = self.closed_again.saturating_add(was_found);
      }
    }
    let left = reading.map_or(0, |reading| reading.left);
    let count = reading.map_or(0, |reading| {
      widen(reading.others.len()).saturating_add(reading.possible_declines)
    });
    let opened = widen(self.read.len().saturating_add(self.closed_again));
    let unopened = widen(self.answered.len().saturating_sub(self.closed_again));
    opened <= left && unopened.saturating_add(left) <= count
  }
}

/// The companions that the limit can have answered where nothing else tells what became of them, by an outcome of a
/// newer version, in the order of their requests.
fn untold(evidence: &Evidence<'_>, sources: &[SourceEntry], (limit, part): (&Limit, &Part)) -> Vec<SourceIdentifier> {
  let Some(reading) = evidence
    .reading
    .filter(|_| *part == Part::Companions && AFTER_REQUEST_LIMITS.contains(limit))
  else {
    return Vec::new();
  };
  let known: HashSet<&SourceIdentifier> = reading.known.iter().chain(&evidence.unread).collect();
  let open = sources.iter().filter(|entry| entry.can_have_given_none());
  let mut untold: Vec<SourceIdentifier> = open
    .map(SourceEntry::identifier)
    .filter(|source| !known.contains(source))
    .collect();
  untold.sort_unstable();
  untold
}

impl Course<'_> {
  /// Where a reason more of the pair's part can stand that names its limit.
  pub(super) fn another(&self, evidence: &Evidence<'_>, (limit, part): (&Limit, &Part)) -> Vec<Spot> {
    let (Some(sources), Some(streams)) = (evidence.sources, evidence.streams.as_ref()) else {
      return vec![Spot::Anywhere];
    };
    // What the given ones of the part name beside the limit, looked up in an index, so that no number of streams or of
    // sources makes the search slow.
    let given: HashSet<(Option<usize>, Option<SourceIdentifier>)> = self
      .given
      .iter()
      .map(|(_, reason)| *reason)
      .filter(|reason| reason.part() == part && reason.reason().exhausted_limit() == Some(limit))
      .map(|reason| (reason.stream(), reason.source_identifier()))
      .collect();
    let of_headers = *part == Part::Headers && streams.has_an_open_one;
    if !given.contains(&(None, None)) || of_headers {
      return vec![Spot::Anywhere];
    }
    if *part == Part::Headers {
      let lost = streams.lost_fields.iter().filter(|_| STORAGE_LIMITS.contains(limit));
      let own = lost.filter(|stream| !given.contains(&(Some(**stream), None)));
      return own
        .filter_map(|stream| Some(Spot::LossOf(*stream, *self.headers.get(stream)?)))
        .collect();
    }
    // Discovery names the streams of its reasons, but for the limit that refuses them, and the companions those of the
    // headers in them.
    let of_discovery = *part == Part::Discovery && *limit != Limit::Streams;
    if of_discovery && (0..streams.count).any(|stream| !given.contains(&(Some(stream), None))) {
      return vec![Spot::Anywhere];
    }
    let names_streams = of_discovery || *part == Part::Companions;
    let named = if names_streams { streams.count } else { 0 };
    let is_free = |source: &&SourceIdentifier| {
      let mut streams = std::iter::once(None).chain((0..named).map(Some));
      Some(**source) != evidence.unread && streams.any(|stream| !given.contains(&(stream, Some(**source))))
    };
    let (known, others) = evidence
      .reading
      .map_or((&[][..], &[][..]), |reading| (&reading.known, &reading.others));
    let known = known.iter().find(is_free);
    let known = known.and_then(|source| self.request(*source)).map(Spot::Behind);
    let answers = untold(evidence, sources, (limit, part)).into_iter();
    let answers = answers.filter_map(|source| Some(Spot::AnswerOf(source, self.request(source)?)));
    let others = others.iter().filter(is_free);
    let others = others.filter_map(|source| Some(Spot::OfAnother(*source, self.request(*source)?)));
    known.into_iter().chain(answers).chain(others).collect()
  }

  /// The spots of the contest that are worth trying as the events stand, beside what was `taken`, where `count` limits
  /// are left and `most` spots are tried. One that is held to nothing serves alone, and otherwise those that take
  /// nothing from the others come first, though a limit that is settled later can leave no room there.
  pub(super) fn spots_of(
    &self,
    contest: &Contest<'_>,
    evidence: &Evidence<'_>,
    taken: &Taken,
    (count, most): (usize, usize),
  ) -> Vec<Spot> {
    let is_late = self.graph.following(&contest.others);
    let is_ahead = self.graph.leading_to(&[contest.lead]);
    let is_open = |spot: &&Spot| match spot {
      Spot::Anywhere => true,
      Spot::Behind(event) | Spot::LossOf(_, event) | Spot::OfAnother(_, event) => !is_late.has(*event),
      Spot::AnswerOf(source, event) => {
        !is_late.has(*event) && !self.request_behind(*source).is_some_and(|next| is_ahead.has(next))
      }
    };
    let open: Vec<Spot> = contest
      .another
      .iter()
      .filter(|spot| !taken.has(spot))
      .filter(is_open)
      .copied()
      .collect();
    if let Some(free) = open.iter().find(|spot| matches!(spot, Spot::Anywhere)) {
      return vec![*free];
    }
    let (behind, open): (Vec<Spot>, Vec<Spot>) = open.into_iter().partition(|spot| matches!(spot, Spot::Behind(_)));
    let mut lost: Vec<(Event, Spot)> = Vec::new();
    let (mut answers, mut others) = (Vec::new(), Vec::new());
    for spot in open {
      match spot {
        Spot::AnswerOf(source, _) => answers.push((source, spot)),
        Spot::OfAnother(source, _) => others.push((source, spot)),
        Spot::LossOf(_, event) => lost.push((event, spot)),
        Spot::Anywhere | Spot::Behind(_) => {}
      }
    }
    let first = |all: Vec<(SourceIdentifier, Spot)>| match evidence.rows {
      Some(rows) => rows.first_of_each(all, |(source, _)| *source, count),
      None => all,
    };
    let of_a_request = first(answers).into_iter().chain(first(others)).map(|(_, spot)| spot);
    let first_lost = self.first_of(lost.iter().map(|(event, _)| *event), &is_late, (count, most));
    let lost = lost.into_iter().filter(|(event, _)| first_lost.contains(event));
    let lost = lost.map(|(_, spot)| spot);
    behind.into_iter().chain(lost).chain(of_a_request).collect()
  }

  /// Takes one more reason of the contest's part at that spot, where `taken` allows it.
  pub(super) fn take_a_spot(
    &mut self,
    (contest, spot): (&Contest<'_>, Spot),
    evidence: &Evidence<'_>,
    taken: &mut Taken,
  ) -> bool {
    if !taken.take(spot, contest.pair.0, evidence.reading) {
      return false;
    }
    match spot {
      Spot::Anywhere => {}
      Spot::Behind(event) | Spot::LossOf(_, event) | Spot::OfAnother(_, event) => {
        self.graph.place(event, contest.stop);
      }
      Spot::AnswerOf(source, _) => self.take_an_answer(source, contest.stop),
    }
    true
  }

  /// Gives back what was taken at that spot, but for what the graph took of it.
  pub(super) fn give_back_a_spot(&mut self, spot: Spot) {
    if let Spot::AnswerOf(source, _) = spot {
      self.give_back_an_answer(source);
    }
  }
}
