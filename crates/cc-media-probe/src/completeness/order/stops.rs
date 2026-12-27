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

//! Which part each limit stopped first, among the events of a course (`api.md` section 5.3).
//!
//! The record pairs a limit with the part that it stopped first, so a reason of that part names it ahead of every
//! reason of another part that does, whether or not either was kept. Where the reasons that the result gives or states
//! of the paired part all came later than one of those, one more was counted ahead of them, behind the part's first
//! reason (`Course::solve`), where `super::spots` finds room for it. The review of plan revision 296 found one taken
//! where every such reason was given, and one that the fields of a header give refused. Which of all that it was,
//! `super::settle` tries.
//!
//! What a limit, a part or a reason of a newer version says of it, only that version knows. But a reason of a newer
//! kind stands where it was recorded, so that it names a limit ahead of another part's reason only where it stands
//! ahead of that one (the wider search at the review of plan revision 298, which found one taken for the other way
//! round).
//!
//! **A header can say it ahead of the companions,** whose companion the limit refused (`api.md` section 5.4), and where
//! the streams are not known, one more than those that are given. It stands behind the request that it is of, and its
//! companion has a reason of its own, one that is given or one more. Only a limit that can stop a companion has such a
//! header. The review of plan revision 299 found all three left out: a header of the work units, and one that ended for
//! the answer of a request which had not been made yet. A limit that stops a companion only once it was requested needs
//! that request too, where no reason tells of one that it answered: it was made ahead of the header, among those known
//! or behind them, and answered ahead of the next (`Course::places_of_another`). The review of plan revision 300 asked
//! for it, which read a header that ended for the bytes of a companion ahead of the first request. Only a completeness
//! or a record that is read alone has such a header: beside a source table, nothing puts another part's reason ahead of
//! the companions' first one but the reasons of a report, whose streams are known.

use std::collections::HashMap;

use super::course::{Course, Evidence};
use super::graph::Event;
use super::spots::Spot;
use crate::Limit;
use crate::completeness::constants::{AFTER_REQUEST_LIMITS, BEFORE_REQUEST_LIMITS};
use crate::completeness::{Part, PartReason, ReasonKind};

/// A limit that reasons of several parts name.
pub(super) struct Contest<'result> {
  /// The limit and the part that it stopped first by the record.
  pub(super) pair: (&'result Limit, &'result Part),
  /// The part's first reason.
  pub(super) lead: Event,
  /// The first stop, which is that one or stands behind it.
  pub(super) stop: Event,
  /// The reasons of that part that name the limit, or that can, being of a newer kind. Where it has none, one is
  /// counted already.
  pub(super) own: Vec<Event>,
  /// Those of headers whose companion the limit refused, where it stopped the companions first. A header can say so
  /// ahead of them.
  pub(super) of_a_header: Vec<Event>,
  /// One more of these, where the streams are not known.
  pub(super) of_another_header: Option<OfAHeader>,
  /// Those of other parts.
  pub(super) others: Vec<Event>,
  /// Where one more can stand.
  pub(super) another: Vec<Spot>,
}

/// The reason of a header that nothing tells of, whose companion a limit refused.
#[derive(Clone, Copy)]
pub(super) struct OfAHeader {
  pub(super) header: Event,
  /// Its companion's own, where that is none of those given.
  pub(super) own: Event,
  /// That companion's request, where the limit stops none before it was made.
  pub(super) made: Option<Event>,
  /// Whether a companion is known that the limit refused before its request.
  pub(super) is_refused: bool,
  /// The first request that the limit is known to have answered.
  pub(super) answered: Option<Event>,
}

impl Contest<'_> {
  /// The reasons of headers that can say ahead of the part's first reason that the limit stopped it.
  pub(super) fn headers(&self) -> impl Iterator<Item = Event> {
    let another = self.of_another_header.map(|another| another.header);
    self.of_a_header.iter().copied().chain(another)
  }
}

/// A reason that names a limit.
struct Naming<'result> {
  event: Event,
  /// The part that the limit stopped: its own, or the companions for a header whose companion the limit refused
  /// (`api.md` section 5.4).
  stopped: &'result Part,
  /// Whether it is that of such a header.
  is_a_headers: bool,
}

