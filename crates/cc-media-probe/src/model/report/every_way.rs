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

//! What every way has in which the requests of a report can have ended (`super::lookup`), asked ahead of them all, so
//! that what contradicts it is refused however many ways there are (`json-output.md` section 7.2). Reading takes a
//! result for which it leaves some untried, and the review of plan revision 300 read results so that nothing can have
//! given.
//!
//! Each question leaves out what the ways differ in, so that it asks less than each of them does. So it refuses no
//! report that one of them explains.

use std::collections::HashSet;

use super::header_reasons::header_reasons_not_kept;
use super::lookup::Lookup;
use crate::Limit;
use crate::completeness::{
  Course, Evidence, Reason, Tries, headers_of_the_unrequested, lasting_causes, of_the_unrequested, omitted_at_least,
};
use crate::source::Openings;

/// Whether every way has the cause: one that no request can have given. Which request gave the answer that a header
/// needs, or whether a limit refused its companion, is what the ways differ in.
fn is_of_every_way(cause: &Reason) -> bool {
  !cause.is_a_requests()
}

impl Lookup<'_> {
  /// The evidence of what every way has.
  fn of_every_way(&self) -> Evidence<'_> {
    let completeness = &self.report.completeness;
    let given = of_the_unrequested(completeness).chain(headers_of_the_unrequested(completeness));
    let of_the_headers = self
      .of_the_headers
      .iter()
      .copied()
      .filter(|cause| is_of_every_way(cause));
    let mut evidence = self.evidence(&[]);
    evidence.unrequested = given.chain(of_the_headers).collect();
    evidence
  }

  /// Whether the events that every way has can have come in some order.
  pub(super) fn is_in_order(&self) -> bool {
    let mut evidence = self.of_every_way();
    if let Some(streams) = &mut evidence.streams {
      streams.counted.retain(|(_, reason)| is_of_every_way(reason));
    }
    let openings = Openings::of(&self.sources, &self.report.usage, self.told, None);
    openings.is_some_and(|openings| openings.can_be_in_order(&evidence))
  }

  /// Whether the report counts as many reasons as it lacks in every way: those that its entries, its headers and its
  /// companions have, and those that the order of all that it gives needs beside them. Each cause that a way needs is
  /// taken for that of a companion which was refused, since whichever request gave it instead, it has one reason of the
  /// companions. A limit that such a cause or the state of a header names can have stopped its part first by that, so
  /// nothing is asked of when it did.
  ///
  /// The review of plan revision 300 read a count that lacked the answer which a header's reason had named, beside
  /// eight limits of a newer version, and the check of revision 301 one that lacked what the order needed.
  pub(super) fn counts_enough(&self) -> bool {
    let completeness = &self.report.completeness;
    let of_the_states = header_reasons_not_kept(self.report);
    let of_the_states = of_the_states.iter().map(|(_, reason)| *reason);
    let named: HashSet<&Limit> = of_the_states
      .chain(self.refused.iter().copied())
      .filter_map(Reason::named_limit)
      .collect();
    let mut tries = Tries::of(completeness.reasons().len().saturating_add(self.sources.len()));
    self.left_open().iter().any(|(causes, finder)| {
      let lasting = lasting_causes(&self.evidence(causes));
      let mut stated = self.stated(self.counted(causes, &lasting), *finder);
      let of_these = causes.iter().chain(&lasting).filter_map(Reason::named_limit);
      let evidence = Evidence {
        streams: None,
        left_out: named.iter().copied().chain(of_these).collect(),
        ..self.of_every_way()
      };
      Course::of(&evidence).solve(&evidence, &mut tries, &mut |ahead| {
        stated.counted = ahead.clone();
        omitted_at_least(completeness, &stated) <= completeness.record().omitted_reasons()
      })
    })
  }
}
