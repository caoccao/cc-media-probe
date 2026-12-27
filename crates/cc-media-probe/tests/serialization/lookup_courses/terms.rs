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

//! What the courses and the reports are made of: the reasons, the outcomes, the limits and the states of a header,
//! those of a newer version among them.

/// A reason: its part, which for a header names its stream, the source that it names, its kind and its limit.
pub(super) type Cause = (&'static str, Option<usize>, &'static str, Option<&'static str>);

/// The limits whose counts never fall.
pub(super) const LASTING: [&str; 2] = ["companion_requests", "sources_opened"];
/// The limits of the storage.
pub(super) const STORAGE: [&str; 2] = ["working_memory", "retained_data"];
/// The outcomes of a request, but for `opened` and `failed` each with the kind and the limit of its reason.
pub(super) const OUTCOMES: [(&str, &str, Option<&str>); 11] = [
  ("opened", "", None),
  ("failed", "source_failed", None),
  ("not_found", "companion_not_found", None),
  ("declined", "companion_declined", None),
  ("declined_after_open", "companion_declined", None),
  ("token", "companion_limited", Some("working_memory")),
  ("bytes_read", "companion_limited", Some("bytes_read")),
  ("companion_requests", "companion_limited", Some("companion_requests")),
  ("sources_opened", "companion_limited", Some("sources_opened")),
  (LATER_LIMIT, "companion_limited", Some(LATER_LIMIT)),
  (OTHER_LIMIT, "companion_limited", Some(OTHER_LIMIT)),
];
/// The headers of the two streams.
pub(super) const HEADERS: [&str; 2] = ["headers 0", "headers 1"];
/// The companions' reasons of a header of each stream that lies in one, a second one of the stream among them.
pub(super) const IN_COMPANIONS: [&str; 2] = ["companions 0", "companions 1"];
/// Every way in which the search for a header can have gone.
pub(super) const SEARCHES: [Search; 3] = [Search::None, Search::Began, Search::GaveFields];
/// Two limits, a kind of reason and a part of a newer version. What such a limit stops, it stops at any time, and what
/// such a reason or a reason of such a part says, only its version knows.
pub(super) const LATER_LIMIT: &str = "future_limit";
pub(super) const OTHER_LIMIT: &str = "other_limit";
pub(super) const LATER_LIMITS: [&str; 2] = [LATER_LIMIT, OTHER_LIMIT];
pub(super) const LATER_KIND: &str = "future_kind";
pub(super) const LATER_PART: &str = "future_part";
/// A limit that stops a part and never a companion.
pub(super) const OF_NO_COMPANION: &str = "work_units";
/// A kind of reason of a structure, which gave its bytes.
pub(super) const OF_A_STRUCTURE: &str = "damaged_structure";
/// An outcome of a newer version, of which nothing is known.
pub(super) const NEWER: &str = "future_outcome";
/// The limits of the record in their order.
pub(super) const LIMITS: [&str; 8] = [
  "bytes_read",
  "working_memory",
  "retained_data",
  OF_NO_COMPANION,
  "companion_requests",
  "sources_opened",
  LATER_LIMIT,
  OTHER_LIMIT,
];

/// The kind and the limit of that outcome's reason.
pub(super) fn reason_of(outcome: &str) -> (&'static str, Option<&'static str>) {
  let (_, kind, limit) = OUTCOMES.into_iter().find(|(name, _, _)| *name == outcome).unwrap();
  (kind, limit)
}

/// The place of the limit in the record.
pub(super) fn place_of(limit: &str) -> usize {
  LIMITS.iter().position(|name| *name == limit).unwrap()
}

/// Whether the limit is one of a newer version.
pub(super) fn is_a_later_limit(limit: &str) -> bool {
  LATER_LIMITS.contains(&limit)
}

/// How far the search for a header went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Search {
  /// No companion was opened for one that lies in a companion which gave none, and otherwise no field was read.
  None,
  /// It began in a companion ahead of the one that gave none, and no field was read.
  Began,
  /// Fields were read, which the report does not hold.
  GaveFields,
}

/// What the state of a header holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct Header {
  pub(super) kind: &'static str,
  pub(super) limit: Option<&'static str>,
  pub(super) search: Search,
}

/// What became of the probed file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Input {
  #[default]
  Opened,
  Failed,
  /// One of the two, by an outcome of a newer version.
  Newer,
}

impl Header {
  /// Whether the limit can have refused the fields of the header for a reason beside its own: one of the storage, which
  /// says so by the state itself where the retained data is its own.
  pub(super) fn can_lose_its_fields_to(self, limit: &str) -> bool {
    let is_told = self.kind == "limit_exhausted" && (self.limit == Some("retained_data") || self.limit == Some(limit));
    self.search == Search::GaveFields && STORAGE.contains(&limit) && !is_told
  }
}

/// The reasons of the header of another stream than the two, which what was established alone can count.
pub(super) const OF_ANOTHER_HEADER: &str = "headers 2";

/// Whether the part is the headers' of one stream.
pub(super) fn is_of_a_header(part: &str) -> bool {
  HEADERS.contains(&part) || part == OF_ANOTHER_HEADER
}

/// Whether only a newer version knows what the reason says.
pub(super) fn is_later((part, _, kind, limit): &Cause) -> bool {
  limit.is_some_and(is_a_later_limit) || *kind == LATER_KIND || *part == LATER_PART
}
