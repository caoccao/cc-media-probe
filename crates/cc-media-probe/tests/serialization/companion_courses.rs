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

//! The order of everything that a result tells of one lookup (`api.md` sections 5.3 and 13; `json-output.md` section
//! 7.2). The review of plan revision 295 found reports in which no two reasons contradict each other and all of them
//! together do, so each case here stands beside the ones that differ from it in one thing:
//!
//! - **A refusal that was counted** came no earlier than its limit had stopped the part that the record pairs it with,
//!   so not where a source had failed before that, and not ahead of what that part's reasons stand behind, those of the
//!   headers among them.
//! - **Each limit that had stopped a part** ahead of the reasons kept of it did so by a reason of its own.
//! - **Nothing else of lookup** comes between a request and its answer, as the wider search over the courses of lookup
//!   found, and a reason that was counted is another than each one kept.

use cc_media_probe::MediaReport;
use cc_media_probe::completeness::Completeness;
use serde_json::{Value, json};

use crate::companion_lookup::{LOOKUP, completeness_of, reads, reads_or_says, refused};
use crate::fixtures::{companion_source, failed_primary, primary_source, stream, with, with_sources};
use crate::later_formats::report_of;

/// The parts of these reports in the order of the record, each with the status that says that it fell short.
const PARTS: [(&str, &str); 5] = [
  ("discovery", "incomplete"),
  ("headers", "incomplete"),
  ("tags", "incomplete"),
  ("timing", "cut_short"),
  ("companions", "cut_short"),
];
/// The limits of the storage in the order of the record.
const STORAGE: [&str; 2] = ["working_memory", "retained_data"];

/// The cause of what ends where the input does.
pub(crate) fn cut() -> Value {
  json!({ "kind": "truncated_input" })
}

/// The cause of what that limit stopped.
pub(crate) fn limited(limit: &str) -> Value {
  json!({ "kind": "limit_exhausted", "limit": limit })
}

/// The reason of that part for that cause.
pub(crate) fn of(part: &str, cause: &Value) -> Value {
  json!({ "part": part, "reason": cause })
}

/// The reason of the tags, which ended inside that source.
pub(crate) fn read_out_of(source: &str) -> Value {
  with(of("tags", &cut()), "source_identifier", json!(source))
}

/// The reason of the header of that stream.
pub(crate) fn of_a_header(stream: usize, cause: &Value) -> Value {
  with(of("headers", cause), "stream", json!(stream))
}

/// The external reference of the companion that `entry` asked for, or of one that none did.
pub(crate) fn reference(entry: Option<&Value>) -> Value {
  let asked = entry.map_or(
    json!({ "identifier": "movie_9", "requested_name": "movie_9.idx" }),
    |entry| entry["attempted_identity"].clone(),
  );
  json!({ "kind": "expected_companion", "identifier": asked["identifier"], "location": asked["requested_name"] })
}

