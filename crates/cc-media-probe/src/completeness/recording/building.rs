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

//! The completeness of a report and the fixed-size record of a report or an error, from what a walk recorded (plan
//! sections 7.5 and 8.3; `json-output.md` section 7.2). The report keeps the list of reasons in the order recorded,
//! within the retained data, and the record each part's first reason, with the reasons that the retained data could
//! not hold counted.

use super::Shortfalls;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::completeness::{Completeness, Statuses};
use crate::completeness::{LimitRecord, Omitted};
use crate::input::Budget;

impl Shortfalls {
  /// The completeness of a report of `statuses`, which keeps the list of reasons: reserved at exactly the reasons
  /// kept, which move into it with their texts, and counted with them where it cannot be reserved, beside the limit
  /// that refused it. The record counts `omitted_diagnostics`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn completeness(
    &mut self,
    budget: &mut Budget,
    statuses: Statuses,
    omitted_diagnostics: u64,
  ) -> Completeness {
    let reasons = match budget.try_list(self.kept()) {
      Ok(mut list) => {
        self.hand_over(&mut list);
        list
      }
      Err(limit) => {
        self.omit_reasons(budget, &limit);
        Vec::new()
      }
    };
    Completeness::new(statuses, reasons, self.record(budget, omitted_diagnostics))
  }

  /// The fixed-size record: the first reason of each part, which holds no detail, the limits that `budget` exhausted
  /// with the part that each stopped first, in the limits' order, and the counts of what was not kept,
  /// `omitted_diagnostics` among them. An error before the stream inventory keeps it alone, and its reasons were
  /// pending, neither charged nor counted, as the review of plan Phase 3, task 7, asked (`api.md` section 10.2); a
  /// first reason that names a stream names none there, since the error's observations hold no stream, as the
  /// maintainer chose at the third review of plan Phase 3, task 14.
  pub(crate) fn record(&self, budget: &Budget, omitted_diagnostics: u64) -> LimitRecord {
    let named = self.reached_inventory();
    let first_reasons = self
      .first_reasons()
      .map(|first| first.clone().in_stream(first.stream().filter(|_| named)))
      .collect();
    let exhausted = budget.exhausted();
    let mut stopped = self.stopped().to_vec();
    stopped.sort_by_key(|(limit, _)| exhausted.iter().position(|known| known == limit));
    let omitted = Omitted {
      diagnostics: omitted_diagnostics,
      declarations: self.omitted_declarations(),
      reasons: self.omitted_reasons(),
      references: self.omitted_references(),
    };
    LimitRecord::new(exhausted, stopped, first_reasons, omitted)
  }
}
