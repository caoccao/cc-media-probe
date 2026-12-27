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

//! Which reason each limit stopped its part by first (`super::stops`), settled for one limit after another.
//!
//! What one limit takes, a request or the loss of a header, no other can have, and where it stands leaves the others
//! less room, as the review of plan revision 297 asked, which read one header that had lost its fields to two limits.
//! And how many reasons more a result needs depends on all of the choices together. So each choice is tried with each
//! of the others, those first that need no reason more, until a course comes out whose reasons the result counts, since
//! the first one that comes out can need more of them than another.
//!
//! Of the reasons that can be the one, those are left out for which another stands in: one that came ahead of it, or
//! one behind the same events. Whatever comes of the later one, comes of the other too.

use super::course::{Course, Evidence};
use super::graph::{Event, Reached};
use super::spots::{Spot, Taken};
use super::stops::{Contest, OfAHeader};
use super::tries::Tries;
use crate::Limit;
use crate::completeness::Part;
use crate::source::SourceIdentifier;

/// The reasons that a course needs and that were counted, beside those that the result gives or states.
#[derive(Clone, Debug, Default)]
pub(crate) struct Counted<'result> {
  /// The pairs of the record whose limit had stopped its part by one reason more than those.
  pub(crate) ahead: Vec<(&'result Limit, &'result Part)>,
  /// How many reasons of headers said that a limit had refused their companion, where the streams are not known.
  pub(crate) headers: u64,
}

/// What the search for a course is held to.
pub(super) struct Search<'search, 'result> {
  pub(super) evidence: &'search Evidence<'result>,
  /// How much more is tried.
  pub(super) tries: &'search mut Tries,
  /// Whether the result counts as many reasons as a course needs.
  pub(super) is_enough: &'search mut dyn FnMut(&Counted<'result>) -> bool,
}

/// The reason by which a limit can have stopped its part first.
#[derive(Clone, Copy)]
enum Choice {
  /// That one, which is given or stated.
  Told(Event),
  /// The one that is counted already, since none that is given or stated names the limit.
  Counted,
  /// One more at that spot.
  More(Spot),
  /// One more of a header whose companion has a reason that is given or stated, behind its request, if any.
  OfAHeader(OfAHeader, Option<Event>),
  /// One more of a header and one of its companion, which the limit refused, or which it stopped once it was requested
  /// at that event, among the others as that source.
  OfAnother(OfAHeader, Option<(SourceIdentifier, Event)>),
}

impl<'result> Course<'result> {
  /// Whether each limit can have stopped its part first by a reason so that the search is satisfied.
  pub(super) fn settle_stops(&mut self, mut search: Search<'_, 'result>) -> bool {
    let contests = std::mem::take(&mut self.contests);
    // Those that a header leaves open come last, and where none can have said so ahead, nothing is open.
    let (open, mut contests): (Vec<_>, Vec<_>) = contests
      .into_iter()
      .partition(|contest| contest.headers().next().is_some());
    for contest in &open {
      let is_late = self.graph.following(&contest.others);
      if contest.headers().all(|event| is_late.has(event)) {
        self.place_stop(contest);
      }
    }
    contests.extend(open);
    self.settle(&contests, (&Taken::default(), &Counted::default()), &mut search)
  }

