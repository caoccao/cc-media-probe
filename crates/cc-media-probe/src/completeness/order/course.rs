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

//! `Course`, the events of a probe that a result tells of, and which of them came before which others: its reasons, the
//! requests of companion lookup, their answers, the companions that a limit refused before a request, and the failure
//! of a source (`api.md` sections 5.3 and 13).
//!
//! - **The kept reasons** stand in the order recorded, and those of every part tell it. A first reason that was not
//!   kept came before those of its part.
//! - **A reason that names a source** came after the request of that source, whatever part has it: a header that was
//!   read out of a companion says so as the companions do.
//! - **The requests** take their identifiers in order, and each was answered before the next was made. One that gave no
//!   companion gave the companions a reason then, whether or not it was kept, and no limit refused another companion
//!   between the two. The reason of a header that lies in it can stand ahead of that one.
//! - **A companion that a limit refused** before its request gave them one too. Lookup is over once the limit of the
//!   requests or of the sources opened refused one, since those counts never fall: nothing was requested after it, and
//!   no other limit refused one. Any other limit left both of them room, so a request came between.
//! - **A source that failed** ended the probe (R19), so that no request and no refusal came after it, and no reason
//!   `source_failed` before it. One that failed at its opening was the last thing that lookup met. A companion that
//!   failed was not answered for another cause, a limit of a newer version among them (the review of plan revision 298,
//!   which read a completeness that said both).
//! - **No reason of a part** came before its first one, the counted ones among them.
//!
//! One that is repeated contradicts nothing (section 5.3), so each reason counts where it stands first. What a part, a
//! kind of reason or a limit of a newer version says of the order, only that version knows, but a reason of a known
//! kind that names a source says all the same that it was requested, and one that names none that a companion was
//! refused then, which was requested later or never (`super::ends`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Bound;

use super::graph::{Event, Graph};
use super::settle::{Counted, Search};
use super::stops::Contest;
use super::tries::Tries;
use crate::Limit;
use crate::completeness::constants::HEADER_NEEDS;
use crate::completeness::omissions::first_reasons_lacking;
use crate::completeness::{LimitRecord, Part, PartReason, Reason, ReasonKind};
use crate::source::{Need, Reading, Rows, SourceEntry, SourceIdentifier, failure_reasons};

/// What the streams of a result say of the reasons of the headers.
#[derive(Clone, Debug, Default)]
pub(crate) struct Streams<'result> {
  /// How many it has.
  pub(crate) count: usize,
  /// The reasons of their header states that were counted, each with its stream.
  pub(crate) counted: Vec<(usize, &'result Reason)>,
  /// Those whose fields a limit of the storage can have refused for a reason that is not given.
  pub(crate) lost_fields: Vec<usize>,
  /// Those whose header was searched for in a companion, with what it needs of one.
  pub(crate) searched: Vec<(usize, Need)>,
  /// Whether the state of one does not say what ended its header.
  pub(crate) has_an_open_one: bool,
}

/// What a result says that tells of the order of its events.
#[derive(Clone)]
pub(crate) struct Evidence<'result> {
  /// Its limit record.
  pub(crate) record: &'result LimitRecord,
  /// The reasons that it keeps.
  pub(crate) kept: &'result [PartReason],
  /// The causes for which companions were never requested, wherever it states one.
  pub(crate) unrequested: Vec<&'result Reason>,
  /// What its streams say, where it has them.
  pub(crate) streams: Option<Streams<'result>>,
  /// Its source table, where it has one. Without one, more requests can have been made than its reasons name.
  pub(crate) sources: Option<&'result [SourceEntry]>,
  /// Which of its requests nothing tells apart.
  pub(crate) rows: Option<&'result Rows>,
  /// Which companions of the table were read, by one way.
  pub(crate) reading: Option<&'result Reading>,
  /// The source that failed, where something else than a reason and an entry says so.
  pub(crate) failed: Option<SourceIdentifier>,
  /// The companion that failed at its opening, where one is known to have.
  pub(crate) unread: Option<SourceIdentifier>,
  /// The limits that something names which this leaves out, so that nothing is asked of what each stopped first.
  pub(crate) left_out: HashSet<&'result Limit>,
}

