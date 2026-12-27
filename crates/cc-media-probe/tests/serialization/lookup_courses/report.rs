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

//! `Report`, what a report says of a lookup, alone or in an error: its JSON, and the reports that a course gives.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::course::Course;
use super::terms::{
  Cause, HEADERS, Header, IN_COMPANIONS, Input, LASTING, LATER_PART, LIMITS, NEWER, Search, place_of, reason_of,
};
use crate::companion_lookup::stopped;
use crate::fixtures::{
  companion_source, failed_primary, failure_of, observing, primary_source, stream, with, with_partial, with_sources,
};
use crate::later_formats::{object_file, report_of};

/// The parts of these reports in the order of the record, each with the status that says that it fell short, but for
/// the one of a newer version, whose status this one does not know.
const PARTS: [(&str, Option<&str>); 5] = [
  ("discovery", Some("incomplete")),
  ("headers", Some("incomplete")),
  ("timing", Some("cut_short")),
  ("companions", Some("cut_short")),
  (LATER_PART, None),
];

/// The bytes that the sources gave together, enough for each of them.
const BYTES: u64 = 64;
/// Those of the one that says how many it gave.
const GIVEN: u64 = 2;

/// The place of the part in the record.
pub(super) fn part_place(part: &str) -> usize {
  let name = part.split(' ').next().unwrap();
  PARTS.iter().position(|(own, _)| *own == name).unwrap()
}

/// What holds the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Form {
  /// Nothing: a probe returned it, or it is read on its own.
  Alone,
  /// An error whose source of that number failed after the inventory.
  Partial(usize),
  /// An error that ended the probe ahead of the inventory, so that it has its first reasons and its source table alone,
  /// where the source of that number failed or for another cause.
  Observed(Option<usize>),
  /// What was established alone, without the sources, the streams and the references that it is of.
  Completeness,
}

/// What a report says of its companions and of what lies in them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Report {
  pub(super) entries: Vec<&'static str>,
  pub(super) input: Input,
  pub(super) opens: usize,
  /// The number of a source that was opened once more, and that of the first one which it was.
  pub(super) alias: Option<(usize, usize)>,
  /// The kind of the reason that each entry of a newer outcome holds, which says no more than its outcome does.
  pub(super) unknown_reason: Option<&'static str>,
  /// The number of a source that gave bytes by its entry, and that of one that gave none.
  pub(super) giver: Option<usize>,
  pub(super) dry: Option<usize>,
  /// What the state of each stream's header holds.
  pub(super) headers: [Option<Header>; 2],
  /// The first reason of each part, by its place.
  pub(super) firsts: BTreeMap<usize, Cause>,
  pub(super) kept: Vec<Cause>,
  /// The limits that stopped a part, each with the first that it did, by their places.
  pub(super) stops: BTreeMap<usize, usize>,
  pub(super) omitted_reasons: usize,
  /// Whether it lists a companion without a name and one that no entry requested, and how many of those of the entries,
  /// the first ones.
  pub(super) lists_nameless: bool,
  pub(super) lists_another: bool,
  pub(super) listed: usize,
  pub(super) omitted_references: usize,
}

/// The JSON of the cause.
fn written_cause((part, source, kind, limit): &Cause) -> Value {
  let mut words = part.split(' ');
  let mut reason = json!({ "part": words.next(), "reason": { "kind": kind } });
  if let Some(stream) = words.next() {
    reason["stream"] = json!(stream.parse::<usize>().unwrap());
  }
  if let Some(limit) = limit {
    reason["reason"]["limit"] = json!(limit);
  }
  if let Some(source) = source {
    reason["source_identifier"] = json!(source.to_string());
  }
  reason
}

impl Report {
  /// Its JSON in that form.
  pub(super) fn written(&self, form: Form) -> Value {
    let sources = self.sources();
    let error = |failed: usize| {
      let identity = sources[failed].get("attempted_identity");
      failure_of(&failed.to_string(), identity, &json!(sources))
    };
    let mut written = match form {
      Form::Alone => return self.alone(&sources),
      Form::Completeness => {
        let mut completeness = self.alone(&sources)["completeness"].take();
        // Its statuses say what its reasons do, and that lookup was on.
        let falls_short = self.firsts.contains_key(&part_place("headers"));
        completeness["headers"] = json!(if falls_short { "incomplete" } else { "complete" });
        if completeness["companions"] == "not_applicable" {
          completeness["companions"] = json!("complete");
        }
        return completeness;
      }
      Form::Partial(failed) => {
        let mut partial = error(failed);
        partial.as_object_mut().unwrap().remove("observations");
        let report = self.alone(&sources);
        partial["record"] = report["completeness"]["record"].clone();
        with_partial(partial, report)
      }
      Form::Observed(failed) => {
        let cause = json!({ "reason": { "kind": "truncated_input" } });
        let ended = || observing(stopped(&cause, &cause), &json!(sources));
        let mut observed = with(failed.map_or_else(ended, error), "format", json!("dvd_video"));
        observed["record"] = self.alone(&sources)["completeness"]["record"].clone();
        observed
      }
    };
    written["usage"]["sources_opened"] = json!(self.opens);
    written["usage"]["bytes_read"] = json!(BYTES);
    written
  }