/// What a report tells of its lookup.
#[derive(Clone, Default)]
pub(crate) struct Told {
  /// The reasons kept, in their order.
  pub(crate) kept: Vec<Value>,
  /// The first reasons that were not.
  pub(crate) unkept: Vec<Value>,
  /// How many reasons were not kept, those among them.
  pub(crate) omitted: usize,
  /// The part that each limit of the storage stopped first.
  pub(crate) stops: [Option<&'static str>; 2],
  /// The entries of the source table behind the probed file.
  pub(crate) entries: Vec<Value>,
  pub(crate) references: Vec<Value>,
  /// The causes of the two streams' headers.
  pub(crate) headers: [Option<Value>; 2],
  /// The states of these where they are no plain ones.
  pub(crate) states: [Option<&'static str>; 2],
  /// How many sources were opened, where the entries leave it open.
  pub(crate) opened: Option<usize>,
}

impl Told {
  /// The completeness.
  pub(crate) fn completeness(&self) -> Value {
    let mut short = completeness_of("complete", &[]);
    let mut firsts = Vec::new();
    for (part, status) in PARTS {
      let mut own = self
        .unkept
        .iter()
        .chain(&self.kept)
        .filter(|reason| reason["part"] == part);
      if let Some(first) = own.next() {
        short[part] = json!(status);
        firsts.push(first.clone());
      }
    }
    short["reasons"] = json!(self.kept);
    let record = &mut short["record"];
    record["first_reasons"] = json!(firsts);
    record["omitted_reasons"] = json!(self.omitted.to_string());
    let stops = || STORAGE.into_iter().zip(self.stops);
    let is_exhausted = |(limit, part): &(&str, Option<&str>)| part.is_some() || *limit == "retained_data";
    record["exhausted"] = stops().filter(is_exhausted).map(|(limit, _)| json!(limit)).collect();
    record["first_stopped"] = stops()
      .filter_map(|(limit, part)| Some(json!({ "limit": limit, "part": part? })))
      .collect();
    short
  }

  /// The report, whose probed file failed where a reason says so.
  pub(crate) fn report(&self) -> Value {
    let mut report = with(report_of("dvd_video"), "completeness", self.completeness());
    report["streams"] = (0..)
      .zip(&self.headers)
      .map(|(index, cause)| {
        let Some(cause) = cause else {
          return stream(index, "audio");
        };
        let is_unread = cause["kind"].as_str().unwrap().starts_with("companion");
        let state = if is_unread {
          "not_attempted"
        } else {
          "not_found_within_budget"
        };
        let state = self.states[index].unwrap_or(state);
        with(
          stream(index, "audio"),
          "header_status",
          json!({ "state": state, "reason": cause }),
        )
      })
      .collect();
    report["external_references"] = json!(self.references);
    let has_failed = self
      .kept
      .iter()
      .any(|reason| reason["reason"]["kind"] == "source_failed");
    let input = if has_failed { failed_primary() } else { primary_source() };
    let mut report = with_sources(report, [input].iter().chain(&self.entries).cloned().collect());
    report["usage"]["bytes_read"] = json!(64);
    if let Some(opened) = self.opened {
      report["usage"]["sources_opened"] = json!(opened);
    }
    report
  }

  /// Whether the report reads, and whether its completeness does alone.
  pub(crate) fn reads(&self) -> [bool; 2] {
    [
      reads::<MediaReport>(&self.report()),
      reads::<Completeness>(&self.completeness()),
    ]
  }
}

/// The review's third finding: the working memory had stopped the timing before it refused a companion, whose reason
/// was the companions' first and was counted. Where the timing fell short first since a source had failed, lookup was
/// over by then.
#[test]
fn a_counted_refusal_did_not_follow_a_failure() {
  let failure = with(
    of("timing", &json!({ "kind": "source_failed" })),
    "source_identifier",
    json!("0"),
  );
  let stopped = of("timing", &limited("working_memory"));
  for (kept, paired, expected) in [
    ([&failure, &stopped], "timing", false),
    // The refusal came ahead of all that where the limit stopped the companions first.
    ([&failure, &stopped], "companions", true),
    ([&stopped, &failure], "timing", true),
  ] {
    let told = Told {
      kept: kept.map(Value::clone).to_vec(),
      unkept: vec![refused("working_memory")],
      omitted: 1,
      stops: [Some(paired), None],
      references: vec![reference(None)],
      ..Told::default()
    };
    assert_eq!(told.reads(), [expected; 2], "{kept:?} {paired}");
  }
}

/// The review's fourth finding: the working memory had stopped the headers before it refused a companion, and every
/// reason of the headers was kept. The request whose companion is the only one listed had been made ahead of the one
/// that names the limit, so it did not follow the refusal.
#[test]
fn a_counted_refusal_followed_the_headers_that_its_limit_stopped() {
  let entry = companion_source("1", "opened");
  let causes = [cut(), limited("working_memory")];
  let [ended, stopped] = [0, 1].map(|stream| of_a_header(stream, &causes[stream]));
  let read = read_out_of("1");
  let own = vec![reference(Some(&entry))];
  let another = vec![reference(Some(&entry)), reference(None)];
  for (kept, omitted, references, expected) in [
    (vec![&ended, &read, &stopped], 1, &own, false),
    (vec![&ended, &read, &stopped], 1, &another, true),
    // One more was counted, which can have named the limit before.
    (vec![&ended, &read, &stopped], 2, &own, true),
    (vec![&ended, &stopped, &read], 1, &own, true),
    // The reason of the header was counted itself, so nothing tells where it stood.
    (vec![&ended, &read], 2, &own, true),
    (vec![&ended, &read], 1, &own, false),
  ] {
    let told = Told {
      kept: kept.iter().map(|reason| (*reason).clone()).collect(),
      unkept: vec![refused("working_memory")],
      omitted,
      stops: [Some("headers"), None],
      entries: vec![entry.clone()],
      references: references.clone(),
      headers: causes.clone().map(Some),
      ..Told::default()
    };
    assert_eq!(told.reads()[0], expected, "{kept:?} {omitted} {references:?}");
  }
}

/// The review's fifth finding: the companions' first reason is a refusal that came behind what was read out of source
/// 2, so behind the answer of request 1 too, whose own reason would have been the first. A reason of discovery that was
/// counted ahead lets it have come before both, and is one more.
#[test]
fn the_first_refusal_followed_no_answer_that_was_counted() {
  let missing = json!({ "kind": "companion_not_found" });
  let entries = vec![
    with(companion_source("1", "not_found"), "reason", missing),
    companion_source("2", "opened"),
  ];
  let [ended, stopped] = [cut(), limited("working_memory")].map(|cause| of("discovery", &cause));
  let read = read_out_of("2");
  for (kept, omitted, expected) in [
    ([&ended, &read, &stopped], 2, false),
    ([&ended, &read, &stopped], 3, true),
    ([&ended, &stopped, &read], 2, true),
  ] {
    let told = Told {
      kept: kept.map(Value::clone).to_vec(),
      unkept: vec![refused("working_memory")],
      omitted,
      stops: [Some("discovery"), None],
      entries: entries.clone(),
      references: vec![reference(None)],
      ..Told::default()
    };
    assert_eq!(told.reads()[0], expected, "{kept:?} {omitted}");
  }
}

/// The review's sixth finding: both limits of the storage had stopped discovery before each refused a companion, and
/// the kept reasons that name them stand behind the request that followed. So each had a reason ahead, and the two of
/// the companions were counted too.
#[test]
fn each_limit_that_stopped_a_part_ahead_has_a_reason_of_its_own() {
  let entry = companion_source("1", "opened");
  let refusal = json!({ "kind": "companion_limited", "limit": "retained_data" });
  let header = of_a_header(0, &refusal);
  let ended = of("discovery", &cut());
  let [memory, data] = STORAGE.map(|limit| of("discovery", &limited(limit)));
  let read = read_out_of("1");
  for (kept, fewest) in [
    // The state of the header alone tells of the second refusal, so that its own reason was counted as well.
    (vec![&ended, &read, &memory, &data], 5),
    // One of the two stands ahead of the request, and then both.
    (vec![&ended, &memory, &read, &data], 4),
    (vec![&ended, &memory, &data, &read], 3),
    (vec![&ended, &header, &read, &memory, &data], 4),
    (vec![&ended, &memory, &header, &read, &data], 3),
    (vec![&ended, &memory, &data, &header, &read], 2),
  ] {
    let unkept = (!kept.contains(&&header)).then(|| header.clone());
    for omitted in [fewest - 1, fewest, fewest + 1] {
      let told = Told {
        kept: kept.iter().map(|reason| (*reason).clone()).collect(),
        unkept: unkept.iter().cloned().chain([refused("working_memory")]).collect(),
        omitted,
        stops: [Some("discovery"); 2],
        entries: vec![entry.clone()],
        references: vec![reference(Some(&entry))],
        headers: [Some(refusal.clone()), None],
        ..Told::default()
      };
      assert_eq!(told.reads()[0], omitted >= fewest, "{kept:?} {omitted}");
    }
  }
}

/// A header that lies in a companion which was not found can say so ahead of the companions, but no limit refused
/// another companion between the request and its answer.
#[test]
fn nothing_else_of_lookup_stands_between_a_request_and_its_answer() {
  let missing = json!({ "kind": "companion_not_found" });
  let answer = with(of("companions", &missing), "source_identifier", json!("1"));
  let header = with(of_a_header(0, &missing), "source_identifier", json!("1"));
  for limit in ["working_memory", "retained_data", "companion_requests"] {
    let refusal = refused(limit);
    let is_lasting = limit == "companion_requests";
    for (reasons, expected) in [
      ([&header, &refusal, &answer], false),
      ([&header, &answer, &refusal], true),
      ([&answer, &header, &refusal], true),
      ([&refusal, &header, &answer], !is_lasting),
      ([&answer, &refusal, &header], true),
    ] {
      let reasons = reasons.map(Value::clone);
      let of_the_companions: Vec<Value> = reasons
        .iter()
        .filter(|reason| reason["part"] == "companions")
        .cloned()
        .collect();
      let mut short = completeness_of("cut_short", &of_the_companions);
      short["headers"] = json!("incomplete");
      short["reasons"] = json!(reasons);
      short["record"]["first_reasons"] = json!([header, of_the_companions[0]]);
      assert_eq!(reads_or_says::<Completeness>(&short, LOOKUP), expected, "{reasons:?}");
    }
  }
}

/// A cause stands against a part once (section 5.3), so a reason that was counted ahead of the kept one is another. The
/// companions have one only of a source that was read by then, or of a companion that the limit refused.
#[test]
fn a_reason_that_was_counted_ahead_is_another_one() {
  let nameless = of("companions", &json!({ "kind": "companion_name_unavailable" }));
  let stopped = ["discovery", "companions"].map(|part| of(part, &limited("working_memory")));
  let unnamed = json!({ "kind": "expected_companion" });
  let entry = companion_source("1", "opened");
  for (entries, lists_another, expected) in [
    // Without a companion that was read, the limit has no other reason of the companions than that of a refusal.
    (vec![], false, false),
    (vec![], true, true),
    (vec![entry], false, true),
  ] {
    let mut references = vec![unnamed.clone()];
    references.extend(entries.iter().map(|entry| reference(Some(entry))));
    references.extend(lists_another.then(|| reference(None)));
    let told = Told {
      kept: [&nameless, &stopped[0], &stopped[1]].map(Value::clone).to_vec(),
      omitted: 1,
      stops: [Some("companions"), None],
      entries: entries.clone(),
      references,
      ..Told::default()
    };
    assert_eq!(told.reads()[0], expected, "{entries:?} {lists_another}");
  }
}

/// What the wider search found refused that a probe can write, while this was fixed: the header of a companion that the
/// working memory refused said so ahead of the companions, so that the limit stopped them first though discovery names
/// it ahead of their own reason. Only the state of the header tells it, whose reason was counted, once.
#[test]
fn a_header_whose_reason_was_counted_can_have_named_the_limit_first() {
  let refusal = json!({ "kind": "companion_limited", "limit": "working_memory" });
  let ended = ["companions", "headers"].map(|part| of(part, &cut()));
  let ended = [ended[0].clone(), with(ended[1].clone(), "stream", json!(0))];
  let kept = vec![
    ended[1].clone(),
    ended[0].clone(),
    of("discovery", &limited("working_memory")),
    refused("working_memory"),
  ];
  // Without that header, the companions had another reason that names the limit, which was counted too.
  for second in [Some(refusal), None] {
    for (omitted, expected) in [(0, false), (1, true)] {
      let told = Told {
        kept: kept.clone(),
        omitted,
        stops: [Some("companions"), None],
        references: vec![reference(None)],
        headers: [Some(cut()), second.clone()],
        ..Told::default()
      };
      assert_eq!(told.reads()[0], expected, "{second:?} {omitted}");
    }
  }
}
