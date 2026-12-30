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

//! What a report must have omitted of its companions' reasons (`api.md` sections 5.3, 5.4 and 13; `json-output.md`
//! section 7.2), as the review of plan revision 283 asked, which read two reports whose omitted reasons no probe can
//! have had, and one that omitted a reason fewer than its companions had: a companion that a resolver declined, and one
//! that the retained data refused, whose reference that limit left out too. So each combination of what the entries,
//! the headers and the references of a report say of its companions is held against the fewest reasons that a search
//! over every reason finds, as `shared_reasons.rs` holds what the other parts leave open. The working memory refuses a
//! companion as the retained data does, before its request too since the review of plan revision 284. A report that
//! names a cause of a companion never requested beside no reference of it is refused with any count, as the same review
//! asked (`companion_references.rs`), and one that counts such a reference has a reason of the companions for it, as
//! the review of plan revision 285 asked.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::{HeaderStatus, Reason};
use serde_json::{Value, json};

use crate::companion_lookup::{LOOKUP, reads_or_says};
use crate::fixtures::{primary_source, stream, with, with_sources, without};
use crate::later_formats::{object_file, object_file_entry, reads, report_of, requested, title_set};
use crate::shared_reasons::{as_set, fewest_of, hold_to_the_fewest};

const RETAINED_DATA: &str = "retained_data";
const WORKING_MEMORY: &str = "working_memory";
const COMPANION_REQUESTS: &str = "companion_requests";
/// The limits that refuse a companion here: before its request each of them, and after it all but the retained data.
const REFUSING: [&str; 3] = [WORKING_MEMORY, RETAINED_DATA, COMPANION_REQUESTS];

