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

//! `Course`, what one sequence of steps gives that the checks of `api.md` section 13 allow under some limits:
//! `courses`, every one of a few steps, and `walk`, one of more steps taken by chance.

use std::collections::{BTreeMap, HashSet};

use super::steps::{Step, steps};
use super::terms::{Cause, HEADERS, Header, Input, LATER_LIMIT, LIMITS, Search, place_of, reason_of};

/// The most requests and sources opened that a limit allows in a short course, more than any has, and in one that is
/// taken by chance.
const MOST: usize = 5;
const MOST_BY_CHANCE: usize = 15;
/// How many requests the steps of a course can speak of.
const PLACES: usize = 3;

/// What a course gave.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct Course {
  /// The outcome of each request.
  pub(super) entries: Vec<&'static str>,
  /// What became of the probed file.
  pub(super) input: Input,
  /// How many sources were opened.
  pub(super) opens: usize,
  /// The state of each stream's header, where it fell short.
  pub(super) headers: [Option<Header>; 2],
  /// Each cause once, in the order recorded.
  pub(super) recorded: Vec<Cause>,
  /// Whether a companion had no name.
  pub(super) is_nameless: bool,
  /// Whether a limit refused one that no later request can have asked for.
  pub(super) refused_for_good: bool,
  /// Whether the reference of a companion was left out.
  pub(super) omits_a_companion: bool,
}

/// A course on its way, with what tells which steps can follow.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Way {
  course: Course,
  /// Which companions were opened to be read.
  opened: Vec<bool>,
  /// The numbers of requests and of sources opened that the limits can allow.
  limits: Vec<(usize, usize)>,
  /// Whether a source failed, after which nothing is requested or refused.
  is_over: bool,
  /// Whether the reference of the next companion was left out, so that it is requested.
  is_awaited: bool,
}

impl Way {
  /// The start of a course whose limits allow at most as many requests and sources opened.
  fn new(most: usize) -> Way {
    Way {
      course: Course::default(),
      opened: Vec::new(),
      limits: (0..=most)
        .flat_map(|requests| (0..=most).map(move |opens| (requests, opens)))
        .collect(),
      is_over: false,
      is_awaited: false,
    }
  }

  /// The course, with the request of the companion whose reference was left out last.
  fn whole(self) -> Course {
    if self.is_awaited {
      return self.after(Step::Requested("opened")).unwrap().course;
    }
    self.course
  }

  /// Holds the limits to those that allow as many requests and sources opened as `allows` says of each pair, and says
  /// whether some do.
  fn limit(&mut self, allows: impl Fn(usize, usize) -> bool) -> bool {
    self.limits.retain(|(requests, opens)| allows(*requests, *opens));
    !self.limits.is_empty()
  }

  /// Records the cause, once.
  fn record(&mut self, cause: Cause) {
    if !self.course.recorded.contains(&cause) {
      self.course.recorded.push(cause);
    }
  }

  /// Records the cause of the header of the next stream without one, if there is one.
  fn record_header(&mut self, source: Option<usize>, header: Header) -> Option<()> {
    let next = self.course.headers.iter().position(Option::is_none)?;
    let is_unread = header.kind.starts_with("companion");
    let has_begun = self.opened.contains(&true);
    if is_unread && header.search != Search::None && !has_begun {
      return None;
    }
    self.course.headers[next] = Some(header);
    self.record((HEADERS[next], source, header.kind, header.limit));
    Some(())
  }

  /// Ends the search for the header of the next stream as the step says, where it can.
  fn end_a_header(&mut self, step: Step) -> Option<()> {
    match step {
      Step::Header(place, limit, search) => {
        if !place.is_none_or(|place| self.is_open(place)) {
          return None;
        }
        let kind = limit.map_or("truncated_input", |_| "limit_exhausted");
        self.record_header(
          place.map(|place| place.saturating_add(1)),
          Header { kind, limit, search },
        )
      }
      Step::HeaderRefused(limit, search) => {
        let refusal = ("companions", None, "companion_limited", Some(limit));
        if !self.course.recorded.contains(&refusal) {
          return None;
        }
        let limit = Some(limit);
        self.record_header(
          None,
          Header {
            kind: "companion_limited",
            limit,
            search,
          },
        )
      }
      Step::HeaderUnanswered(place, search) => {
        let outcome = self.course.entries.get(place)?;
        if ["opened", "failed"].contains(outcome) {
          return None;
        }
        let (kind, limit) = reason_of(outcome);
        self.record_header(Some(place.saturating_add(1)), Header { kind, limit, search })
      }
      Step::HeaderLost(limit) => {
        let last = self.course.headers.iter().rposition(Option::is_some)?;
        let own = self.course.headers[last]?;
        let recorded = self.course.recorded.iter().filter(|cause| cause.0 == HEADERS[last]);
        if recorded.count() > 1 || !own.can_lose_its_fields_to(limit) {
          return None;
        }
        self.record((HEADERS[last], None, "limit_exhausted", Some(limit)));
        Some(())
      }
      _ => None,
    }
  }