impl<'result> Evidence<'result> {
  /// The evidence of a record and the reasons kept beside it.
  pub(crate) fn of(record: &'result LimitRecord, kept: &'result [PartReason]) -> Evidence<'result> {
    Evidence {
      record,
      kept,
      unrequested: Vec::new(),
      streams: None,
      sources: None,
      rows: None,
      reading: None,
      failed: None,
      unread: None,
      left_out: HashSet::new(),
    }
  }

  /// How many requests of a row that nothing tells apart its events can need: one for each limit that stopped a part,
  /// and those that the headers were searched for in.
  pub(crate) fn needs_of_a_row(&self) -> usize {
    self.record.stops().count().saturating_add(HEADER_NEEDS)
  }

  /// The source that failed, wherever the result says it, where it says which.
  pub(crate) fn failed_source(&self) -> Option<SourceIdentifier> {
    let mut entries = self.sources.unwrap_or_default().iter();
    let entry = entries.find(|entry| entry.has_failed()).map(SourceEntry::identifier);
    let given = self.kept.iter().chain(self.record.first_reasons());
    let reason = || failure_reasons(given).find_map(PartReason::source_identifier);
    self.failed.or(entry).or_else(reason)
  }
}

/// A request, and its answers where they are reasons.
pub(super) struct Request {
  pub(super) made: Event,
  answers: Vec<Event>,
}

impl Request {
  /// Whether it is known to have given no companion.
  pub(super) fn was_answered(&self) -> bool {
    !self.answers.is_empty()
  }

  /// The last of what is known of it: its answers, or the request itself.
  pub(super) fn last(&self) -> &[Event] {
    if self.was_answered() {
      &self.answers
    } else {
      std::slice::from_ref(&self.made)
    }
  }
}

