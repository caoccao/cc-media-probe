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

//! How many reasons a report must have omitted (`json-output.md` section 7.2): the fewest that give everything which
//! its kept and first reasons leave open. The review of plan revision 282 read one omitted reason stand for a program's
//! missing map and for a limit that had stopped the timing, which no one reason can be. So each combination of what a
//! report can leave open is held against the fewest reasons that a search over every reason finds, and reading must
//! take that count and refuse one less. Those of the companions stand in `companion_omissions.rs`.

use std::collections::BTreeSet;

use cc_media_probe::MediaReport;
use serde_json::{Value, json};

use crate::fixtures::{report, stream, with};

/// The parts that fall short in every report here, each with the input's end as its first reason, which is kept.
const PARTS: [&str; 5] = ["discovery", "headers", "chapters", "timing", "future_part"];

/// A reason that a report can have omitted: its part, the limit that it names, if any, and whether it names a stream.
#[derive(Clone, Copy)]
struct Omitted {
  part: &'static str,
  limit: Option<&'static str>,
  of_a_stream: bool,
}

/// What a report says beside its limits that needs a reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lacking {
  /// The second stream's header, which its state says that the work units ended.
  Header,
  /// An external reference that was not kept.
  Reference,
  /// A stream's declaration that was not kept.
  Declaration,
  /// The map of a program.
  Map,
}

/// What a report leaves open: the part that each limit stopped first, where it stopped one, and what it lacks.
#[derive(Clone, Debug)]
struct Open {
  streams: Option<&'static str>,
  retained_data: Option<&'static str>,
  work_units: Option<&'static str>,
  lacking: Vec<Lacking>,
}

impl Open {
  /// Every combination that the record and the header states allow.
  fn all() -> Vec<Open> {
    let mut all = Vec::new();
    for streams in [None, Some("discovery"), Some("future_part")] {
      for retained_data in [None, Some("discovery"), Some("chapters"), Some("timing")] {
        for work_units in [None, Some("discovery"), Some("headers"), Some("timing")] {
          for bits in 0..16 {
            let lacking: Vec<Lacking> = [
              (1, Lacking::Header),
              (2, Lacking::Reference),
              (4, Lacking::Declaration),
              (8, Lacking::Map),
            ]
            .into_iter()
            .filter_map(|(bit, lacking)| (bits & bit != 0).then_some(lacking))
            .collect();
            // The limit that a header's state names, or that kept an item from being stored, stopped a part.
            let allowed = lacking.iter().all(|lacking| match lacking {
              Lacking::Header => work_units.is_some(),
              Lacking::Reference => retained_data.is_some(),
              Lacking::Declaration => retained_data.is_some() || streams.is_some(),
              Lacking::Map => true,
            });
            // The stream limit is exhausted by refusing a declaration (the review of plan revision 283).
            if allowed && (streams.is_none() || lacking.contains(&Lacking::Declaration)) {
              all.push(Open {
                streams,
                retained_data,
                work_units,
                lacking,
              });
            }
          }
        }
      }
    }
    all
  }

  /// Each limit that stopped a part, with the part that it stopped first, in the order of the limits.
  fn stops(&self) -> Vec<(&'static str, &'static str)> {
    let limits = [
      ("retained_data", self.retained_data),
      ("work_units", self.work_units),
      ("streams", self.streams),
    ];
    limits
      .into_iter()
      .filter_map(|(limit, part)| part.map(|part| (limit, part)))
      .collect()
  }

  /// For each thing that is open, in the same order for every reason, whether the reason gives it.
  fn given_by(&self, reason: Omitted) -> Vec<bool> {
    let streamless = reason.part == "discovery" && !reason.of_a_stream;
    let names = |limit: &str| reason.limit == Some(limit);
    let of_the_pairs = self
      .stops()
      .into_iter()
      .map(|(limit, part)| reason.part == part && names(limit));
    let of_the_stream_limit = self.streams.iter().map(|_| streamless && names("streams"));
    let of_the_lacking = self.lacking.iter().map(|lacking| match lacking {
      Lacking::Header => reason.part == "headers" && reason.of_a_stream && names("work_units"),
      Lacking::Reference => !["headers", "timing"].contains(&reason.part) && names("retained_data"),
      Lacking::Declaration => streamless && (names("retained_data") || names("streams")),
      Lacking::Map => streamless,
    });
    of_the_pairs.chain(of_the_stream_limit).chain(of_the_lacking).collect()
  }

  /// The fewest reasons that give everything that is open.
  fn fewest(&self) -> usize {
    let limits = self.stops().into_iter().map(|(limit, _)| Some(limit)).chain([None]);
    let reasons = limits.flat_map(|limit| {
      PARTS.into_iter().flat_map(move |part| {
        [false, true].map(|of_a_stream| Omitted {
          part,
          limit,
          of_a_stream,
        })
      })
    });
    // The stream limit stops no header, and its reason names no stream.
    let possible = reasons.filter(|reason| reason.limit != Some("streams") || !reason.of_a_stream);
    let given: Vec<Vec<bool>> = possible.map(|reason| self.given_by(reason)).collect();
    let open = as_set(&vec![true; given.first().map_or(0, Vec::len)]);
    fewest_of(open, &given.iter().map(|given| as_set(given)).collect())
  }