  /// The JSON of its source table.
  fn sources(&self) -> Vec<Value> {
    let entries = (1..).zip(&self.entries).map(|(source, outcome): (usize, &&str)| {
      let entry = companion_source(&source.to_string(), outcome);
      if let Some(kind) = self.unknown_reason.filter(|_| *outcome == NEWER) {
        return with(entry, "reason", json!({ "kind": kind }));
      }
      if ["opened", "failed", NEWER].contains(outcome) {
        return entry;
      }
      let (kind, limit) = reason_of(outcome);
      let written = if limit.is_some() { "limit_reached" } else { outcome };
      let own = written_cause(&("companions", None, kind, limit));
      with(
        companion_source(&source.to_string(), written),
        "reason",
        own["reason"].clone(),
      )
    });
    let input = match self.input {
      Input::Opened => primary_source(),
      Input::Failed => failed_primary(),
      Input::Newer => with(primary_source(), "outcome", json!(NEWER)),
    };
    let mut sources: Vec<Value> = std::iter::once(input).chain(entries).collect();
    if let Some(giver) = self.giver {
      sources[giver]["bytes_read"] = json!(GIVEN);
    }
    if let Some(dry) = self.dry {
      sources[dry]["bytes_read"] = json!(0);
    }
    if let Some((alias, first)) = self.alias {
      sources[alias]["alias_of"] = json!(first.to_string());
    }
    sources
  }

  /// Its JSON beside those sources.
  fn alone(&self, sources: &[Value]) -> Value {
    let streams = (0..).zip(&self.headers).map(|(index, header)| {
      let stream = stream(index, "audio");
      let Some(header) = header else { return stream };
      let is_unread = header.kind.starts_with("companion") || header.kind == "source_failed";
      let state = match header.search {
        Search::GaveFields => "partially_parsed_for_lack_of_bytes",
        Search::None if is_unread => "not_attempted",
        _ => "not_found_within_budget",
      };
      let own = written_cause(&(HEADERS[index], None, header.kind, header.limit));
      with(
        stream,
        "header_status",
        json!({ "state": state, "reason": own["reason"] }),
      )
    });
    let mut report = with(report_of("dvd_video"), "streams", streams.collect());
    let mut references = Vec::new();
    if self.lists_nameless {
      references.push(object_file("", &json!({ "kind": "companion_name_unavailable" })));
    }
    if self.lists_another {
      references.push(object_file("VTS_01_9.VOB", &Value::Null));
    }
    for entry in sources[1..].iter().take(self.listed) {
      let asked = &entry["attempted_identity"];
      references.push(json!({
        "kind": "expected_companion", "identifier": asked["identifier"], "location": asked["requested_name"],
      }));
    }
    let is_expected = !references.is_empty() || !self.entries.is_empty() || self.omitted_references > 0;
    report = with_sources(report, json!(sources));
    report["usage"]["sources_opened"] = json!(self.opens);
    report["usage"]["bytes_read"] = json!(BYTES);
    report["external_references"] = json!(references);
    let completeness = &mut report["completeness"];
    completeness["companions"] = json!(if is_expected { "complete" } else { "not_applicable" });
    for (part, status) in self.firsts.keys().map(|place| PARTS[*place]) {
      if let Some(status) = status {
        completeness[part] = json!(status);
      }
    }
    let is_short = self.headers.iter().any(Option::is_some);
    completeness["headers"] = json!(if is_short { "incomplete" } else { "complete" });
    completeness["reasons"] = self.kept.iter().map(written_cause).collect();
    let record = &mut completeness["record"];
    let mut exhausted: Vec<usize> = self.stops.keys().copied().collect();
    if self.omitted_reasons > 0 {
      exhausted.push(place_of("retained_data"));
    }
    exhausted.sort_unstable();
    exhausted.dedup();
    record["exhausted"] = exhausted.iter().map(|place| json!(LIMITS[*place])).collect();
    let stops = self.stops.iter();
    record["first_stopped"] = stops
      .map(|(limit, part)| json!({ "limit": LIMITS[*limit], "part": PARTS[*part].0 }))
      .collect();
    record["first_reasons"] = self.firsts.values().map(written_cause).collect();
    record["omitted_reasons"] = json!(self.omitted_reasons.to_string());
    record["omitted_references"] = json!(self.omitted_references.to_string());
    report
  }