/// The events that a result tells of, in the order that it needs.
#[derive(Default)]
pub(crate) struct Course<'result> {
  pub(super) graph: Graph,
  /// The first reason of each part.
  pub(super) leads: HashMap<&'result Part, Event>,
  /// The reasons of a part and of a kind of this version that the result gives, each where it stands first.
  pub(super) given: Vec<(Event, &'result PartReason)>,
  /// The reasons of a newer kind that the result gives of a part of this version, each with its part: any of them can
  /// name whatever limit stopped the part.
  pub(super) newer: Vec<(Event, &'result Part)>,
  /// The answers and the refusals that were counted and that name a limit.
  pub(super) counted: Vec<(Event, &'result Limit)>,
  /// The reasons of the headers that were counted, and the first reason of the header of each stream, given or counted.
  pub(super) of_the_headers: Vec<(Event, &'result Reason)>,
  pub(super) headers: HashMap<usize, Event>,
  /// The requests known, in their order.
  pub(super) requests: BTreeMap<SourceIdentifier, Request>,
  /// The first companion that each limit refused before its request, one of a newer version among them.
  pub(super) refusals: HashMap<&'result Limit, Event>,
  /// What came after every answer: the refusals that ended lookup, and the failure of a source.
  pub(super) ends: Vec<Event>,
  /// The limits whose pairs leave open where they stopped their part.
  pub(super) contests: Vec<Contest<'result>>,
  /// Whether something contradicts itself in any order: a request is needed that was not made or gave two answers, one
  /// that gave none was read, the source that failed was answered for another cause, or the companions have a reason
  /// that was counted and no first one.
  pub(super) is_contradicted: bool,
}

/// Whether the reason is of a part and of a kind of this version.
fn is_known(reason: &PartReason) -> bool {
  !reason.reason().is_of_a_newer_kind() && !matches!(reason.part(), Part::Unrecognized(_))
}

/// Whether the reason of `part` is that of a companion which gave none though it was requested, for a cause that this
/// version knows: what a limit of a newer version stops, it can stop later.
fn is_an_answer(part: &Part, reason: &PartReason) -> bool {
  let own = reason.reason();
  reason.part() == part && own.is_a_requests() && !own.is_newer() && reason.source_identifier().is_some()
}

impl<'result> Course<'result> {
  /// The events that the evidence tells of.
  pub(crate) fn of(evidence: &Evidence<'result>) -> Course<'result> {
    let mut course = Course::without_stops(evidence);
    course.add_stops(evidence);
    course
  }

  /// Whether those events can have come so, whatever the limits stopped first: one order alone is asked for, so that a
  /// result whose events contradict each other is refused however many ways of all the rest are left to try.
  pub(crate) fn can_be(evidence: &Evidence<'result>) -> bool {
    let mut course = Course::without_stops(evidence);
    !course.is_contradicted && course.can_have_come_so()
  }

  /// The events but for the first stop of each limit.
  fn without_stops(evidence: &Evidence<'result>) -> Course<'result> {
    let mut course = Course::default();
    course.add_reasons(evidence);
    course.add_requests(evidence);
    course.add_refusals(evidence);
    course.add_headers(evidence);
    course.add_headers_of_the_companions(evidence);
    course.add_failure(evidence);
    course.add_untold(evidence);
    course
  }

  /// Whether they can have come so that `is_enough` says yes to the reasons more than those given or stated that it
  /// takes, which were counted (`super::stops`). As much is tried as `tries` allows, and where that leaves some, they
  /// can.
  pub(crate) fn solve(
    mut self,
    evidence: &Evidence<'result>,
    tries: &mut Tries,
    is_enough: &mut dyn FnMut(&Counted<'result>) -> bool,
  ) -> bool {
    if self.is_contradicted || !self.can_have_come_so() {
      return false;
    }
    self.settle_stops(Search {
      evidence,
      tries,
      is_enough,
    })
  }

  /// Whether the events can have come so, with each refusal on one side of every request and its answer.
  pub(super) fn can_have_come_so(&mut self) -> bool {
    self.part_refusals_from_requests();
    self.graph.is_possible()
  }

  /// The event of the request that follows the one for `source`.
  pub(super) fn request_behind(&self, source: SourceIdentifier) -> Option<Event> {
    let behind = (Bound::Excluded(source), Bound::Unbounded);
    self.requests.range(behind).next().map(|(_, request)| request.made)
  }

  /// Takes that the request for `source` was answered by the reason at `answer`: ahead of the next request, and of
  /// whatever ended lookup.
  pub(super) fn take_an_answer(&mut self, source: SourceIdentifier, answer: Event) {
    let next = self.request_behind(source);
    if let Some(request) = self.requests.get_mut(&source) {
      request.answers.push(answer);
      self.graph.place(request.made, answer);
    }
    for later in next.into_iter().chain(self.ends.iter().copied()) {
      self.graph.place(answer, later);
    }
  }

  /// Gives back the answer that was taken last of the request for `source`, but for what the graph took of it.
  pub(super) fn give_back_an_answer(&mut self, source: SourceIdentifier) {
    if let Some(request) = self.requests.get_mut(&source) {
      request.answers.pop();
    }
  }

  /// One number in each gap between known requests, including the gaps before and after them. Where two numbers
  /// are free, use the second. This leaves room for an opening before the answer, which can serve a header at
  /// least as early as an opening after it. No other event distinguishes the numbers in a gap.
  pub(super) fn places_of_another(&self) -> Vec<SourceIdentifier> {
    let before = std::iter::once(SourceIdentifier::primary()).chain(self.requests.keys().copied());
    let free = |source: &SourceIdentifier| !self.requests.contains_key(source);
    let gaps = before.map(SourceIdentifier::next).filter(free);
    gaps
      .map(|first| if free(&first.next()) { first.next() } else { first })
      .collect()
  }

  /// What is known last of the request before the one for `source`.
  pub(super) fn last_before(&self, source: SourceIdentifier) -> Vec<Event> {
    let before = self.requests.range(..source).next_back();
    before.map_or_default(|(_, request)| request.last().to_vec())
  }

  /// Takes that another request was `made` for `source`, one of `places_of_another`, and answered by the reason at
  /// `answer`.
  pub(super) fn add_another(&mut self, source: SourceIdentifier, made: Event, answer: Event) {
    for earlier in self.last_before(source) {
      self.graph.place(earlier, made);
    }
    let answers = Vec::new();
    self.requests.insert(source, Request { made, answers });
    self.take_an_answer(source, answer);
  }

  /// Gives back that other request for `source`, but for what the graph took of it.
  pub(super) fn give_back_another(&mut self, source: SourceIdentifier) {
    self.requests.remove(&source);
  }

  /// Whether a companion is known that `limit` refused before its request.
  pub(super) fn has_refused(&self, limit: &Limit) -> bool {
    self.refusals.contains_key(limit)
  }

  /// The event of the request for `source`.
  pub(super) fn request(&self, source: SourceIdentifier) -> Option<Event> {
    self.requests.get(&source).map(|request| request.made)
  }

  /// The refusals by the limits of this version, of which it knows when each can refuse a companion.
  pub(super) fn known_refusals(&self) -> impl Iterator<Item = (&'result Limit, Event)> {
    let known = self.refusals.iter().filter(|(limit, _)| !limit.is_newer());
    known.map(|(limit, refusal)| (*limit, *refusal))
  }

  /// Takes of each refusal by a limit of this version that it stands on one side of every request and its answer, where
  /// one of the two tells which. What is so taken of one refusal can tell it of the others, so each is judged once more
  /// for each of them.
  fn part_refusals_from_requests(&mut self) {
    let refusals: Vec<Event> = self.known_refusals().map(|(_, refusal)| refusal).collect();
    let answered = |request: &&Request| request.was_answered();
    for refusal in refusals.iter().flat_map(|_| refusals.clone()) {
      let (before, after) = (self.graph.leading_to(&[refusal]), self.graph.following(&[refusal]));
      // Of the requests before it the last tells the most, and of the answers behind it the first.
      let last = self
        .requests
        .values()
        .rfind(|request| before.has(request.made))
        .filter(answered);
      let ended: Vec<Event> = last
        .into_iter()
        .flat_map(|request| request.answers.iter().copied())
        .collect();
      let mut requests = self.requests.values().filter(answered);
      let next = requests.find(|request| request.answers.iter().any(|answer| after.has(*answer)));
      let begun = next.map(|request| request.made).filter(|event| !after.has(*event));
      for answer in ended.into_iter().filter(|event| !before.has(*event)) {
        self.graph.place(answer, refusal);
      }
      if let Some(request) = begun {
        self.graph.place(refusal, request);
      }
    }
  }

  /// Takes that the companion which `limit` refused was requested later, as `source`.
  pub(crate) fn request_after_a_refusal(&mut self, limit: &Limit, source: SourceIdentifier) {
    if let (Some(refusal), Some(request)) = (self.refusals.get(limit), self.requests.get(&source)) {
      self.graph.place(*refusal, request.made);
    }
  }

  /// Adds the reasons that the evidence gives.
  fn add_reasons(&mut self, evidence: &Evidence<'result>) {
    let mut seen = HashSet::new();
    let mut unkept: HashMap<&Part, Event> = HashMap::new();
    let mut last: Option<Event> = None;
    let lacking = first_reasons_lacking(evidence.record, evidence.kept).map(|first| (first, false));
    let kept = evidence.kept.iter().map(|reason| (reason, true));
    for (reason, is_kept) in lacking.chain(kept) {
      let event = self.graph.add();
      let part = reason.part();
      if is_kept {
        for earlier in unkept.remove(part).into_iter().chain(last) {
          self.graph.place(earlier, event);
        }
        last = Some(event);
      } else {
        unkept.insert(part, event);
      }
      self.leads.entry(part).or_insert(event);
      let what = (
        part,
        reason.stream(),
        reason.source_identifier(),
        reason.reason().stated_cause(),
      );
      if is_known(reason) && seen.insert(what) {
        self.given.push((event, reason));
      } else if reason.reason().is_of_a_newer_kind() {
        self.newer.push((event, part));
      }
    }
  }

  /// Adds an event behind the companions' first reason: one of their reasons that was counted.
  pub(super) fn add_counted(&mut self) -> Event {
    let first = self.leads.get(&Part::Companions).copied();
    self.is_contradicted |= first.is_none();
    self.add_behind(first)
  }

  /// Whether what the reasons say of a request is more than one thing: two answers, or an answer beside something that
  /// was read out of its companion.
  fn is_one_answer_each(&self) -> bool {
    let mut answers = HashMap::new();
    let known = self.given.iter().map(|(_, reason)| *reason);
    let (of_a_request, others): (Vec<_>, Vec<_>) = known
      .filter_map(|reason| Some((reason.source_identifier()?, reason.reason())))
      .partition(|(_, reason)| reason.is_a_requests());
    let is_one = of_a_request
      .iter()
      .all(|(source, reason)| *answers.entry(*source).or_insert(reason.stated_cause()) == reason.stated_cause());
    let was_read = |(source, reason): &(SourceIdentifier, &Reason)| {
      let tells = !reason.is_newer() && *reason.kind() != ReasonKind::SourceFailed;
      tells && answers.contains_key(source)
    };
    let newer: HashSet<SourceIdentifier> = of_a_request
      .iter()
      .filter(|(_, reason)| reason.is_newer())
      .map(|(source, _)| *source)
      .collect();
    is_one && !others.iter().any(|told| was_read(told) && !newer.contains(&told.0))
  }

  /// Adds the requests that the evidence tells of, with their answers.
  fn add_requests(&mut self, evidence: &Evidence<'result>) {
    self.is_contradicted |= !self.is_one_answer_each();
    let table = evidence.sources.unwrap_or_default();
    let mut answers: BTreeMap<SourceIdentifier, Vec<Event>> = BTreeMap::new();
    for entry in table.iter().filter(|entry| entry.was_requested()) {
      answers.entry(entry.identifier()).or_default();
    }
    let names_a_companion = |source: &SourceIdentifier| *source != SourceIdentifier::primary();
    for (event, reason) in &self.given {
      if let Some(source) = reason.source_identifier().filter(names_a_companion) {
        let known = answers.entry(source).or_default();
        known.extend(is_an_answer(&Part::Companions, reason).then_some(*event));
      }
    }
    // Those that a header or an entry tells of were counted where the companions have none of the request.
    let of_the_headers = self.given.iter().map(|(_, reason)| *reason);
    let of_the_headers = of_the_headers
      .filter(|reason| is_an_answer(&Part::Headers, reason))
      .filter_map(|reason| Some((reason.source_identifier()?, reason.reason())));
    let of_the_entries = table
      .iter()
      .filter(|entry| entry.was_refused_for_a_known_cause())
      .filter_map(|entry| Some((entry.identifier(), entry.reason()?)));
    let told: Vec<(SourceIdentifier, &Reason)> = of_the_headers.chain(of_the_entries).collect();
    for (source, reason) in told {
      if answers.get(&source).is_some_and(Vec::is_empty) {
        let event = self.add_counted();
        self.counted.extend(reason.named_limit().map(|limit| (event, limit)));
        answers.insert(source, vec![event]);
      }
    }
    let failed = evidence.failed_source();
    // One that a limit of a newer version answered has that answer too, and no failure.
    self.is_contradicted |= self.given.iter().any(|(_, reason)| {
      let own = reason.source_identifier().filter(|_| reason.reason().is_a_requests());
      own.is_some() && own == failed
    });
    let mut before: Vec<Event> = Vec::new();
    for (source, answers) in answers {
      let made = self.graph.add();
      for earlier in before {
        self.graph.place(earlier, made);
      }
      for answer in &answers {
        self.graph.place(made, *answer);
      }
      self.is_contradicted |= failed == Some(source) && !answers.is_empty();
      let request = Request { made, answers };
      before = request.last().to_vec();
      self.requests.insert(source, request);
    }
    for (event, reason) in &self.given {
      let named = reason.source_identifier().and_then(|source| self.requests.get(&source));
      if let Some(request) = named {
        self.graph.place(request.made, *event);
      }
    }
  }
}
