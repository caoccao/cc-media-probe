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

//! Whether some course of a lookup, of any length, gives a report: a search over the courses that can, which takes the
//! kept reasons in their order and puts the entries and the counted reasons between them.
//!
//! It is written apart from the reader, which places all events in one order at once, and from `course`, whose courses
//! it takes every report of. What a course records twice it records once, and what leaves no trace in a report is no
//! step here. An entry of a newer outcome takes one of the others when its request is made, or is one that gave no
//! companion without a word (`super::fates`), so that any number of them can be settled in one course.
//!
//! The header of a stream that lies in a companion which was not read has a reason of its own beside the companions',
//! in either order, since nothing says which of the two a probe records first. So a request and the companions' reason
//! for it are two steps, and nothing else of lookup comes between.

use std::collections::HashSet;

use super::fates::{Fate, fates_of};
use super::place::{Place, answering, refusing};
use super::report::{Form, Report, part_place};
use super::terms::{
  Cause, HEADERS, Header, IN_COMPANIONS, Input, LASTING, LATER_KIND, LATER_PART, LIMITS, NEWER, OF_A_STRUCTURE,
  STORAGE, Search as Extent, is_a_later_limit, is_later, is_of_a_header, place_of, reason_of,
};

/// The search for a course of one report.
pub(super) struct Search<'report> {
  pub(super) report: &'report Report,
  pub(super) form: Form,
}

/// The most places that a search keeps, so that no report takes it more than some megabytes.
const MOST_PLACES: usize = 10_000;

/// Whether a course gives the report in that form, or nothing where that takes too long to say.
pub(super) fn is_possible(report: &Report, form: Form) -> Option<bool> {
  // A reason is counted beside a first one.
  let counts_a_reason = !report.firsts.is_empty() || report.omitted_reasons == 0;
  if counts_a_reason {
    Search { report, form }.finds_a_course()
  } else {
    Some(false)
  }
}