/// Why a part fell short, as far as the companions tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
  /// A limit that refused a companion, before its request or after it.
  Refused(&'static str),
  /// A resolver that declined the companion's request.
  Declined,
  /// A companion for which no name could be built.
  Nameless,
  /// A limit that stopped the part itself, or kept a reference from being stored.
  Exhausted(&'static str),
  /// Whatever names no limit and no companion.
  Other,
}

impl Cause {
  fn names(self, limit: &str) -> bool {
    matches!(self, Cause::Refused(named) | Cause::Exhausted(named) if named == limit)
  }

  fn json(self) -> Value {
    match self {
      Cause::Refused(limit) => json!({ "kind": "companion_limited", "limit": limit }),
      Cause::Declined => json!({ "kind": "companion_declined" }),
      Cause::Nameless => json!({ "kind": "companion_name_unavailable" }),
      Cause::Exhausted(limit) => json!({ "kind": "limit_exhausted", "limit": limit }),
      Cause::Other => json!({ "kind": "truncated_input" }),
    }
  }
}

/// A reason that a report can have omitted. A `source` is that of the request that gave no companion.
#[derive(Clone, Copy)]
struct Omitted {
  part: &'static str,
  stream: Option<usize>,
  source: bool,
  cause: Cause,
}

/// What a report leaves open of its companions and beside them.
#[derive(Clone, Copy, Debug)]
struct Open {
  /// Why the one request that gave no companion did not.
  request: Option<Cause>,
  /// Why the companion of each of two headers was not read.
  headers: [Option<Cause>; 2],
  /// Whether a companion with a name is expected that no entry requested, and one without a name.
  expected: [bool; 2],
  /// Whether an external reference was not kept, and whether a program lacks its map.
  lacking: [bool; 2],
  /// Whether the reference of the companion that was opened is listed.
  lists_the_opened: bool,
  /// The part that the retained data stopped first, where it stopped one.
  retained_data: Option<&'static str>,
  /// Whether the companion requests stopped the companions, and whether the working memory did.
  companion_requests: bool,
  working_memory: bool,
}

impl Open {
  /// Every combination that the records of a report allow. The two headers differ in nothing but their order, so each
  /// pair of causes stands once.
  fn all() -> Vec<Open> {
    let of_a_header = REFUSING.map(|limit| Some(Cause::Refused(limit)));
    let of_a_header: Vec<Option<Cause>> = of_a_header
      .into_iter()
      .chain([None, Some(Cause::Declined), Some(Cause::Nameless)])
      .collect();
    let pairs = of_a_header.iter().enumerate();
    let headers: Vec<[Option<Cause>; 2]> = pairs
      .flat_map(|(position, one)| of_a_header[position..].iter().map(|other| [*one, *other]))
      .collect();
    let of_a_request = [WORKING_MEMORY, COMPANION_REQUESTS].map(|limit| Some(Cause::Refused(limit)));
    let flags = [[false, false], [false, true], [true, false], [true, true]];
    let mut all = Vec::new();
    for request in of_a_request.into_iter().chain([None, Some(Cause::Declined)]) {
      for headers in headers.iter().copied() {
        for (expected, lacking) in flags.iter().flat_map(|one| flags.map(|other| (*one, other))) {
          for retained_data in [None, Some("companions"), Some("discovery"), Some("headers")] {
            let stops = flags
              .iter()
              .flat_map(|stops| [false, true].map(|listed| (*stops, listed)));
            all.extend(
              stops.map(|([companion_requests, working_memory], lists_the_opened)| Open {
                request,
                headers,
                expected,
                lacking,
                lists_the_opened,
                retained_data,
                companion_requests,
                working_memory,
              }),
            );
          }
        }
      }
    }
    all.retain(Open::is_possible);
    all
  }

  /// Whether that limit stopped a part.
  fn stopped(&self, limit: &str) -> bool {
    match limit {
      RETAINED_DATA => self.retained_data.is_some(),
      WORKING_MEMORY => self.working_memory,
      _ => self.companion_requests,
    }
  }

  /// Whether a request gave the cause of each header that says so, and each limit that a record names, or that kept a
  /// reference from being stored or refused the listed companion that was not requested, stopped a part.
  fn is_possible(&self) -> bool {
    let causes = || self.headers.iter().chain([&self.request]).flatten();
    let declined = self.headers.contains(&Some(Cause::Declined));
    (!declined || self.request == Some(Cause::Declined))
      && REFUSING
        .iter()
        .all(|limit| self.stopped(limit) || !causes().any(|cause| cause.names(limit)))
      && (!self.lacking[0] || self.stopped(RETAINED_DATA) || self.stopped(WORKING_MEMORY))
      && (!self.expected[0] || REFUSING.iter().any(|limit| self.stopped(limit)))
  }

  /// Whether a request was made after the storage refused the companion of a header, where the companion requests
  /// refused one for good, whose count had room before (`companion_refusals.rs`). They did where they stopped the
  /// companions and no request met them, which the record alone tells too (the review of plan revision 291). The first
  /// reason of the companions is that of the opened one, which was requested before either.
  fn asked_between(&self) -> bool {
    let refused = |limit: &'static str| {
      let own = Some(Cause::Refused(limit));
      self.request != own && self.headers.contains(&own)
    };
    self.request.is_some() || !self.ended_lookup() || !(refused(RETAINED_DATA) || refused(WORKING_MEMORY))
  }

  /// Whether the companion requests refused a companion for good, by their exhausted limit, which no request met.
  fn ended_lookup(&self) -> bool {
    self.companion_requests && self.request != Some(Cause::Refused(COMPANION_REQUESTS))
  }

  /// How many companions that a header or the exhausted companion requests say were never requested have no reference
  /// of their kind in the list. That of the opened one is none of them, since the first reason of the companions, which
  /// tells what lies in it, came before each refusal.
  fn references_lacking(&self) -> u8 {
    let says = |is_meant: &dyn Fn(Cause) -> bool| {
      let own = |cause: &Cause| is_meant(*cause) && self.request != Some(*cause);
      self.headers.iter().flatten().any(own)
    };
    let refused = self.ended_lookup() || says(&|cause| matches!(cause, Cause::Refused(_)));
    let nameless = says(&|cause| cause == Cause::Nameless);
    u8::from(refused && !self.expected[0]).saturating_add(u8::from(nameless && !self.expected[1]))
  }

  /// Whether each of them can be the reference that was not kept, which stands for one companion.
  fn has_its_references(&self) -> bool {
    self.references_lacking() <= u8::from(self.lacking[0])
  }

  /// For each thing that is open, in the same order for every reason, whether the reason gives it.
  fn given_by(&self, reason: Omitted) -> Vec<bool> {
    let of_the_companions = |cause: Cause| reason.part == "companions" && reason.cause == cause;
    let unrequested = reason.part == "companions" && !reason.source;
    let mut given = Vec::new();
    given.extend(self.request.map(|cause| of_the_companions(cause) && reason.source));
    for (stream, cause) in self.headers.iter().enumerate() {
      if let Some(cause) = *cause {
        given.push(reason.part == "headers" && reason.stream == Some(stream) && reason.cause == cause);
        // The companions have the same cause: the request's own where it gave the header's, and one of no request else.
        given.push(of_the_companions(cause) && (!reason.source || self.request == Some(cause)));
      }
    }
    let [named, nameless] = self.expected;
    let [reference, map] = self.lacking;
    given.extend(named.then_some(unrequested && matches!(reason.cause, Cause::Refused(_))));
    given.extend(nameless.then_some(unrequested && reason.cause == Cause::Nameless));
    // The reference is a companion's where a companion lacks its own, and any part's that finds one otherwise.
    let of_its_part = if self.references_lacking() > 0 {
      unrequested
    } else {
      reason.part != "headers"
    };
    given.extend(reference.then_some(of_its_part && matches!(reason.cause, Cause::Exhausted(_))));
    given.extend(map.then_some(reason.part == "discovery" && reason.stream.is_none()));
    // The limit that refused a companion stopped the companions, and not the headers that the companion held.
    let stopped_the_headers = reason.cause == Cause::Exhausted(RETAINED_DATA);
    given.extend(self.retained_data.map(|part| {
      reason.part == part && reason.cause.names(RETAINED_DATA) && (part != "headers" || stopped_the_headers)
    }));
    given.extend(
      [COMPANION_REQUESTS, WORKING_MEMORY]
        .into_iter()
        .filter(|limit| self.stopped(limit))
        .map(|limit| reason.part == "companions" && reason.cause.names(limit)),
    );
    given
  }

  /// The fewest reasons that give everything that is open, among all that a probe can record.
  fn fewest(&self) -> usize {
    let [memory, retained, requests] = REFUSING.map(Cause::Refused);
    let exhausted = [Cause::Exhausted(RETAINED_DATA), Cause::Exhausted(WORKING_MEMORY)];
    let reason = |part, stream, source, cause| Omitted {
      part,
      stream,
      source,
      cause,
    };
    let of_the_companions = [
      (false, requests),
      (false, retained),
      (false, memory),
      (false, Cause::Nameless),
      (false, exhausted[0]),
      (false, exhausted[1]),
      (true, requests),
      (true, memory),
      (true, Cause::Declined),
    ];
    let of_the_headers = [requests, retained, memory, Cause::Declined, Cause::Nameless]
      .into_iter()
      .flat_map(|cause| [0, 1].map(|stream| reason("headers", Some(stream), false, cause)));
    let of_discovery = [None, Some(2)].into_iter().flat_map(|stream| {
      [exhausted[0], exhausted[1], Cause::Other].map(|cause| reason("discovery", stream, false, cause))
    });
    let given: Vec<Vec<bool>> = of_the_companions
      .into_iter()
      .map(|(source, cause)| reason("companions", None, source, cause))
      .chain(of_the_headers)
      .chain([reason("headers", None, false, exhausted[0])])
      .chain(of_discovery)
      // A limit that a reason names stopped a part.
      .filter(|reason| {
        REFUSING
          .iter()
          .all(|limit| self.stopped(limit) || !reason.cause.names(limit))
      })
      .map(|reason| self.given_by(reason))
      .collect();
    let open = as_set(&vec![true; given.first().map_or(0, Vec::len)]);
    fewest_of(open, &given.iter().map(|given| as_set(given)).collect())
  }

  /// The report that leaves all of it open and has omitted `omitted` reasons: a title set whose third stream has its
  /// header in an object file that was opened and ends inside it, which gives each part its first reason, kept.
  fn report(&self, omitted: usize) -> Value {
    let mut report = report_of("dvd_video");
    let not_read = self.headers.map(|cause| {
      cause.map_or(
        json!({ "state": "parsed" }),
        |cause| json!({ "state": "not_attempted", "reason": cause.json() }),
      )
    });
    let cut = json!({ "state": "not_found_within_budget", "reason": Cause::Other.json() });
    report["streams"] = (0..)
      .zip(not_read.into_iter().chain([cut]))
      .map(|(index, status)| with(stream(index, "audio"), "header_status", status))
      .collect();
    let request = self.request.map(|cause| {
      let outcome = if cause == Cause::Declined {
        "declined"
      } else {
        "limit_reached"
      };
      let entry = object_file_entry("2", "VTS_01_2.VOB", outcome);
      with(entry, "reason", cause.json())
    });
    let opened = object_file_entry("1", "VTS_01_1.VOB", "opened");
    let sources = [primary_source(), opened].into_iter().chain(request).collect();
    report = with_sources(report, sources);
    let references = [
      ("VTS_01_1.VOB", Cause::Other, self.lists_the_opened),
      ("VTS_01_3.VOB", Cause::Other, self.expected[0]),
    ];
    report["external_references"] = references
      .into_iter()
      .chain([("", Cause::Nameless, self.expected[1])])
      .filter(|(_, _, listed)| *listed)
      .map(|(name, cause, _)| object_file(name, &cause.json()))
      .collect();
    if self.lacking[1] {
      report["programs"] = json!([{ "program_identifier": "1", "streams": [], "map_state": "not_found" }]);
    }
    let first = ["discovery", "headers", "companions"].map(|part| {
      let reason = json!({ "part": part, "stream": 2, "reason": Cause::Other.json() });
      if part == "discovery" {
        reason
      } else {
        with(reason, "source_identifier", json!("1"))
      }
    });
    let completeness = &mut report["completeness"];
    completeness["discovery"] = json!("incomplete");
    completeness["headers"] = json!("incomplete");
    completeness["companions"] = json!("cut_short");
    completeness["reasons"] = json!(first);
    let record = &mut completeness["record"];
    record["first_reasons"] = json!(first);
    // The retained data kept the reasons from being kept, whether or not it stopped a part too.
    record["exhausted"] = REFUSING
      .into_iter()
      .filter(|limit| *limit == RETAINED_DATA || self.stopped(limit))
      .collect();
    record["first_stopped"] = REFUSING
      .into_iter()
      .filter(|limit| self.stopped(limit))
      .map(|limit| {
        let part = self.retained_data.filter(|_| limit == RETAINED_DATA);
        json!({ "limit": limit, "part": part.unwrap_or("companions") })
      })
      .collect();
    record["omitted_references"] = json!(u8::from(self.lacking[0]).to_string());
    record["omitted_reasons"] = json!(omitted.to_string());
    report
  }
}