impl<'result> Naming<'result> {
  /// That of `reason`, which stands at `event`.
  fn of(event: Event, reason: &'result PartReason) -> Naming<'result> {
    let is_a_companions = matches!(reason.reason().kind(), ReasonKind::CompanionLimited);
    Naming {
      event,
      stopped: if is_a_companions {
        &Part::Companions
      } else {
        reason.part()
      },
      is_a_headers: is_a_companions && *reason.part() == Part::Headers,
    }
  }
}

impl<'result> Course<'result> {
  /// Adds the first stop of each limit of the record that reasons of several parts name.
  pub(super) fn add_stops(&mut self, evidence: &Evidence<'result>) {
    let naming = self.naming();
    for (limit, part) in evidence.record.stops() {
      let is_left_out = evidence.left_out.contains(limit);
      let is_known = !limit.is_newer() && !matches!(part, Part::Unrecognized(_)) && !is_left_out;
      let (Some(lead), Some(naming)) = (self.leads.get(part).copied(), naming.get(limit).filter(|_| is_known)) else {
        continue;
      };
      let events = |is_meant: &dyn Fn(&&Naming<'_>) -> bool| -> Vec<Event> {
        naming.iter().filter(is_meant).map(|naming| naming.event).collect()
      };
      let mut own = events(&|naming| naming.stopped == part && !naming.is_a_headers);
      own.extend(
        self
          .newer
          .iter()
          .filter(|(_, newer)| *newer == part)
          .map(|(event, _)| *event),
      );
      let others = events(&|naming| naming.stopped != part);
      if others.is_empty() {
        continue;
      }
      let of_another_header = if *part == Part::Companions && evidence.sources.is_none() {
        self.of_another_header(limit)
      } else {
        None
      };
      // The part's first reason is that of the limit, or the limit stopped it behind that one.
      let stop = if own.contains(&lead) { lead } else { self.graph.add() };
      let contest = Contest {
        pair: (limit, part),
        lead,
        stop,
        of_a_header: events(&|naming| naming.stopped == part && naming.is_a_headers),
        of_another_header,
        another: self.another(evidence, (limit, part)),
        own,
        others,
      };
      // Whichever reason it was, it came behind the part's first one, unless a header said so before.
      if contest.headers().next().is_none() {
        self.place_stop(&contest);
      }
      self.contests.push(contest);
    }
  }

  /// The reason of a header more whose companion the `limit` refused, where the headers fell short and it is one that
  /// can.
  fn of_another_header(&mut self, limit: &Limit) -> Option<OfAHeader> {
    let first = self.leads.get(&Part::Headers).copied()?;
    if !BEFORE_REQUEST_LIMITS.contains(limit) && !AFTER_REQUEST_LIMITS.contains(limit) {
      return None;
    }
    let answers = self.given.iter().map(|(_, reason)| *reason).filter(|reason| {
      let is_of_a_companion = matches!(reason.part(), Part::Companions | Part::Headers);
      let own = reason.reason();
      is_of_a_companion && *own.kind() == ReasonKind::CompanionLimited && own.limit() == Some(limit)
    });
    let answered = answers.filter_map(PartReason::source_identifier).min();
    let answered = answered.and_then(|source| self.request(source));
    let needs_a_request = !BEFORE_REQUEST_LIMITS.contains(limit);
    Some(OfAHeader {
      made: needs_a_request.then(|| self.add_behind(None)),
      header: self.add_behind(Some(first)),
      own: self.add_counted(),
      is_refused: self.has_refused(limit),
      answered,
    })
  }

  /// Adds an event that is only known to stand behind `earlier`.
  pub(super) fn add_behind(&mut self, earlier: Option<Event>) -> Event {
    let event = self.graph.add();
    if let Some(earlier) = earlier {
      self.graph.place(earlier, event);
    }
    event
  }

  /// Takes that the limit stopped its part behind the first reason of that one and ahead of the others that name it.
  pub(super) fn place_stop(&mut self, contest: &Contest<'_>) {
    self.graph.place(contest.lead, contest.stop);
    self.place_ahead(contest.stop, &contest.others);
  }

  /// Takes that `first` came before each of `others`.
  pub(super) fn place_ahead(&mut self, first: Event, others: &[Event]) {
    for other in others {
      self.graph.place(first, *other);
    }
  }

  /// The reasons that name each limit, those of an answer or a refusal that was counted among them.
  fn naming(&self) -> HashMap<&'result Limit, Vec<Naming<'result>>> {
    let mut naming: HashMap<&Limit, Vec<Naming<'_>>> = HashMap::new();
    for (event, reason) in &self.given {
      if let Some(limit) = reason.reason().named_limit() {
        naming.entry(limit).or_default().push(Naming::of(*event, reason));
      }
    }
    for (event, reason) in &self.of_the_headers {
      let is_a_companions = matches!(reason.kind(), ReasonKind::CompanionLimited);
      if let Some(limit) = reason.named_limit() {
        naming.entry(limit).or_default().push(Naming {
          event: *event,
          stopped: if is_a_companions {
            &Part::Companions
          } else {
            &Part::Headers
          },
          is_a_headers: is_a_companions,
        });
      }
    }
    for (event, limit) in &self.counted {
      naming.entry(limit).or_default().push(Naming {
        event: *event,
        stopped: &Part::Companions,
        is_a_headers: false,
      });
    }
    naming
  }
}