impl Search<'_> {
  /// Whether some course ends as the report says, or nothing where there are too many places to come to.
  fn finds_a_course(&self) -> Option<bool> {
    let mut known = HashSet::new();
    let mut places = vec![Place::default()];
    while let Some(place) = places.pop() {
      if self.is_the_end(&place) {
        return Some(true);
      }
      if known.len() == MOST_PLACES {
        return None;
      }
      if known.insert(place.clone()) {
        places.extend(self.steps_from(&place));
      }
    }
    Some(false)
  }

  /// Whether the cause was recorded.
  pub(super) fn has(&self, place: &Place, cause: &Cause) -> bool {
    self.report.kept[..place.kept].contains(cause) || place.counted.contains(cause)
  }

  /// Whether a recorded cause is one of those.
  fn has_one(&self, place: &Place, is_meant: impl Fn(&Cause) -> bool) -> bool {
    let mut recorded = self.report.kept[..place.kept].iter().chain(&place.counted);
    recorded.any(is_meant)
  }

  /// Whether the place is the end of a course that gives the report.
  fn is_the_end(&self, place: &Place) -> bool {
    let report = self.report;
    // Alone, nothing says that as many were requested as can have been.
    let is_alone = self.form == Form::Completeness;
    let was_requested = is_alone || place.fates.len() == report.entries.len();
    let is_whole = place.kept == report.kept.len() && was_requested;
    let is_told = match self.form {
      Form::Alone | Form::Completeness => true,
      Form::Partial(failed) => place.failed == Some(failed),
      Form::Observed(failed) => place.failed == failed,
    };
    let has_failed = (report.input != Input::Failed || place.failed == Some(0))
      && place
        .source_with(Fate::Failing)
        .is_none_or(|failing| place.failed == Some(failing));
    let has_every_first = report.firsts.values().all(|first| self.has(place, first));
    let stopped = |(limit, part): (&usize, &usize)| self.is_named(place, *limit, *part);
    let has_its_reason = |(part, state): (&str, &Option<Header>)| {
      state.is_none_or(|own| {
        self.has_one(place, |cause| {
          cause.0 == part && (cause.2, cause.3) == (own.kind, own.limit)
        })
      })
    };
    let has_every_header = is_alone || HEADERS.into_iter().zip(&report.headers).all(has_its_reason);
    is_whole
      && is_told
      && has_failed
      && (is_alone || place.opens() == report.opens)
      && !place.is_unanswered
      && has_every_first
      && has_every_header
      && report.stops.iter().all(stopped)
      && self.gives_the_companions_theirs(place)
      && self.gives_lookups_limits_theirs(place)
      && (matches!(self.form, Form::Observed(_)) || self.lists_its_references(place))
  }

  /// Whether the companions have a reason for each companion that was not read and that something else tells of: the
  /// one that failed at its opening, and one that a header lies in.
  fn gives_the_companions_theirs(&self, place: &Place) -> bool {
    let unread = place.source_with(Fate::Failed);
    let of_the_failure = unread.map(|source| ("companions", Some(source), "source_failed", None));
    let mut of_the_limited = place.of_the_limited();
    let recorded = self.report.kept[..place.kept].iter().chain(&place.counted);
    let mut of_the_headers = recorded
      .filter(|(part, _, kind, _)| is_of_a_header(part) && kind.starts_with("companion"))
      .map(|(_, source, kind, limit)| ("companions", *source, *kind, *limit));
    of_the_failure.is_none_or(|cause| self.has(place, &cause))
      && of_the_headers.all(|cause| self.has(place, &cause))
      && of_the_limited.all(|cause| self.has(place, &cause))
  }

  /// Whether the companions have a reason for each limit that only lookup charges, whatever part of a newer version it
  /// stopped before.
  fn gives_lookups_limits_theirs(&self, place: &Place) -> bool {
    let mut exhausted = LASTING
      .iter()
      .filter(|limit| self.report.stops.contains_key(&place_of(limit)));
    exhausted.all(|limit| {
      self.has_one(place, |(part, _, kind, named)| {
        part_place(part) == part_place("companions") && (*named == Some(limit) || *kind == LATER_KIND)
      })
    })
  }

  /// Whether something recorded says that the limit stopped that part: a reason that names it, one of the part itself
  /// where only a newer version knows what the limit stops, or one of the part that only that version knows.
  pub(super) fn is_named(&self, place: &Place, limit: usize, part: usize) -> bool {
    let is_later = is_a_later_limit(LIMITS[limit]);
    self.has_one(place, |(own, _, kind, named)| {
      let is_its_own = part_place(if *kind == "companion_limited" {
        "companions"
      } else {
        own
      }) == part;
      let is_open = !is_later && part != part_place(LATER_PART);
      let names_it = named.map(place_of) == Some(limit) && (is_its_own || is_open);
      // Lookup's own limits stop the companions alone.
      let can_be_it = !LASTING.contains(&LIMITS[limit]) || part == part_place("companions");
      names_it || (*kind == LATER_KIND && is_its_own && can_be_it)
    })
  }

  /// Whether the references of the report are those of the companions that the course met.
  fn lists_its_references(&self, place: &Place) -> bool {
    let report = self.report;
    let is_nameless = self.has_one(place, |cause| cause.2 == "companion_name_unavailable");
    let (for_good, for_a_time) = place.refused;
    let lacks = |needs: bool, lists: bool| usize::from(needs && !lists);
    let lists_a_name = report.lists_another || report.listed > 0;
    let of_a_refusal = lacks(for_good, report.lists_another).max(lacks(for_a_time, lists_a_name));
    let lacking = lacks(is_nameless, report.lists_nameless).saturating_add(of_a_refusal);
    let lost_one = |part: &str| {
      self.has_one(place, |(own, source, kind, limit)| {
        let is_of_the_storage = limit.is_some_and(|limit| STORAGE.contains(&limit) || is_a_later_limit(limit));
        *own == part && source.is_none() && kind.starts_with("limit_exhausted") && is_of_the_storage
      })
    };
    let met_one = is_nameless || for_good || for_a_time || !report.entries.is_empty();
    // Alone, what was established leaves open what is listed.
    let is_alone = self.form == Form::Completeness;
    let lacking = if is_alone { 0 } else { lacking };
    let is_counted = if report.omitted_references == 0 {
      lacking == 0
    } else {
      (met_one && lost_one("companions") && lacking <= report.omitted_references)
        || (lacking == 0 && (lost_one("discovery") || lost_one(LATER_PART)))
    };
    let lists_what_it_met =
      (is_nameless || !report.lists_nameless) && (for_good || for_a_time || !report.lists_another);
    is_counted && (is_alone || lists_what_it_met)
  }

  /// The places that one step leads to.
  fn steps_from(&self, place: &Place) -> Vec<Place> {
    let kept = self.report.kept.get(place.kept);
    let mut found = Vec::new();
    if let Some(cause) = kept {
      if self.has(place, cause) && (self.form == Form::Completeness || !HEADERS.contains(&cause.0)) {
        // One that is repeated, which the reason of a header is not.
        let mut next = place.clone();
        next.kept = next.kept.saturating_add(1);
        found.push(next);
      } else {
        found.extend(self.recording(place, *cause));
      }
    }
    for cause in self.worth_counting(place) {
      found.extend(self.recording(place, cause));
    }
    found.extend(self.requesting(place));
    found.extend(self.failing(place));
    found
  }

  /// The places after the next companion was requested, one for each fate that it can have had, whose answer can be a
  /// reason that follows (`answering`).
  fn requesting(&self, place: &Place) -> Vec<Place> {
    let is_over = place.ended.is_some() || place.failed.is_some() || place.is_unanswered;
    if is_over || place.fates.len() == self.report.entries.len() {
      return Vec::new();
    }
    let source = place.fates.len().saturating_add(1);
    let is_listed = source <= self.report.listed;
    let can_fail = self.report.input != Input::Failed && place.source_with(Fate::Failing).is_none();
    let fates = fates_of(self.report, place.fates.len()).into_iter();
    fates
      .filter(|fate| can_fail || !matches!(fate, Fate::Failed | Fate::Failing))
      .filter(|fate| self.form != Form::Completeness || self.is_worth_trying_alone(place, *fate))
      .map(|fate| {
        let mut next = place.clone();
        next.fates.push(fate);
        next.failed = (fate == Fate::Failed).then_some(source);
        next.is_unanswered = matches!(fate, Fate::Answered(_));
        next.passed = (false, place.passed.1 && !fate.was_opened());
        if is_listed {
          next.refused = (false, place.refused.0 || place.refused.1);
        }
        next
      })
      .filter(|next| self.form == Form::Completeness || next.opens() <= self.report.opens)
      .collect()
  }

  /// Whether a request of what was established alone needs that fate. Nothing counts its sources that were opened, and
  /// one that was serves whatever one does that gave nothing or that failed at its opening. None failed without a
  /// reason. One that no reason names has to explain something: a limit that nothing names yet, a failure that names no
  /// source, or a limit that ended lookup, which can need a request ahead of it.
  fn is_worth_trying_alone(&self, place: &Place, fate: Fate) -> bool {
    let mut given = self.report.kept.iter().chain(self.report.firsts.values());
    let is_named = given.clone().any(|cause| cause.1 > Some(place.fates.len()));
    let wants = |limit: &str| self.is_wanted(place, limit);
    let mut unnamed = given
      .clone()
      .filter(|cause| IN_COMPANIONS.contains(&cause.0) && cause.1.is_none());
    let explains = match fate {
      Fate::Answered(outcome) => reason_of(outcome).1.is_some_and(wants),
      Fate::Limited(limit, _) => wants(limit),
      Fate::Failing => true,
      _ => {
        LIMITS.into_iter().any(wants)
          || unnamed.any(|cause| !self.has(place, cause))
          || LASTING
            .iter()
            .any(|limit| self.report.stops.contains_key(&place_of(limit)))
      }
    };
    match fate {
      _ if !is_named && !explains => false,
      Fate::Silent | Fate::Failed | Fate::Limited(_, false) => false,
      Fate::Failing => given.any(|(_, _, kind, _)| *kind == "source_failed"),
      _ => true,
    }
  }

  /// The places after a source failed later than at its opening: the companion that did, or the probed file where that
  /// can have.
  fn failing(&self, place: &Place) -> Option<Place> {
    let of_the_input = (self.report.input != Input::Opened).then_some(0);
    let failed = place.source_with(Fate::Failing).or(of_the_input)?;
    let fails = place.failed.is_none() && !place.is_unanswered;
    fails.then(|| Place {
      failed: Some(failed),
      ..place.clone()
    })
  }

  /// Whether `cause` can be the next one of its header: the state's own, whose search ended behind a companion that it
  /// needs, or the limit that then refused the fields.
  fn is_a_headers_next(&self, place: &Place, cause: &Cause) -> bool {
    let (part, source, kind, limit) = *cause;
    // Alone, what was established leaves the states open, and a state of a newer version can have any reasons.
    if self.form == Form::Completeness {
      return true;
    }
    let is_short = self.report.headers.iter().any(Option::is_some);
    let stream = HEADERS.iter().position(|own| *own == part);
    let Some(header) = stream.and_then(|stream| self.report.headers[stream]) else {
      return is_short && is_later(cause);
    };
    if header.limit.is_some_and(is_a_later_limit) || is_later(cause) {
      return true;
    }
    let recorded = self.report.kept[..place.kept].iter().chain(&place.counted);
    match recorded.filter(|known| known.0 == part).count() {
      0 => {
        let is_own = (header.kind, header.limit) == (kind, limit);
        let lies_in_one = kind.starts_with("companion") || source > Some(0);
        let is_unread = kind.starts_with("companion") || kind == "source_failed";
        let has_begun = header.search != Extent::None || !is_unread;
        let was_served = self.can_have_served(place, header.search);
        is_own && (!lies_in_one || !has_begun || was_served)
      }
      1 => {
        let is_a_loss = source.is_none() && kind == "limit_exhausted";
        is_a_loss && limit.is_some_and(|limit| header.can_lose_its_fields_to(limit))
      }
      _ => false,
    }
  }

  /// Whether a companion can have served the search for a header that went so far.
  fn can_have_served(&self, place: &Place, search: Extent) -> bool {
    (1..).zip(&place.fates).any(|(source, fate)| {
      fate.can_be_read() && (search != Extent::GaveFields || self.can_have_given_a_byte(place, source))
    })
  }

  /// Whether the source of that number, which was opened to be read, can have given a byte: its own, or for one that
  /// was opened once more that of the first one. An alias of a newer outcome can have given either.
  fn can_have_given_a_byte(&self, place: &Place, source: usize) -> bool {
    let gives = |source: usize| {
      let was_read = source.checked_sub(1).is_none_or(|own| place.fates[own].can_be_read());
      was_read && self.report.dry != Some(source)
    };
    let first = self
      .report
      .alias
      .filter(|(alias, _)| *alias == source)
      .map(|(_, first)| first);
    let is_its_own = first.is_none() || self.report.entries.get(source.saturating_sub(1)) == Some(&NEWER);
    first.is_some_and(gives) || (is_its_own && gives(source))
  }

  /// The place after `cause` was recorded for the first time, where what gives it can happen there: it is the first of
  /// its part or behind that, and the limit that it names had stopped its part first or another before.
  pub(super) fn recording(&self, place: &Place, cause: Cause) -> Option<Place> {
    let report = self.report;
    let (part, source, kind, limit) = cause;
    let first = report.firsts.get(&part_place(part))?;
    let is_led = *first == cause || self.has(place, first);
    let stopped = if kind == "companion_limited" {
      "companions"
    } else {
      part
    };
    let is_paired = limit.is_none_or(|limit| {
      let paired = report.stops.get(&place_of(limit));
      let is_open = |paired: &usize| {
        let is_later = is_a_later_limit(limit) || *paired == part_place(LATER_PART);
        is_later || self.is_named(place, place_of(limit), *paired)
      };
      paired.is_some_and(|paired| *paired == part_place(stopped) || is_open(paired))
    });
    let is_a_headers = is_of_a_header(part);
    let is_the_states = !is_a_headers || self.is_a_headers_next(place, &cause);
    if !is_led || !is_paired || !is_the_states {
      return None;
    }
    let is_unread = kind.starts_with("companion");
    let is_later = is_later(&cause);
    let mut next = match (kind, source) {
      // It says no more of the companion than that it was requested, where this version knows as much.
      (_, Some(source)) if is_later && !is_unread => {
        let is_known = kind != LATER_KIND && part != LATER_PART;
        let requested = if is_known {
          place.fates.len()
        } else {
          self.report.entries.len()
        };
        (source <= requested).then(|| place.clone())?
      }
      (_, None) if is_a_headers && is_unread => place.clone(),
      (_, Some(source)) if is_a_headers && is_unread => {
        let gave_it = place.fates.get(source.checked_sub(1)?)?.gave((kind, limit));
        gave_it.then(|| place.clone())?
      }
      // Lookup's own limits refuse a companion and stop nothing else.
      ("limit_exhausted", _) if part != LATER_PART && limit.is_some_and(|limit| LASTING.contains(&limit)) => {
        return None;
      }
      ("companion_limited", None) => refusing(place, limit?)?,
      ("companion_limited", Some(source)) if is_later => {
        let gave_it = place.fates.get(source.checked_sub(1)?)?.gave((kind, limit));
        gave_it.then(|| place.clone())?
      }
      ("source_failed", None) => {
        // One of the companions that names a stream is of a header that was read in one.
        let was_read = || place.failed.is_some() && place.failed == place.source_with(Fate::Failing);
        let fits = place.failed.is_some() && (!IN_COMPANIONS.contains(&part) || was_read());
        fits.then(|| place.clone())?
      }
      ("source_failed", Some(source)) => {
        let was_read = || place.source_with(Fate::Failing) == Some(source);
        let fits = place.failed == Some(source) && (!IN_COMPANIONS.contains(&part) || was_read());
        fits.then(|| place.clone())?
      }
      (_, Some(0)) => return None,
      ("companion_not_found" | "companion_declined" | "companion_limited", Some(source)) => {
        answering(place, source, (kind, limit))?
      }
      (_, Some(source)) => {
        let was_read = place.fates.get(source.checked_sub(1)?)?.can_be_read();
        let has_bytes = kind != OF_A_STRUCTURE || self.can_have_given_a_byte(place, source);
        (was_read && has_bytes).then(|| place.clone())?
      }
      // One of the companions that names a stream is of a header in one that was opened, whichever it was.
      (_, None) if IN_COMPANIONS.contains(&part) && !is_later => {
        let search = if kind == OF_A_STRUCTURE {
          Extent::GaveFields
        } else {
          Extent::Began
        };
        self.can_have_served(place, search).then(|| place.clone())?
      }
      (_, None) => place.clone(),
    };
    if report.kept.get(place.kept) == Some(&cause) {
      next.kept = next.kept.saturating_add(1);
    } else {
      next.counted.push(cause);
      next.counted.sort_unstable();
    }
    Some(next)
  }
}
