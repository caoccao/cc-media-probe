/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! over every reason finds, as `shared_reasons.rs` holds what the other parts leave open.

use cc_media_probe::completeness::{HeaderStatus, Reason};
use serde_json::{Value, json};

use crate::fixtures::{primary_source, stream, with, without};
use crate::later_formats::{object_file, reads, report_of, requested, title_set};
use crate::shared_reasons::{as_set, fewest_of, hold_to_the_fewest};

const RETAINED_DATA: &str = "retained_data";
const COMPANION_REQUESTS: &str = "companion_requests";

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
  /// The part that the retained data stopped first, where it stopped one.
  retained_data: Option<&'static str>,
  /// Whether the companion requests stopped the companions.
  companion_requests: bool,
}

impl Open {
  /// Every combination that the records of a report allow.
  fn all() -> Vec<Open> {
    let refused = [Cause::Refused(RETAINED_DATA), Cause::Refused(COMPANION_REQUESTS)];
    let of_a_header = || {
      [
        None,
        Some(refused[0]),
        Some(refused[1]),
        Some(Cause::Declined),
        Some(Cause::Nameless),
      ]
    };
    let flags = [[false, false], [false, true], [true, false], [true, true]];
    let mut all = Vec::new();
    for request in [None, Some(Cause::Declined), Some(refused[1])] {
      for headers in of_a_header()
        .iter()
        .flat_map(|one| of_a_header().map(|other| [*one, other]))
      {
        for (expected, lacking) in flags.iter().flat_map(|one| flags.map(|other| (*one, other))) {
          for retained_data in [None, Some("companions"), Some("discovery"), Some("headers")] {
            for companion_requests in [false, true] {
              let open = Open {
                request,
                headers,
                expected,
                lacking,
                retained_data,
                companion_requests,
              };
              if open.is_possible() {
                all.push(open);
              }
            }
          }
        }
      }
    }
    all
  }

  /// Whether a request gave the cause of each header that says so, and each limit that a record names stopped a part.
  fn is_possible(&self) -> bool {
    let named = |limit: &str| {
      self
        .headers
        .iter()
        .chain([&self.request])
        .flatten()
        .any(|cause| cause.names(limit))
    };
    let declined = self.headers.contains(&Some(Cause::Declined));
    (!declined || self.request == Some(Cause::Declined))
      && (self.retained_data.is_some() || !(named(RETAINED_DATA) || self.lacking[0]))
      && (self.companion_requests || !named(COMPANION_REQUESTS))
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
    given.extend(reference.then_some(reason.part != "headers" && reason.cause == Cause::Exhausted(RETAINED_DATA)));
    given.extend(map.then_some(reason.part == "discovery" && reason.stream.is_none()));
    // The limit that refused a companion stopped the companions, and not the headers that the companion held.
    let stopped_the_headers = reason.cause == Cause::Exhausted(RETAINED_DATA);
    given.extend(self.retained_data.map(|part| {
      reason.part == part && reason.cause.names(RETAINED_DATA) && (part != "headers" || stopped_the_headers)
    }));
    given.extend(
      self
        .companion_requests
        .then_some(reason.part == "companions" && reason.cause.names(COMPANION_REQUESTS)),
    );
    given
  }

