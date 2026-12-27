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

//! The reasons that a course of `super::timeline` can have recorded and that its report counts: those that something in
//! the report asks for.

use std::collections::HashSet;

use super::fates::Fate;
use super::place::Place;
use super::report::{Form, part_place};
use super::terms::{
  Cause, HEADERS, IN_COMPANIONS, LASTING, LATER_LIMITS, LATER_PART, LIMITS, OF_ANOTHER_HEADER, OF_NO_COMPANION,
  STORAGE, is_later, is_of_a_header, place_of, reason_of,
};
use super::timeline::Search;

/// The kind of a reason of discovery that names a stream, which these reports count and never keep, as they do one of
/// the headers that names none.
const IN_A_STREAM: &str = "limit_exhausted in a stream";

impl Search<'_> {
  /// The reasons that the course can have recorded and the report counts, and that something in the report asks for.
  pub(super) fn worth_counting(&self, place: &Place) -> Vec<Cause> {
    let report = self.report;
    if place.counted.len() >= report.omitted_reasons && !matches!(self.form, Form::Observed(_)) {
      return Vec::new();
    }
    let mut causes: Vec<Cause> = report.firsts.values().copied().collect();
    let requested = place.fates.len();
    let answer = place.fates.last().filter(|_| place.is_unanswered);
    if let Some(source) = place.failed {
      causes.push(("companions", Some(source), "source_failed", None));
    }
    for (part, state) in HEADERS.into_iter().zip(&report.headers) {
      if let Some(header) = *state {
        let sources = [None, Some(0)].into_iter().chain((1..=requested).map(Some));
        causes.extend(sources.map(|source| (part, source, header.kind, header.limit)));
        let wanted = STORAGE.into_iter().filter(|limit| self.is_wanted(place, limit));
        causes.extend(wanted.map(|limit| (part, None, "limit_exhausted", Some(limit))));
      }
    }
    if let Some(Fate::Answered(outcome)) = answer {
      let (kind, limit) = reason_of(outcome);
      causes.push(("companions", Some(requested), kind, limit));
    }
    causes.extend(place.of_the_limited());
    // A reference that was not kept can be all that a report has of a companion.
    let has_lost_one = report.omitted_references > 0;
    let is_a_headers = self.ends_a_header(place, "companion_name_unavailable", None);
    if report.lists_nameless || has_lost_one || is_a_headers {
      causes.push(("companions", None, "companion_name_unavailable", None));
    }
    for limit in LASTING.into_iter().chain(STORAGE).chain(LATER_LIMITS) {
      let is_a_headers = self.ends_a_header(place, "companion_limited", Some(limit));
      if report.lists_another || has_lost_one || is_a_headers || self.is_wanted(place, limit) {
        causes.push(("companions", None, "companion_limited", Some(limit)));
      }
    }
    // Alone, the header of a stream more can have ended for a companion that a limit refused, or whose request it
    // answered.
    if self.form == Form::Completeness {
      let wanted = LIMITS.into_iter().filter(|limit| self.is_wanted(place, limit));
      causes.extend(wanted.flat_map(|limit| {
        let sources = std::iter::once(None).chain((1..=requested).map(Some));
        let refuses = !["bytes_read", OF_NO_COMPANION].contains(&limit);
        let sources = sources.filter(move |source| refuses || source.is_some());
        sources.map(move |source| (OF_ANOTHER_HEADER, source, "companion_limited", Some(limit)))
      }));
    }
    let of_no_storage = ["bytes_read", OF_NO_COMPANION];
    for limit in of_no_storage.into_iter().chain(LATER_LIMITS).chain(STORAGE) {
      let is_lost = has_lost_one && !of_no_storage.contains(&limit);
      if is_lost || self.is_wanted(place, limit) {
        causes.extend(["companions", "discovery", "timing"].map(|part| (part, None, "limit_exhausted", Some(limit))));
        causes.push(("discovery", None, IN_A_STREAM, Some(limit)));
        causes.push(("headers", None, "limit_exhausted", Some(limit)));
        // What ended a header inside a companion, a second one of its stream or the first, is a reason of the
        // companions that names the stream, whatever the state of the first says.
        for source in 1..=requested {
          causes.extend(IN_COMPANIONS.map(|part| (part, Some(source), "limit_exhausted", Some(limit))));
          causes.extend(["companions", "timing"].map(|part| (part, Some(source), "limit_exhausted", Some(limit))));
        }
      }
    }
    let of_a_later_part = LIMITS.into_iter().filter(|limit| {
      let was_first = report.stops.get(&place_of(limit)) == Some(&part_place(LATER_PART));
      was_first || (has_lost_one && STORAGE.contains(limit))
    });
    causes.extend(of_a_later_part.map(|limit| (LATER_PART, None, "limit_exhausted", Some(limit))));
    // What tells two reasons of a newer version apart, only that version knows, so that one can be counted beside its
    // like, unless that leads its part. One that says that a companion was refused is of a kind that this version
    // knows, so it was counted beside its like only where it is the first of its part.
    let leads = |cause: &Cause| {
      report
        .kept
        .iter()
        .find(|kept| part_place(kept.0) == part_place(cause.0))
        == Some(cause)
    };
    let refuses = |cause: &Cause| cause.1.is_none() && cause.2 == "companion_limited";
    let is_told = |cause: &Cause| leads(cause) || (refuses(cause) && !report.leads_with(cause));
    let can_be_again = |cause: &Cause| !report.kept.contains(cause) || (is_later(cause) && !is_told(cause));
    causes.retain(|cause| !self.has(place, cause) && can_be_again(cause));
    causes.dedup();
    // Of the reasons by which one limit stops one part one serves as well as another, wherever the companion that it
    // names can be read, and the one that names none serves the most.
    let mut stopped = HashSet::new();
    causes.sort_by_key(|(_, source, _, _)| *source);
    causes.retain(|cause| {
      let (part, _, kind, limit) = cause;
      let is_one_of_many = *kind == "limit_exhausted" && !HEADERS.contains(part) && !report.leads_with(cause);
      !is_one_of_many || (self.recording(place, *cause).is_some() && stopped.insert((part_place(part), *limit)))
    });
    causes
  }

  /// Whether that cause is the one of a header's state or, alone, of a reason of the headers.
  fn ends_a_header(&self, place: &Place, kind: &str, limit: Option<&str>) -> bool {
    let mut headers = self.report.headers.iter().flatten();
    let given = self.report.kept.iter().chain(self.report.firsts.values());
    let mut given = given.chain(&place.counted);
    headers.any(|header| header.kind == kind && header.limit == limit)
      || given.any(|(part, _, own, named)| is_of_a_header(part) && *own == kind && *named == limit)
  }

  /// Whether the report says that the limit stopped a part, and nothing recorded names it yet.
  pub(super) fn is_wanted(&self, place: &Place, limit: &str) -> bool {
    let stop = self.report.stops.get_key_value(&place_of(limit));
    stop.is_some_and(|(limit, part)| !self.is_named(place, *limit, *part))
  }
}
