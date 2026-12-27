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

//! What ended companion lookup, or can have, among the events of a course (`api.md` sections 5.5 and 13): a companion
//! that a limit refused, the failure of a source, and a limit of lookup that only its exhaustion tells.
//!
//! A companion that a limit of a newer version refused has a reference too, that of one which was requested later or
//! never (section 6.12), so such a refusal has its place among the requests. The review of plan revision 299 read one
//! whose only reference was that of a companion requested before the refusal. When such a limit is checked beside the
//! others, whether it can have room again and what a probe records as it ends, only its version knows, so the rest of
//! what is taken of a refusal is taken of the limits of this version alone.

use std::collections::HashSet;

use super::course::{Course, Evidence, Request};
use super::graph::Event;
use crate::Limit;
use crate::completeness::constants::LASTING_LIMITS;
use crate::completeness::{Part, PartReason, Reason, ReasonKind};
use crate::source::SourceIdentifier;

impl<'result> Course<'result> {
  /// Adds the companions that a limit refused before a request.
  pub(super) fn add_refusals(&mut self, evidence: &Evidence<'result>) {
    let of_the_companions = self.given.iter().filter(|(_, reason)| {
      *reason.part() == Part::Companions && reason.source_identifier().is_none() && reason.reason().refuses_a_request()
    });
    self.refusals = of_the_companions
      .filter_map(|(event, reason)| Some((reason.reason().limit()?, *event)))
      .collect();
    let of_the_headers = self
      .given
      .iter()
      .filter(|(_, reason)| *reason.part() == Part::Headers && reason.source_identifier().is_none())
      .map(|(_, reason)| reason.reason());
    let told: Vec<&Reason> = of_the_headers.chain(evidence.unrequested.iter().copied()).collect();
    for limit in told
      .into_iter()
      .filter(|reason| reason.refuses_a_request())
      .filter_map(Reason::limit)
    {
      if !self.refusals.contains_key(limit) {
        let event = self.add_counted();
        self.counted.push((event, limit));
        self.refusals.insert(limit, event);
      }
    }
    let lasts = |limit: &&Limit| LASTING_LIMITS.contains(limit);
    let (lasting, passing): (Vec<_>, Vec<_>) = self.known_refusals().partition(|(limit, _)| lasts(limit));
    self.ends.extend(lasting.iter().map(|(_, end)| *end));
    let last = self.requests.last_key_value().map(|(_, request)| request);
    for (_, end) in &lasting {
      let answered = last.into_iter().flat_map(Request::last);
      let of_a_limit = passing.iter().chain(&lasting).map(|(_, event)| event);
      for earlier in answered.chain(of_a_limit) {
        self.graph.place(*earlier, *end);
      }
    }
    // A limit that can have room again leaves room to those that never have, which only a request takes.
    if !lasting.is_empty() && evidence.sources.is_some() {
      self.is_contradicted |= last.is_none() && !passing.is_empty();
      for (request, (_, refusal)) in last
        .into_iter()
        .flat_map(|request| passing.iter().map(move |one| (request, one)))
      {
        self.graph.place(*refusal, request.made);
      }
    }
  }

  /// Adds the failure of a source, where the evidence tells of one.
  pub(super) fn add_failure(&mut self, evidence: &Evidence<'result>) {
    let failures = self
      .given
      .iter()
      .map(|(event, reason)| (*event, reason.reason()))
      .chain(self.of_the_headers.iter().copied())
      .filter(|(_, reason)| *reason.kind() == ReasonKind::SourceFailed)
      .map(|(event, _)| event);
    let mut failures: Vec<Event> = failures.collect();
    // One that failed at its opening was not read, so the companions have its reason, given or counted, which names no
    // stream: none had a header read there.
    let is_told = |(_, reason): &(Event, &PartReason)| {
      let is_a_failure = *reason.reason().kind() == ReasonKind::SourceFailed && reason.stream().is_none();
      is_a_failure && *reason.part() == Part::Companions && reason.source_identifier() == evidence.unread
    };
    if evidence.unread.is_some() && !self.given.iter().any(is_told) {
      failures.push(self.add_counted());
    }
    let failed = evidence.failed_source();
    if failures.is_empty() && evidence.unread.is_none() && failed.is_none() {
      return;
    }
    // One of the companions that names a stream is that of a header in the companion that failed (section 5.4).
    self.is_contradicted |= failed == Some(SourceIdentifier::primary())
      && self.given.iter().any(|(_, reason)| {
        let is_of_a_header = *reason.part() == Part::Companions && reason.stream().is_some();
        is_of_a_header && *reason.reason().kind() == ReasonKind::SourceFailed
      });
    let failure = self.graph.add();
    self.ends.push(failure);
    let last = self.requests.last_key_value().map(|(_, request)| request);
    let answered = last.into_iter().flat_map(Request::last);
    let refusals: Vec<Event> = self.known_refusals().map(|(_, refusal)| refusal).collect();
    for earlier in answered.chain(&refusals) {
      self.graph.place(*earlier, failure);
    }
    for later in failures {
      self.graph.place(failure, later);
    }
    let request = evidence.unread.and_then(|source| self.request(source));
    for (request, refusal) in request
      .into_iter()
      .flat_map(|request| refusals.iter().map(move |refusal| (request, refusal)))
    {
      self.graph.place(*refusal, request);
    }
  }

  /// Adds what a limit of lookup gave that only its exhaustion tells, where no sources are known: a companion refused
  /// or a request answered, either of them ahead of whatever ended lookup (the wider search at the review of plan
  /// revision 298). Beside the sources, what a limit gave is settled first (`crate::completeness::Requested`).
  pub(super) fn add_untold(&mut self, evidence: &Evidence<'result>) {
    if evidence.sources.is_some() {
      return;
    }
    let of_the_companions = self
      .given
      .iter()
      .filter(|(_, reason)| *reason.part() == Part::Companions);
    let mut told: HashSet<&Limit> = of_the_companions
      .filter_map(|(_, reason)| reason.reason().named_limit())
      .collect();
    told.extend(self.counted.iter().map(|(_, limit)| *limit));
    let is_open = self.newer.iter().any(|(_, part)| **part == Part::Companions);
    let untold = LASTING_LIMITS
      .iter()
      .filter(|limit| evidence.record.exhausted(limit) && !is_open && !told.contains(limit));
    for _ in untold {
      let event = self.add_counted();
      self.place_ahead_of_the_ends(event);
    }
  }

  /// Takes of a companion that a limit refused, or whose request it answered, for the reason at `event`, which was
  /// counted, that it came ahead of whatever ended lookup.
  pub(super) fn place_ahead_of_the_ends(&mut self, event: Event) {
    for end in &self.ends {
      self.graph.place(event, *end);
    }
  }
}