  /// Does in the companion of a request what the step says, where it can.
  fn go_on_in_a_companion(&mut self, step: Step) -> Option<()> {
    match step {
      Step::Cut(part, place, limit) => {
        if !self.is_open(place) {
          return None;
        }
        let kind = limit.map_or("truncated_input", |_| "limit_exhausted");
        self.record((part, Some(place.saturating_add(1)), kind, limit));
      }
      Step::Limited(place) => {
        if !self.is_open(place) || self.course.entries[place] != "opened" {
          return None;
        }
        self.course.entries[place] = LATER_LIMIT;
        self.record((
          "companions",
          Some(place.saturating_add(1)),
          "companion_limited",
          Some(LATER_LIMIT),
        ));
      }
      Step::Unknown(part, place, kind) => {
        self.course.entries.get(place)?;
        self.record((part, Some(place.saturating_add(1)), kind, None));
      }
      Step::Failed(place, told) => {
        if self.is_over || !self.is_open(place) || self.course.entries[place] != "opened" {
          return None;
        }
        self.course.entries[place] = "failed";
        self.is_over = true;
        if let Some(part) = told {
          self.record((part, Some(place.saturating_add(1)), "source_failed", None));
        }
      }
      _ => return None,
    }
    Some(())
  }

  /// Whether the companion of the request at `place` was opened to be read.
  fn is_open(&self, place: usize) -> bool {
    self.opened.get(place) == Some(&true)
  }

  /// The way after the step, where it can be taken.
  fn after(&self, step: Step) -> Option<Way> {
    let mut way = self.clone();
    let (requests, opens) = (way.course.entries.len(), way.course.opens);
    let is_requested = matches!(step, Step::Requested(_));
    let is_of_lookup = is_requested || matches!(step, Step::Refused(_));
    if (way.is_awaited && !is_requested) || (way.is_over && is_of_lookup) {
      return None;
    }
    way.is_awaited = false;
    let had_room = |most_requests: usize, most_opens: usize| requests < most_requests && opens < most_opens;
    match step {
      Step::Nameless => {
        way.course.is_nameless = true;
        way.record(("companions", None, "companion_name_unavailable", None));
      }
      Step::Refused(limit) => {
        let fits = match limit {
          "companion_requests" => way.limit(|most, _| requests >= most),
          "sources_opened" => way.limit(|most_requests, most| requests < most_requests && opens >= most),
          LATER_LIMIT => true,
          _ => way.limit(had_room),
        };
        if !fits {
          return None;
        }
        way.course.refused_for_good = true;
        way.record(("companions", None, "companion_limited", Some(limit)));
      }
      Step::Requested(outcome) => {
        if !way.limit(had_room) {
          return None;
        }
        way.course.refused_for_good = false;
        way.course.entries.push(outcome);
        let opened = ["opened", "token", "declined_after_open"].contains(&outcome);
        way.course.opens = opens.saturating_add(usize::from(opened));
        way.opened.push(outcome == "opened");
        way.is_over = outcome == "failed";
        if outcome != "opened" {
          let (kind, limit) = reason_of(outcome);
          way.record(("companions", Some(way.course.entries.len()), kind, limit));
        }
      }
      Step::Cut(..) | Step::Limited(_) | Step::Unknown(..) | Step::Failed(..) => way.go_on_in_a_companion(step)?,
      Step::InputFailed(part) => {
        if way.is_over {
          return None;
        }
        (way.course.input, way.is_over) = (Input::Failed, true);
        way.record((part, Some(0), "source_failed", None));
      }
      Step::Header(..) | Step::HeaderRefused(..) | Step::HeaderUnanswered(..) | Step::HeaderLost(_) => {
        way.end_a_header(step)?;
      }
      Step::Stopped(limit) | Step::Elsewhere(limit) => {
        let kind = limit.map_or("truncated_input", |_| "limit_exhausted");
        let part = if matches!(step, Step::Stopped(_)) {
          "companions"
        } else {
          "discovery"
        };
        way.record((part, None, kind, limit));
      }
      Step::Omitted(limit) => {
        let course = &way.course;
        let met_one = course.is_nameless || course.refused_for_good || !course.entries.is_empty();
        if way.is_over && !met_one {
          return None;
        }
        way.is_awaited = !met_one;
        way.course.omits_a_companion = true;
        way.record(("companions", None, "limit_exhausted", Some(limit)));
      }
    }
    Some(way)
  }
}

