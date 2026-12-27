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

//! The reasons of the headers among the events of a course (`api.md` section 5.4).
//!
//! - **The state of a header** holds the reason that ended its search, whether or not that was kept, so each has a
//!   place in the order: behind the first reason of the headers, and ahead of the one that says that the report could
//!   not keep the fields of that header. The review of plan revision 296 found one that was counted without a place, so
//!   that lookup went on behind a header that a failed source had ended.
//! - **One that lies in a companion which gave none** ended behind the request for it.
//! - **One that was searched for in a companion** ended behind the request for that one, so that a companion requested
//!   later did not serve it, as that review asked. So did one whose reason is of the companions and names a stream, but
//!   no source (`Course::add_headers_of_the_companions`; the review of plan revision 300).

use std::collections::HashMap;

use super::course::{Course, Evidence};
use super::graph::Event;
use crate::completeness::{Cause, Part, Reason, ReasonKind};
use crate::source::{Need, SourceIdentifier, first_answers, needed_by};

impl<'result> Course<'result> {
  /// Adds the reason of each header that was counted, and places those of the headers behind the companions that they
  /// were searched for in.
  pub(super) fn add_headers(&mut self, evidence: &Evidence<'result>) {
    let Some(streams) = &evidence.streams else {
      return;
    };
    let mut own: HashMap<usize, Event> = HashMap::new();
    for (event, reason) in self.given.iter().filter(|(_, reason)| *reason.part() == Part::Headers) {
      if let Some(stream) = reason.stream() {
        own.entry(stream).or_insert(*event);
      }
    }
    let first = self.leads.get(&Part::Headers).copied();
    let answered = if streams.counted.is_empty() {
      HashMap::new()
    } else {
      first_answers(evidence.sources.unwrap_or_default())
    };
    for (stream, reason) in &streams.counted {
      let event = self.add_behind(first);
      // What a reason of a newer version records beside others of the stream, only its version knows.
      if reason.is_newer() {
        own.entry(*stream).or_insert(event);
      } else if let Some(later) = own.insert(*stream, event) {
        self.graph.place(event, later);
      }
      if let Some(request) = self.request_answered_by(&answered, reason) {
        self.graph.place(request, event);
      }
      self.of_the_headers.push((event, reason));
    }
    for (stream, need) in &streams.searched {
      let served = evidence.reading.and_then(|reading| match need {
        Need::Nothing => None,
        Need::Searched => reading.searched,
        Need::Part => reading.parted,
      });
      let request = served.and_then(|source| self.request(source));
      if let (Some(request), Some(event)) = (request, own.get(stream)) {
        self.graph.place(request, *event);
      }
    }
    self.headers = own;
  }

  /// Places each reason of the companions that names a stream and no source behind the request of the companion in
  /// which that header lies: the first that can have served it by the reading of the sources, or without one the first
  /// that can have been opened.
  pub(super) fn add_headers_of_the_companions(&mut self, evidence: &Evidence<'result>) {
    let mut first = None;
    for (event, reason) in &self.given {
      let source = match (needed_by(reason), evidence.reading) {
        (Need::Nothing, _) => continue,
        (Need::Searched, Some(reading)) => reading.searched,
        (Need::Part, Some(reading)) => reading.parted,
        (_, None) => {
          // All these headers can share the earliest opening. Find it once for this choice of answers.
          let earlier = first.get_or_insert_with(|| self.ahead_of_the_first_open());
          for before in earlier.iter() {
            self.graph.place(*before, *event);
          }
          continue;
        }
      };
      if let Some(request) = source.and_then(|source| self.request(source)) {
        self.graph.place(request, *event);
      }
    }
  }

  /// What the first companion that can have been opened stands behind where no table tells which were: its own request,
  /// where that is known, or all that is known of the one before it. The requests take their numbers in order, so it is
  /// the first one whose answer is not known.
  fn ahead_of_the_first_open(&self) -> Vec<Event> {
    let (mut last, mut next) = (Vec::new(), SourceIdentifier::primary().next());
    for (source, request) in &self.requests {
      if *source != next {
        break;
      }
      last = request.last().to_vec();
      if !request.was_answered() {
        break;
      }
      next = source.next();
    }
    last
  }

  /// The first request that gave no companion for that reason of a header, by the `answered` ones, where no companion
  /// is known that was refused for it before a request.
  fn request_answered_by(&self, answered: &HashMap<Cause<'_>, SourceIdentifier>, reason: &Reason) -> Option<Event> {
    let was_refused =
      *reason.kind() == ReasonKind::CompanionLimited && reason.limit().is_some_and(|limit| self.has_refused(limit));
    let first = answered
      .get(&reason.stated_cause())
      .filter(|_| reason.is_a_requests() && !was_refused);
    self.request(*first?)
  }
}