  /// The fewest reasons that give everything that is open, among all that a probe can record.
  fn fewest(&self) -> usize {
    let (requests, retained) = (Cause::Refused(COMPANION_REQUESTS), Cause::Refused(RETAINED_DATA));
    let exhausted = Cause::Exhausted(RETAINED_DATA);
    let reason = |part, stream, source, cause| Omitted {
      part,
      stream,
      source,
      cause,
    };
    let of_the_companions = [
      (false, requests),
      (false, retained),
      (false, Cause::Nameless),
      (false, exhausted),
      (true, requests),
      (true, Cause::Declined),
    ];
    let of_the_headers = [requests, retained, Cause::Declined, Cause::Nameless]
      .into_iter()
      .flat_map(|cause| [0, 1].map(|stream| reason("headers", Some(stream), false, cause)));
    let of_discovery = [None, Some(2)]
      .into_iter()
      .flat_map(|stream| [exhausted, Cause::Other].map(|cause| reason("discovery", stream, false, cause)));
    let given: Vec<Vec<bool>> = of_the_companions
      .into_iter()
      .map(|(source, cause)| reason("companions", None, source, cause))
      .chain(of_the_headers)
      .chain([reason("headers", None, false, exhausted)])
      .chain(of_discovery)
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
    let entry = |identifier: &str, outcome: &str, name: &str| {
      json!({
        "identifier": identifier,
        "role": "dvd_title_object_file",
        "outcome": outcome,
        "attempted_identity": { "identifier": "01", "requested_name": name },
      })
    };
    let request = self.request.map(|cause| {
      let outcome = if cause == Cause::Declined {
        "declined"
      } else {
        "limit_reached"
      };
      with(entry("2", outcome, "VTS_01_2.VOB"), "reason", cause.json())
    });
    let opened = entry("1", "opened", "VTS_01_1.VOB");
    report["sources"] = [primary_source(), opened].into_iter().chain(request).collect();
    let references = [
      ("VTS_01_1.VOB", Cause::Other, true),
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
    let requests = self.companion_requests.then_some(COMPANION_REQUESTS);
    // The retained data kept the reasons from being kept, whether or not it stopped a part too.
    record["exhausted"] = [RETAINED_DATA].into_iter().chain(requests).collect();
    record["first_stopped"] = self
      .retained_data
      .map(|part| json!({ "limit": RETAINED_DATA, "part": part }))
      .into_iter()
      .chain(requests.map(|limit| json!({ "limit": limit, "part": "companions" })))
      .collect();
    record["omitted_references"] = json!(u8::from(self.lacking[0]).to_string());
    record["omitted_reasons"] = json!(omitted.to_string());
    report
  }
}

#[test]
fn a_report_omitted_at_least_the_fewest_reasons_that_its_companions_have() {
  let all = Open::all();
  let mut largest = 0;
  for open in &all {
    let fewest = open.fewest();
    hold_to_the_fewest(fewest, |omitted| open.report(omitted), open);
    largest = largest.max(fewest);
  }
  // The largest leaves open the request's reason, those of two headers and of the companions for each of them, one for
  // the companion requests, one for the limit that stopped the headers, and one for the reference and the missing map.
  assert_eq!((all.len(), largest), (4312, 8));
}

/// The review's case: a declined companion, whose reason is kept, and one that the retained data refused, which also
/// left out its reference. The header's reason, the companions' for the refusal and theirs for the reference are three.
#[test]
fn a_refusal_and_the_reference_that_was_left_out_beside_it_are_two_reasons_of_the_companions() {
  let refused = Cause::Refused(RETAINED_DATA).json();
  let declined = Cause::Declined.json();
  let mut report = requested("not_attempted", "declined", &declined);
  report["streams"][0]["header_status"]["reason"] = refused.clone();
  let of_the_request = json!({ "part": "companions", "source_identifier": "1", "reason": declined });
  let of_the_header = json!({ "part": "headers", "stream": 0, "reason": refused });
  let completeness = &mut report["completeness"];
  completeness["reasons"] = json!([of_the_request]);
  completeness["record"]["first_reasons"] = json!([of_the_header, of_the_request]);
  completeness["record"]["exhausted"] = json!([RETAINED_DATA]);
  completeness["record"]["first_stopped"] = json!([{ "limit": RETAINED_DATA, "part": "companions" }]);
  completeness["record"]["omitted_references"] = json!("1");
  for (omitted, expected) in [("2", false), ("3", true)] {
    report["completeness"]["record"]["omitted_reasons"] = json!(omitted);
    assert_eq!(reads(&report), expected, "{omitted}");
  }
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
    report["completeness"]["record"]["omitted_reasons"] = json!("3");
    report
  };
  let stopped = |mut report: Value, limit: &str| {
    let mut limits = vec![RETAINED_DATA, limit];
    limits.dedup();
    report["completeness"]["record"]["exhausted"] = json!(limits);
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": limit, "part": "companions" }]);
    report
  };
  let nameless = Cause::Nameless.json();
  for (limit, before, after) in [
    ("work_units", false, false),
    ("streams", false, false),
    ("bytes_read", false, true),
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

/// A header's own reason tells whether a request gave it. One that names no source is that of a companion refused
/// before its request, so the reason of a request that the same limit ended is not the companions' for it.
#[test]
fn a_header_refused_before_a_request_does_not_share_the_reason_of_a_request() {
  let refused = Cause::Refused(COMPANION_REQUESTS).json();
  let report = |of_the_request: bool, unrequested: bool| {
    let mut report = requested("not_attempted", "limit_reached", &refused);
    let own = &mut report["completeness"]["reasons"];
    if !of_the_request {
      own[0] = without(own[0].clone(), "source_identifier");
    }
    let first = own.clone();
    if unrequested {
      own
        .as_array_mut()
        .unwrap()
        .push(json!({ "part": "companions", "reason": refused }));
    }
    let record = &mut report["completeness"]["record"];
    record["first_reasons"] = first;
    record["exhausted"] = json!([COMPANION_REQUESTS]);
    record["first_stopped"] = json!([{ "limit": COMPANION_REQUESTS, "part": "companions" }]);
    report
  };
  assert!(reads(&report(true, false)));
  assert!(!reads(&report(false, false)));
  assert!(reads(&report(false, true)));
}

/// The limit that refused a companion stopped the companions, so a header's reason for it is not the one of a limit
/// that stopped the headers first.
#[test]
fn the_limit_that_refused_a_companion_did_not_stop_the_headers() {
  let mut report = title_set(
    "not_attempted",
    "cut_short",
    &Cause::Refused(RETAINED_DATA).json(),
    None,
  );
  report["completeness"]["record"]["exhausted"] = json!([RETAINED_DATA]);
  for (part, expected) in [("companions", true), ("headers", false)] {
    report["completeness"]["record"]["first_stopped"] = json!([{ "limit": RETAINED_DATA, "part": part }]);
    assert_eq!(reads(&report), expected, "{part}");
  }
}
