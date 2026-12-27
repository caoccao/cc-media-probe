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

//! What can have become of a request by its entry, for `super::timeline`: the one thing that an outcome of this version
//! says, but for a failure, which can have been that of its opening or a later one, for a limit of a newer version,
//! which can have stopped it before or after it was opened, and of an outcome of a newer version any of them.

use super::report::Report;
use super::terms::{NEWER, OUTCOMES, is_a_later_limit, place_of, reason_of};

/// What became of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Fate {
  /// Its source was opened to be read.
  Opened,
  /// It was, and failed later.
  Failing,
  /// It failed at its opening, which ended the probe.
  Failed,
  /// It gave no companion, for the reason of that outcome.
  Answered(&'static str),
  /// That limit of a newer version stopped it, once its source had been opened to be read or before.
  Limited(&'static str, bool),
  /// It gave nothing, without a word of it, which only a newer version can have.
  Silent,
}

impl Fate {
  /// Whether the source was opened, which the usage counts.
  pub(super) fn was_opened(self) -> bool {
    self.can_be_read() || matches!(self, Fate::Answered("token" | "declined_after_open"))
  }

  /// Whether it was opened to be read.
  pub(super) fn can_be_read(self) -> bool {
    matches!(self, Fate::Opened | Fate::Failing | Fate::Limited(_, true))
  }

  /// Whether the request gave no companion for that reason.
  pub(super) fn gave(self, reason: (&'static str, Option<&'static str>)) -> bool {
    match self {
      Fate::Answered(outcome) => reason_of(outcome) == reason,
      Fate::Limited(limit, _) => reason_of(limit) == reason,
      _ => false,
    }
  }
}

/// The fates that the entry at that place can have had. A source that was opened once more is that of an earlier entry,
/// which was open still, so neither of the two was answered (`api.md` section 13). What an alias of a newer outcome
/// says of the other one, only its version knows. One that gave bytes was opened to be read.
pub(super) fn fates_of(report: &Report, place: usize) -> Vec<Fate> {
  let source = place.saturating_add(1);
  let outcome = report.entries[place];
  let limited = |limit| vec![Fate::Limited(limit, false), Fate::Limited(limit, true)];
  let fates = match outcome {
    "opened" => vec![Fate::Opened],
    "failed" => vec![Fate::Failing, Fate::Failed],
    limit if is_a_later_limit(limit) => limited(limit),
    NEWER => {
      let known = [Fate::Silent, Fate::Opened, Fate::Failing, Fate::Failed].into_iter();
      let answers = OUTCOMES.into_iter().skip(2).map(|(outcome, _, _)| outcome);
      let asked = answers.filter(|outcome| is_asked_for(report, source, outcome));
      let asked = asked.flat_map(|outcome| match outcome {
        limit if is_a_later_limit(limit) => limited(limit),
        _ => vec![Fate::Answered(outcome)],
      });
      known.chain(asked).collect()
    }
    _ => vec![Fate::Answered(outcome)],
  };
  let is_an_alias = report.alias.is_some_and(|(alias, _)| alias == source);
  let is_named = report
    .alias
    .is_some_and(|(alias, first)| first == source && report.entries[alias.saturating_sub(1)] == "opened");
  let gave = report.giver == Some(source);
  let is_open = |fate: &Fate| match fate {
    Fate::Answered(_) => !is_an_alias && !is_named && !gave,
    Fate::Silent | Fate::Failed | Fate::Limited(_, false) => !is_named && !gave,
    Fate::Opened | Fate::Failing | Fate::Limited(_, true) => true,
  };
  let is_known_shut = is_named && is_a_later_limit(outcome);
  let cannot_be_one = is_an_alias && !["opened", NEWER].contains(&outcome);
  let cannot_give = gave && is_an_alias && outcome != NEWER;
  if cannot_be_one || cannot_give || is_known_shut {
    return Vec::new();
  }
  fates.into_iter().filter(is_open).collect()
}

/// Whether the report has something that the answer of that outcome would give: the state of a header, a limit that
/// stopped a part, or a reason that names the source. Any other answer is one reason more that nothing needs.
fn is_asked_for(report: &Report, source: usize, outcome: &str) -> bool {
  let own = reason_of(outcome);
  let of_a_header = report
    .headers
    .iter()
    .flatten()
    .any(|header| (header.kind, header.limit) == own);
  let mut given = report.kept.iter().chain(report.firsts.values());
  of_a_header
    || own.1.is_some_and(|limit| report.stops.contains_key(&place_of(limit)))
    || given.any(|(_, named, kind, limit)| *named == Some(source) && (*kind, *limit) == own)
}