/// Of how many combinations one is read, a prime number, so that each value of each member is among them.
const EVERY: usize = 23;
#[test]
fn a_report_omitted_at_least_the_fewest_reasons_that_its_companions_have() {
  let all = Open::all();
  let [mut largest, mut without_a_reference, mut out_of_order] = [0; 3];
  for (position, open) in all.iter().enumerate() {
    let fewest = open.fewest();
    let is_read = position % EVERY == 0;
    if !open.asked_between() {
      let is_refused = || !reads_or_says::<MediaReport>(&open.report(fewest), LOOKUP);
      assert!(!is_read || is_refused(), "{open:?}");
      out_of_order += 1;
    } else if open.has_its_references() {
      if is_read {
        hold_to_the_fewest(fewest, |omitted| open.report(omitted), open);
      }
      largest = largest.max(fewest);
    } else {
      let is_refused = |more: &usize| !reads(&open.report(fewest.saturating_add(*more)));
      assert!(!is_read || [0, 1].iter().all(is_refused), "{open:?}");
      without_a_reference += 1;
    }
  }
  // The largest leaves open the request's reason, those of two headers and of the companions for each of them, one for
  // the listed companion without a name, one for the companion requests, one for the limit that stopped the headers,
  // one for the reference, which is a companion's, and one for the missing map.
  let counts = [all.len(), without_a_reference, out_of_order, largest];
  assert_eq!(counts, [17160, 4440, 1376, 10]);
}