  /// What an error keeps of it that ended the probe ahead of the inventory: no stream, so nothing where it says
  /// anything of one, and no more of the parts than their first reasons.
  pub(super) fn observed(&self) -> Option<Report> {
    let names_none = |cause: &Cause| HEADERS.iter().chain(&IN_COMPANIONS).all(|part| *part != cause.0);
    let is_of_no_stream = self.headers.iter().all(Option::is_none) && self.firsts.values().all(names_none);
    is_of_no_stream.then(|| Report {
      kept: Vec::new(),
      omitted_reasons: 0,
      lists_nameless: false,
      lists_another: false,
      listed: 0,
      omitted_references: 0,
      ..self.clone()
    })
  }

  /// What the report established alone, which leaves open what became of each request and how many more were made than
  /// it names, as many as `more`, and one where a header lies in a companion that no reason names.
  pub(super) fn established(&self, more: usize) -> Report {
    let given = || self.kept.iter().chain(self.firsts.values());
    let named = given()
      .filter_map(|(_, source, _, _)| *source)
      .max()
      .unwrap_or_default();
    let lies_in_another = given().any(|(part, source, _, _)| IN_COMPANIONS.contains(part) && source.is_none());
    let more = more.saturating_add(usize::from(lies_in_another));
    Report {
      entries: vec![NEWER; named.saturating_add(more)],
      input: Input::Newer,
      opens: 0,
      alias: None,
      unknown_reason: None,
      giver: None,
      dry: None,
      headers: [None, None],
      lists_nameless: false,
      lists_another: false,
      listed: 0,
      ..self.clone()
    }
  }

  /// Whether the reason is the first of its part.
  pub(super) fn leads_with(&self, cause: &Cause) -> bool {
    self.firsts.get(&part_place(cause.0)) == Some(cause)
  }

  /// Whether the course that gave the report can have gone on with a request: no source failed, and no limit ended
  /// lookup.
  pub(super) fn can_go_on(&self) -> bool {
    let mut recorded = self.kept.iter().chain(self.firsts.values());
    let has_failed = self.input == Input::Failed || self.entries.contains(&"failed");
    let has_ended = LASTING.iter().any(|limit| self.stops.contains_key(&place_of(limit)));
    !has_failed && !has_ended && !recorded.any(|(_, _, kind, _)| *kind == "source_failed")
  }

  /// The report with as many requests of a newer outcome more ahead of the one at that place, or at the end, of which
  /// nothing is told, so that they gave nothing. A course that has the request there can have made them right before
  /// it.
  pub(super) fn padded(&self, place: usize, count: usize) -> Report {
    let moved = |source: usize| {
      if source > place {
        source.saturating_add(count)
      } else {
        source
      }
    };
    let of_a_cause = |(part, source, kind, limit): &Cause| (*part, source.map(moved), *kind, *limit);
    let mut padded = self.clone();
    padded.entries.splice(place..place, vec![NEWER; count]);
    padded.alias = self.alias.map(|(alias, first)| (moved(alias), moved(first)));
    padded.giver = self.giver.map(moved);
    padded.dry = self.dry.map(moved);
    padded.kept = self.kept.iter().map(of_a_cause).collect();
    padded.firsts = self
      .firsts
      .iter()
      .map(|(part, first)| (*part, of_a_cause(first)))
      .collect();
    padded.listed = moved(self.listed);
    padded
  }

  /// The reports that a course gives: every other reason kept or counted, and its references listed but for those that
  /// it left out.
  pub(super) fn given_by(course: &Course) -> Vec<Report> {
    let masks = 0..1_usize << course.recorded.len();
    masks.map(|mask| Report::keeping(course, mask)).collect()
  }

  /// The one that keeps the reasons whose places are set in the `mask`.
  pub(super) fn keeping(course: &Course, mask: usize) -> Report {
    let is_kept = |(place, _): &(usize, &Cause)| mask >> place & 1 == 1;
    let recorded = course.recorded.iter().enumerate();
    let kept: Vec<Cause> = recorded.filter(is_kept).map(|(_, cause)| *cause).collect();
    let is_listed = !course.omits_a_companion;
    Report {
      entries: course.entries.clone(),
      input: course.input,
      opens: course.opens,
      alias: None,
      unknown_reason: None,
      giver: None,
      dry: None,
      headers: course.headers,
      firsts: course.firsts(),
      omitted_reasons: course.recorded.len().saturating_sub(kept.len()),
      kept,
      stops: course.stops(),
      lists_nameless: course.is_nameless && is_listed,
      lists_another: course.refused_for_good && is_listed,
      listed: if is_listed { course.entries.len() } else { 0 },
      omitted_references: if is_listed { 0 } else { 2 },
    }
  }
}
