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

//! The report of a course as another probe could have given it that did the same: a newer version, of which this one
//! knows less, or one that met another limit where nothing depends on which.

use super::course::Choice;
use super::report::Report;
use super::terms::{
  Cause, IN_COMPANIONS, Input, LATER_KIND, LATER_LIMIT, NEWER, OF_A_STRUCTURE, OF_NO_COMPANION, OTHER_LIMIT, place_of,
};

/// Changes each reason that the report gives.
fn change_the_reasons(report: &mut Report, change: impl Fn(&mut Cause)) {
  for cause in report.kept.iter_mut().chain(report.firsts.values_mut()) {
    change(cause);
  }
}

/// Whether two headers in the companions, or one twice, ended for one cause, so that only their sources tell them
/// apart.
fn has_two_of_a_header(report: &Report) -> bool {
  let given = || report.kept.iter().chain(report.firsts.values());
  let ended = given().filter(|cause| IN_COMPANIONS.contains(&cause.0));
  ended.clone().any(|one| {
    let same = |other: &&Cause| (one.0, one.2, one.3) == (other.0, other.2, other.3) && one.1 != other.1;
    ended.clone().any(|other| same(&other))
  })
}

/// The report with other limits and reasons that say the same of its course: now and then a limit that stops no
/// companion where no request was answered by the one that it takes the place of, a damaged structure where a companion
/// had ended, which gave its bytes, and no source where a header had ended in one, which names its stream.
pub(super) fn another(report: &Report, choice: &mut Choice) -> Report {
  let mut other = report.clone();
  let is_an_answer = other.entries.contains(&"bytes_read") || other.stops.contains_key(&place_of(OF_NO_COMPANION));
  if choice.below(4) == 0 && !is_an_answer {
    rename(&mut other, "bytes_read", OF_NO_COMPANION);
  }
  if choice.below(4) == 0 {
    change_the_reasons(&mut other, |cause| {
      let is_of_a_companion = cause.1 > Some(0) && ["companions", "timing"].contains(&cause.0);
      if is_of_a_companion && cause.2 == "truncated_input" {
        cause.2 = OF_A_STRUCTURE;
      }
    });
  }
  if choice.below(4) == 0 && !has_two_of_a_header(&other) {
    change_the_reasons(&mut other, |cause| {
      if IN_COMPANIONS.contains(&cause.0) && cause.2 != "source_failed" {
        cause.1 = None;
      }
    });
  }
  other
}

/// The report as a newer version could have written it, which this one knows less of: one entry or more of another
/// outcome, that of the probed file among them, each of which can have said how many bytes it gave, limits and a kind
/// of reason of that version, and a failure that names no source. The companions name the one whose failure kept it
/// from being read (section 5.5).
pub(super) fn newer(report: &Report, choice: &mut Choice) -> Report {
  let mut newer = another(report, choice);
  let opened = newer.entries.iter().rposition(|entry| *entry == "opened");
  if choice.below(4) == 0 {
    newer.giver = opened.map(|place| place.saturating_add(1));
  }
  let own = ["bytes_read", "companion_requests", "sources_opened"];
  for later in [LATER_LIMIT, OTHER_LIMIT] {
    if choice.below(4) == 0 {
      rename(&mut newer, own[choice.below(own.len())], later);
    }
  }
  if choice.below(4) == 0 {
    change_the_reasons(&mut newer, |cause| {
      if cause.0 == "timing" && cause.2 == "truncated_input" {
        cause.2 = LATER_KIND;
      }
    });
  }
  if !newer.entries.is_empty() {
    let place = choice.below(newer.entries.len());
    let share = choice.below(3);
    for (own, entry) in newer.entries.iter_mut().enumerate() {
      if own == place || (share > 0 && choice.below(share) == 0) {
        *entry = NEWER;
      }
    }
  }
  // One that was opened or that failed can have been opened once more, as an earlier one that was, which then gave what
  // was read of it.
  let was_open = |place: &usize| report.entries[*place] == "opened";
  let was_found = |place: &usize| was_open(place) || report.entries[*place] == "failed";
  let again = (1..newer.entries.len()).rfind(|place| was_found(place) && newer.entries[*place] == NEWER);
  if let Some(again) = again.filter(|_| choice.below(2) == 0)
    && let Some(first) = (0..again).find(was_open)
  {
    newer.alias = Some((again.saturating_add(1), first.saturating_add(1)));
    newer.dry = newer
      .alias
      .map(|(again, _)| again)
      .filter(|again| newer.giver != Some(*again));
  }
  if choice.below(4) == 0 {
    newer.input = Input::Newer;
  }
  if choice.below(2) == 0 {
    change_the_reasons(&mut newer, |cause| {
      if cause.0 != "companions" && cause.2 == "source_failed" {
        cause.1 = None;
      }
    });
  }
  newer
}

/// Has the limit `to` instead of `from`, wherever the report names it, unless it has that one already.
fn rename(report: &mut Report, from: &'static str, to: &'static str) {
  if report.stops.contains_key(&place_of(to)) {
    return;
  }
  let Some(part) = report.stops.remove(&place_of(from)) else {
    return;
  };
  report.stops.insert(place_of(to), part);
  for entry in report.entries.iter_mut().filter(|entry| **entry == from) {
    *entry = to;
  }
  let of_the_headers = report.headers.iter_mut().flatten().map(|header| &mut header.limit);
  for own in of_the_headers {
    *own = own.map(|own| if own == from { to } else { own });
  }
  change_the_reasons(report, |cause| {
    cause.3 = cause.3.map(|own| if own == from { to } else { own });
  });
}