  /// The report that leaves all of it open and has omitted `omitted` reasons.
  fn report(&self, omitted: usize) -> Value {
    let lacks = |lacking: Lacking| self.lacking.contains(&lacking);
    let cut = json!({ "kind": "truncated_input" });
    let first: Vec<Value> = PARTS
      .iter()
      .map(|part| {
        let reason = json!({ "part": part, "reason": cut });
        if ["discovery", "headers"].contains(part) {
          with(reason, "stream", json!(0))
        } else {
          reason
        }
      })
      .collect();
    let mut report = report("1.0");
    let header = |cause: &Value| json!({ "state": "not_found_within_budget", "reason": cause });
    let second = if lacks(Lacking::Header) {
      header(&json!({ "kind": "limit_exhausted", "limit": "work_units" }))
    } else {
      json!({ "state": "parsed" })
    };
    report["streams"] = json!([
      with(stream(0, "audio"), "header_status", header(&cut)),
      with(stream(1, "audio"), "header_status", second),
    ]);
    if lacks(Lacking::Map) {
      report["programs"] = json!([{ "program_identifier": "1", "streams": [], "map_state": "not_found" }]);
    }
    let completeness = &mut report["completeness"];
    for part in ["discovery", "headers", "chapters"] {
      completeness[part] = json!("incomplete");
    }
    completeness["timing"] = json!("cut_short");
    completeness["reasons"] = json!(first);
    let record = &mut completeness["record"];
    record["first_reasons"] = json!(first);
    // The retained data kept the reasons from being kept, whether or not it stopped a part too.
    record["exhausted"] = ["retained_data", "work_units", "streams"]
      .into_iter()
      .filter(|limit| *limit == "retained_data" || self.stops().iter().any(|(stopping, _)| stopping == limit))
      .collect();
    record["first_stopped"] = self
      .stops()
      .iter()
      .map(|(limit, part)| json!({ "limit": limit, "part": part }))
      .collect();
    record["omitted_references"] = json!(u8::from(lacks(Lacking::Reference)).to_string());
    record["omitted_declarations"] = json!(u8::from(lacks(Lacking::Declaration)).to_string());
    record["omitted_reasons"] = json!(omitted.to_string());
    report
  }
}

fn reads(report: Value) -> bool {
  serde_json::from_value::<MediaReport>(report).is_ok()
}

/// What of the open things a reason gives, as a set of one bit for each.
pub(crate) fn as_set(given: &[bool]) -> u32 {
  let bits = given.iter().zip(0..u32::BITS);
  bits.filter(|(given, _)| **given).map(|(_, bit)| 1_u32 << bit).sum()
}

/// The fewest of `reasons`, each the set of what it gives, that together give all of `open`, found by adding every
/// reason to every set reached.
pub(crate) fn fewest_of(open: u32, reasons: &BTreeSet<u32>) -> usize {
  let mut seen = BTreeSet::from([0]);
  let mut reached = vec![0];
  for count in 0.. {
    if reached.contains(&open) {
      return count;
    }
    assert!(!reached.is_empty(), "no reasons give {open:b}");
    let sets = reached
      .iter()
      .flat_map(|set| reasons.iter().map(move |more| set | more));
    reached = sets.filter(|set| seen.insert(*set)).collect();
  }
  0
}

/// The report reads with the fewest omitted reasons that give what it leaves open, and with one more, and not with one
/// less.
pub(crate) fn hold_to_the_fewest(fewest: usize, report: impl Fn(usize) -> Value, case: &impl std::fmt::Debug) {
  assert!(reads(report(fewest)), "{fewest}: {case:?}");
  assert!(reads(report(fewest.saturating_add(1))), "{fewest} and one: {case:?}");
  if let Some(fewer) = fewest.checked_sub(1) {
    assert!(!reads(report(fewer)), "{fewer}: {case:?}");
  }
}

#[test]
fn a_report_omitted_at_least_the_fewest_reasons_that_give_what_it_leaves_open() {
  let all = Open::all();
  let mut largest = 0;
  for open in &all {
    let fewest = open.fewest();
    hold_to_the_fewest(fewest, |omitted| open.report(omitted), open);
    largest = largest.max(fewest);
  }
  // The largest leaves open three pairs, a header, and the declaration of the stream limit and a reference beside them.
  assert_eq!((all.len(), largest), (378, 6));
}

/// The review's case: a program whose map is missing beside a reason of one stream alone, and the work units that
/// stopped the timing without a reason, are two reasons, where the work units that stopped discovery are one.
#[test]
fn a_missing_map_and_a_limit_of_another_part_have_two_reasons() {
  let open = |part: &'static str| Open {
    streams: None,
    retained_data: None,
    work_units: Some(part),
    lacking: vec![Lacking::Map],
  };
  for (part, fewest) in [("timing", 2), ("discovery", 1)] {
    assert_eq!(open(part).fewest(), fewest, "{part}");
    for omitted in 0..=2 {
      assert_eq!(
        reads(open(part).report(omitted)),
        omitted >= fewest,
        "{part}, {omitted}"
      );
    }
  }
}