/// The review's two cases of a header's reason that no probe can have recorded, so that none was omitted either: a
/// companion refused by a limit that refuses none, which no reason can say, alone too, and one that was not found
/// beside no request.
#[test]
fn an_omitted_reason_of_a_header_is_one_that_a_companion_can_have_had() {
  // Only the companions' first reason is kept, and the header's is the first of its part, so it was omitted.
  let omitted = |mut report: Value, of_the_companions: &Value| {
    let own = json!({ "part": "companions", "reason": of_the_companions });
    report["completeness"]["reasons"] = json!([own]);
    let first = json!({ "part": "headers", "stream": 1, "reason": Cause::Other.json() });
    report["completeness"]["record"]["first_reasons"] = json!([first, own]);
    let cut = json!({ "state": "not_found_within_budget", "reason": Cause::Other.json() });
    let second = with(stream(1, "audio"), "header_status", cut);
    report["streams"].as_array_mut().unwrap().push(second);
    let references = report["external_references"].as_array_mut().unwrap();
    references.push(object_file("", of_the_companions));
    report["completeness"]["record"]["omitted_reasons"] = json!("3");
    report
  };
  let stopped = |mut report: Value, limit: &str| {
    let mut limits = vec![RETAINED_DATA, limit];
    limits.dedup();
    if limit == WORKING_MEMORY {
      limits.reverse();
    }
    report["completeness"]["record"]["exhausted"] = json!(limits);
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
    report
  };
  let nameless = Cause::Nameless.json();
  for (limit, before, after) in [
    ("work_units", false, false),
    ("streams", false, false),
    ("bytes_read", false, true),
    (WORKING_MEMORY, true, true),
    (RETAINED_DATA, true, false),
    (COMPANION_REQUESTS, true, true),
    ("sources_opened", true, true),
    ("future_limit", true, true),
  ] {
    let refused = json!({ "kind": "companion_limited", "limit": limit });
    let header = json!({ "state": "not_attempted", "reason": refused });
    let possible = before || after;
    assert_eq!(
      serde_json::from_value::<Reason>(refused.clone()).is_ok(),
      possible,
      "{limit}"
    );
    assert_eq!(
      serde_json::from_value::<HeaderStatus>(header).is_ok(),
      possible,
      "{limit}"
    );
    if limit == "streams" || limit == "bytes_read" {
      continue;
    }
    let unrequested = title_set("not_attempted", "cut_short", &refused, None);
    let unrequested = omitted(stopped(unrequested, limit), &nameless);
    assert_eq!(reads(&unrequested), before, "{limit}");
  }
  // The read limit reaches a companion once its request was made, which its entry says.
  let refused = json!({ "kind": "companion_limited", "limit": "bytes_read" });
  let spent = |report: Value| {
    let mut report = omitted(stopped(report, "bytes_read"), &nameless);
    report["completeness"]["record"]["exhausted"] = json!(["bytes_read", RETAINED_DATA]);
    report
  };
  assert!(!reads(&spent(title_set("not_attempted", "cut_short", &refused, None))));
  assert!(reads(&spent(requested("not_attempted", "limit_reached", &refused))));
  for (kind, outcome, other) in [
    ("companion_not_found", "not_found", "declined"),
    ("companion_declined", "declined", "not_found"),
  ] {
    let cause = json!({ "kind": kind });
    let full = |report: Value| {
      let mut report = omitted(report, &nameless);
      report["completeness"]["record"]["exhausted"] = json!([RETAINED_DATA]);
      report
    };
    assert!(
      !reads(&full(title_set("not_attempted", "cut_short", &cause, None))),
      "{kind}"
    );
    let made = |outcome: &str, reason: Option<&str>| {
      let mut report = full(requested("not_attempted", outcome, &cause));
      let entry = &mut report["sources"][1];
      *entry = match reason {
        Some(reason) => with(entry.clone(), "reason", json!({ "kind": reason })),
        None => without(entry.clone(), "reason"),
      };
      let sources = report["sources"].clone();
      let mut report = with_sources(report, sources);
      // Here the decline happens before opening, even for an outcome of a newer version.
      report["usage"]["sources_opened"] = json!(usize::from(outcome == "opened"));
      report
    };
    assert!(reads(&made(outcome, Some(kind))), "{kind}");
    // Another request, one that was opened, and one whose outcome only a newer version knows.
    let of_another = if kind == "companion_declined" {
      "companion_not_found"
    } else {
      "companion_declined"
    };
    assert!(!reads(&made(other, Some(of_another))), "{kind}");
    assert!(!reads(&made("opened", None)), "{kind}");
    assert!(reads(&made("future_outcome", None)), "{kind}");
  }
}