  /// Settles the `contests` one after another beside what was `taken` and `counted`, each as long as the others do not
  /// come out. They are no more than the limits that this version knows, so this goes no deeper than that.
  fn settle(
    &mut self,
    contests: &[Contest<'result>],
    (taken, counted): (&Taken, &Counted<'result>),
    search: &mut Search<'_, 'result>,
  ) -> bool {
    let Some((contest, left)) = contests.split_first() else {
      return self.can_have_come_so() && (search.is_enough)(counted);
    };
    let start = self.graph.mark();
    let choices = self.choices(contest, taken, contests.len(), search);
    for (place, choice) in choices.into_iter().enumerate() {
      if place > 0 && !search.tries.take() {
        return true;
      }
      let (mut taken, mut counted) = (taken.clone(), counted.clone());
      if self.take(contest, choice, (&mut taken, &mut counted), search.evidence) {
        if self.settle(left, (&taken, &counted), search) {
          return true;
        }
        match choice {
          Choice::More(spot) => self.give_back_a_spot(spot),
          Choice::OfAnother(_, Some((source, _))) => self.give_back_another(source),
          _ => {}
        }
      }
      self.graph.back_to(start);
    }
    false
  }

  /// The choices for that contest as the events stand, where `count` limits are left with it. One that nothing more is
  /// taken for and that no reason more is counted for serves alone.
  fn choices(
    &self,
    contest: &Contest<'result>,
    taken: &Taken,
    count: usize,
    search: &Search<'_, 'result>,
  ) -> Vec<Choice> {
    let is_late = self.graph.following(&contest.others);
    let is_led = !is_late.has(contest.lead);
    let most = search.tries.count().saturating_add(1);
    let own = self.first_of(contest.own.iter().copied(), &is_late, (1, most));
    let of_a_header = self.first_of(contest.of_a_header.iter().copied(), &is_late, (1, most));
    let is_told = |event: &&Event| {
      let behind = self.graph.following(&[**event]);
      contest.others.iter().all(|other| behind.has(*other))
    };
    if let Some(event) = own.iter().chain(&of_a_header).find(is_told) {
      return vec![Choice::Told(*event)];
    }
    let is_counted = (contest.own.is_empty() && is_led).then_some(Choice::Counted);
    // Nothing of the part came ahead of its first reason.
    let has_more = is_led && !contest.own.is_empty() && !own.contains(&contest.lead);
    let spots = if has_more {
      self.spots_of(contest, search.evidence, taken, (count, most))
    } else {
      Vec::new()
    };
    let another = contest.of_another_header.filter(|another| !is_late.has(another.header));
    let of_another = another
      .into_iter()
      .flat_map(|another| self.of_another(another, contest, &is_late));
    let told = own.into_iter().map(Choice::Told).chain(is_counted);
    told
      .chain(of_a_header.into_iter().map(Choice::Told))
      .chain(spots.into_iter().map(Choice::More))
      .chain(of_another)
      .collect()
  }

  /// The choices for one more reason of a header whose companion the limit of the contest stopped, where what is late
  /// for it is known.
  fn of_another(&self, another: OfAHeader, contest: &Contest<'result>, is_late: &Reached) -> Vec<Choice> {
    if another.is_refused {
      return vec![Choice::OfAHeader(another, None)];
    }
    let of_one_told = another
      .answered
      .map(|request| Choice::OfAHeader(another, Some(request)));
    let of_one_more = match another.made {
      None => vec![Choice::OfAnother(another, None)],
      Some(made) => {
        // Its answer stands behind the companions' first reason and ahead of the next request.
        let is_ahead = self.graph.leading_to(&[contest.lead]);
        let can_be = |source: &SourceIdentifier| {
          let has_room = !self.request_behind(*source).is_some_and(|next| is_ahead.has(next));
          has_room && !self.last_before(*source).iter().any(|last| is_late.has(*last))
        };
        let places = self.places_of_another().into_iter().filter(can_be);
        places
          .map(|source| Choice::OfAnother(another, Some((source, made))))
          .collect()
      }
    };
    of_one_told.into_iter().chain(of_one_more).collect()
  }

  /// Those of the `events` that are not late and for which no `count` of the others stand in, `most` of them at the
  /// most: one that came ahead does, and one that came behind the same events.
  pub(super) fn first_of(
    &self,
    events: impl Iterator<Item = Event>,
    is_late: &Reached,
    (count, most): (usize, usize),
  ) -> Vec<Event> {
    let mut found: Vec<(Event, Reached)> = Vec::new();
    for event in events.filter(|event| !is_late.has(*event)) {
      if found.len() == most {
        break;
      }
      let stands_in = |(first, behind): &&(Event, Reached)| {
        behind.has(event) || self.graph.right_before(*first) == self.graph.right_before(event)
      };
      if found.iter().filter(stands_in).count() < count {
        found.push((event, self.graph.following(&[event])));
      }
    }
    found.into_iter().map(|(event, _)| event).collect()
  }

  /// Takes that the limit of the contest stopped its part first by that choice, where what was `taken` allows it, and
  /// counts the reasons more that it needs.
  fn take(
    &mut self,
    contest: &Contest<'result>,
    choice: Choice,
    (taken, counted): (&mut Taken, &mut Counted<'result>),
    evidence: &Evidence<'result>,
  ) -> bool {
    match choice {
      Choice::Told(event) => self.place_ahead(event, &contest.others),
      Choice::Counted => self.place_stop(contest),
      Choice::More(spot) => {
        self.place_stop(contest);
        counted.ahead.push(contest.pair);
        return self.take_a_spot((contest, spot), evidence, taken);
      }
      Choice::OfAHeader(another, request) => {
        self.place_ahead(another.header, &contest.others);
        if let Some(request) = request {
          self.graph.place(request, another.header);
        }
        counted.headers = counted.headers.saturating_add(1);
      }
      Choice::OfAnother(another, request) => {
        self.place_ahead(another.header, &contest.others);
        if let Some((source, made)) = request {
          self.add_another(source, made, another.own);
          self.graph.place(made, another.header);
          // That request gave no companion. A header in an unnamed companion may now need a later opening.
          self.add_headers_of_the_companions(evidence);
        }
        self.place_ahead_of_the_ends(another.own);
        counted.headers = counted.headers.saturating_add(1);
        counted.ahead.push(contest.pair);
      }
    }
    true
  }
}
