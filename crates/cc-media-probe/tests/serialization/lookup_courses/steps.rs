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

//! `Step`, what a probe meets, one thing after another, and every one of them.

use super::terms::{
  IN_COMPANIONS, LASTING, LATER_KIND, LATER_LIMIT, LATER_PART, OTHER_LIMIT, OUTCOMES, SEARCHES, STORAGE, Search,
};

/// One thing that a probe meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
  /// A companion without a name.
  Nameless,
  /// One that the limit refused before its request.
  Refused(&'static str),
  /// One that was requested, with that outcome, the limit of a resolver's answer, `token` for the working memory that
  /// could not hold the identity token of its source, or `failed` for one whose source failed at its opening.
  Requested(&'static str),
  /// The end of the companion of the request at that place, which was opened, or a limit inside it, for that part.
  Cut(&'static str, usize, Option<&'static str>),
  /// A limit of a newer version stopped what was read of the companion of the request at that place, which was opened.
  Limited(usize),
  /// A reason that only a newer version knows, by its kind or its part, of the companion of the request at that place.
  Unknown(&'static str, usize, &'static str),
  /// The failure of the companion of the request at that place, which was opened, with its reason of that part or,
  /// where it had been read as far as it is, with none.
  Failed(usize, Option<&'static str>),
  /// The failure of the probed file, with its reason of that part.
  InputFailed(&'static str),
  /// The end of the search for the header of the next stream, in the probed file or in the companion of the request at
  /// that place, or a limit there.
  Header(Option<usize>, Option<&'static str>, Search),
  /// The header of the next stream lies in a companion that the limit refused before its request.
  HeaderRefused(&'static str, Search),
  /// It lies in the companion of the request at that place, which gave none.
  HeaderUnanswered(usize, Search),
  /// The limit refused the fields of the last header, which gave some.
  HeaderLost(&'static str),
  /// The end of the walk in the probed file, or a limit there, after which the companions that it did not come to are
  /// missing (`docs/design/limits.md`, "The walk's storage").
  Stopped(Option<&'static str>),
  /// The external reference of a companion before, which the limit left out, then or as the report was built, or of the
  /// one after, whose request was not answered yet.
  Omitted(&'static str),
  /// What stopped discovery in the probed file: its end, or a limit, which can have left out a reference of its own.
  Elsewhere(Option<&'static str>),
}

impl Step {
  /// The limit that it meets, if any, those of the answers among them.
  pub(super) fn limit(self) -> Option<&'static str> {
    match self {
      Step::Requested(outcome) => OUTCOMES.iter().find(|(own, _, _)| *own == outcome)?.2,
      Step::Refused(limit) | Step::HeaderRefused(limit, _) | Step::HeaderLost(limit) | Step::Omitted(limit) => {
        Some(limit)
      }
      Step::Cut(_, _, limit) | Step::Header(_, limit, _) | Step::Stopped(limit) | Step::Elsewhere(limit) => limit,
      Step::Limited(_) => Some(LATER_LIMIT),
      _ => None,
    }
  }

  /// The place of the request that it speaks of, if any.
  pub(super) fn place(self) -> Option<usize> {
    match self {
      Step::Cut(_, place, _) | Step::Limited(place) | Step::Unknown(_, place, _) | Step::Failed(place, _) => {
        Some(place)
      }
      Step::HeaderUnanswered(place, _) => Some(place),
      Step::Header(place, _, _) => place,
      _ => None,
    }
  }
}

/// Every step, those in a companion for as many requests.
pub(super) fn steps(places: usize) -> Vec<Step> {
  let limits = [
    None,
    Some("bytes_read"),
    Some("working_memory"),
    Some("retained_data"),
    Some(LATER_LIMIT),
  ];
  let refused = LASTING.iter().chain(&STORAGE).chain(&[LATER_LIMIT]);
  let refused = refused.map(|limit| Step::Refused(limit));
  // The other limit of a newer version and what else stops no companion take the place of one here (`super::search`).
  let requested = OUTCOMES.iter().filter(|(outcome, _, _)| *outcome != OTHER_LIMIT);
  let requested = requested.map(|(outcome, _, _)| Step::Requested(outcome));
  let inside = (0..places).flat_map(|place| {
    let cut = limits.map(|limit| Step::Cut("companions", place, limit));
    let failed = [None, Some("companions"), Some("timing"), Some(IN_COMPANIONS[0])];
    let failed = failed.map(|told| Step::Failed(place, told));
    let of_a_second_header = IN_COMPANIONS.into_iter().flat_map(move |part| {
      [None, Some("bytes_read"), Some("working_memory")].map(|limit| Step::Cut(part, place, limit))
    });
    let unknown = [
      ("timing", LATER_KIND),
      ("discovery", LATER_KIND),
      (LATER_PART, "truncated_input"),
    ];
    let unknown = unknown.map(|(part, kind)| Step::Unknown(part, place, kind));
    let later = of_a_second_header.chain(unknown).chain([Step::Limited(place)]);
    let of_the_timing = limits.map(|limit| Step::Cut("timing", place, limit));
    let of_a_header = [None, Some("working_memory")].map(|limit| Step::Header(Some(place), limit, Search::None));
    let read = cut.into_iter().chain(of_the_timing).chain(of_a_header);
    let unanswered = SEARCHES.map(|search| Step::HeaderUnanswered(place, search));
    read.chain(failed).chain(unanswered).chain(later)
  });
  let of_the_input = [None, Some("working_memory")].into_iter();
  let of_the_input =
    of_the_input.flat_map(|limit| [Search::None, Search::GaveFields].map(|search| Step::Header(None, limit, search)));
  let unread = LASTING.into_iter().chain(STORAGE).chain([LATER_LIMIT]);
  let unread = unread.flat_map(|limit| SEARCHES.map(|search| Step::HeaderRefused(limit, search)));
  std::iter::once(Step::Nameless)
    .chain(refused)
    .chain(requested)
    .chain(inside)
    .chain(limits.map(Step::Stopped))
    .chain(STORAGE.map(Step::Omitted))
    .chain(limits.map(Step::Elsewhere))
    .chain(["companions", "timing"].map(Step::InputFailed))
    .chain(of_the_input)
    .chain(unread)
    .chain(STORAGE.map(Step::HeaderLost))
    .collect()
}