impl Course {
  /// The first reason of each part.
  pub(super) fn firsts(&self) -> BTreeMap<usize, Cause> {
    let mut firsts = BTreeMap::new();
    for cause in &self.recorded {
      firsts.entry(super::report::part_place(cause.0)).or_insert(*cause);
    }
    firsts
  }

  /// The limits that stopped a part, each with the place of the first that it did.
  pub(super) fn stops(&self) -> BTreeMap<usize, usize> {
    let mut stops = BTreeMap::new();
    for (part, _, _, limit) in &self.recorded {
      if let Some(limit) = limit {
        stops.entry(place_of(limit)).or_insert(super::report::part_place(part));
      }
    }
    stops
  }
}

/// Choices that look like chance and are the same at every run.
pub(super) struct Choice(u64);

impl Choice {
  /// The first choice.
  pub(super) fn new() -> Choice {
    Choice(20_261_226)
  }

  /// One of the numbers below `count`, by a linear congruential generator, whose upper bits vary the most.
  pub(super) fn below(&mut self, count: usize) -> usize {
    self.0 = self
      .0
      .wrapping_mul(6_364_136_223_846_793_005)
      .wrapping_add(1_442_695_040_888_963_407);
    usize::try_from(self.0 >> 33).unwrap().checked_rem(count).unwrap()
  }
}

/// Some of the steps: a few of them, or many of those that meet one limit or none, so that a course has each more than
/// once and little is left in it that can stand for another, as the reviews of plan revisions 297 and 298 asked, whose
/// cases need two losses, five requests or one limit met twice.
fn some_of(steps: &[Step], choice: &mut Choice) -> Vec<Step> {
  let limit = LIMITS[choice.below(LIMITS.len())];
  let (share, is_of_one_limit) = if choice.below(2) == 0 { (8, false) } else { (3, true) };
  let fits = |step: &&Step| !is_of_one_limit || step.limit().is_none_or(|own| own == limit);
  steps
    .iter()
    .filter(fits)
    .filter(|_| choice.below(share) == 0)
    .copied()
    .collect()
}

/// A course of that many steps, each one chosen among those that can follow, and the request of the companion whose
/// reference was left out last. Two of three have some of the steps alone, where one of these can follow, and half
/// speak of the last request alone, so that each step leans on the one before.
pub(super) fn walk(length: usize, choice: &mut Choice) -> Course {
  let every = steps(PLACES.max(length));
  let some = if choice.below(3) == 0 {
    Vec::new()
  } else {
    some_of(&every, choice)
  };
  let is_close = choice.below(2) == 0;
  let mut way = Way::new(MOST_BY_CHANCE);
  for _ in 0..length {
    let last = way.course.entries.len();
    let is_near = |step: &&Step| !is_close || step.place().is_none_or(|place| place.saturating_add(1) == last);
    let after = |steps: &[Step]| -> Vec<Way> {
      steps
        .iter()
        .filter(is_near)
        .filter_map(|step| way.after(*step))
        .collect()
    };
    let mut ways = after(&some);
    if ways.is_empty() {
      ways = after(&every);
    }
    way = ways[choice.below(ways.len())].clone();
  }
  way.whole()
}

/// Every course of at most that many steps.
pub(super) fn courses(most: usize) -> HashSet<Course> {
  let steps = steps(PLACES);
  let mut ways = HashSet::from([Way::new(MOST)]);
  let mut found = HashSet::from([Course::default()]);
  for _ in 0..most {
    ways = ways
      .iter()
      .flat_map(|way| steps.iter().filter_map(|step| way.after(*step)))
      .collect();
    let whole = ways.iter().filter(|way| !way.is_awaited);
    found.extend(whole.map(|way| way.course.clone()));
  }
  found
}
