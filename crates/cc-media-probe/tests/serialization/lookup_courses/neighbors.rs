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

//! The reports that differ from one in one thing, each with what it is.

use super::report::{Report, part_place};
use super::terms::{
  Cause, HEADERS, Header, IN_COMPANIONS, Input, LASTING, LATER_KIND, LATER_LIMIT, LATER_LIMITS, LATER_PART, LIMITS,
  NEWER, OF_A_STRUCTURE, OF_NO_COMPANION, OUTCOMES, SEARCHES, STORAGE, Search, place_of, reason_of,
};

/// What a report changes, by name, and the report changed.
type Neighbor = (&'static str, Report);

/// The causes that a report of those entries can be given more.
fn causes_beside(entries: &[&'static str]) -> Vec<Cause> {
  let of_the_companions = |kind, limit| ("companions", None, kind, limit);
  let mut causes = vec![
    of_the_companions("companion_name_unavailable", None),
    of_the_companions("truncated_input", None),
    of_the_companions("limit_exhausted", Some("bytes_read")),
    ("discovery", None, "truncated_input", None),
  ];
  causes.push(of_the_companions("limit_exhausted", Some(OF_NO_COMPANION)));
  for limit in LASTING.into_iter().chain(STORAGE).chain(LATER_LIMITS) {
    causes.push(of_the_companions("companion_limited", Some(limit)));
    causes.push(of_the_companions("limit_exhausted", Some(limit)));
  }
  let of_discovery = STORAGE
    .into_iter()
    .chain(LATER_LIMITS)
    .chain(["bytes_read", OF_NO_COMPANION]);
  causes.extend(of_discovery.map(|limit| ("discovery", None, "limit_exhausted", Some(limit))));
  causes.push(("timing", None, LATER_KIND, None));
  for (source, outcome) in (1..).zip(entries) {
    let of_the_source = |part, kind, limit| (part, Some(source), kind, limit);
    causes.extend(["companions", "timing"].map(|part| of_the_source(part, "truncated_input", None)));
    causes.extend(["companions", "timing"].map(|part| of_the_source(part, "source_failed", None)));
    causes.extend(["companions", "timing"].map(|part| of_the_source(part, OF_A_STRUCTURE, None)));
    for part in IN_COMPANIONS {
      causes.extend(["truncated_input", "source_failed"].map(|kind| of_the_source(part, kind, None)));
      causes.extend(["bytes_read", "working_memory"].map(|limit| of_the_source(part, "limit_exhausted", Some(limit))));
    }
    causes.push(of_the_source("timing", LATER_KIND, None));
    causes.push(of_the_source(LATER_PART, "truncated_input", None));
    causes.push(of_the_source("timing", "limit_exhausted", Some(LATER_LIMIT)));
    let answers = OUTCOMES
      .into_iter()
      .filter(|(own, _, _)| !["opened", "failed"].contains(own));
    let given = answers.filter(|(own, _, _)| *outcome == NEWER || own == outcome);
    causes.extend(given.map(|(_, kind, limit)| of_the_source("companions", kind, limit)));
  }
  causes.extend(["companions", "discovery", "timing"].map(|part| (part, None, "source_failed", None)));
  for kind in ["source_failed", "truncated_input", OF_A_STRUCTURE] {
    causes.extend(IN_COMPANIONS.map(|part| (part, None, kind, None)));
    causes.push((IN_COMPANIONS[0], Some(0), kind, None));
  }
  causes.push((IN_COMPANIONS[0], None, "limit_exhausted", Some("bytes_read")));
  causes
}

/// The causes that the header of a further stream can have beside those entries, by its part.
fn causes_of_a_header(part: &'static str, entries: &[&'static str]) -> Vec<Cause> {
  let mut causes = vec![
    (part, None, "truncated_input", None),
    (part, None, "companion_name_unavailable", None),
  ];
  causes.extend(STORAGE.map(|limit| (part, None, "limit_exhausted", Some(limit))));
  causes.extend(
    LASTING
      .into_iter()
      .chain(STORAGE)
      .chain(LATER_LIMITS)
      .map(|limit| (part, None, "companion_limited", Some(limit))),
  );
  for (source, outcome) in (1..).zip(entries) {
    let (kind, limit) = match *outcome {
      NEWER | "opened" => ("truncated_input", None),
      _ => reason_of(outcome),
    };
    causes.push((part, Some(source), kind, limit));
    if *outcome == NEWER {
      causes.push((part, Some(source), "companion_not_found", None));
    }
  }
  causes.push((part, None, "companion_not_found", None));
  causes.push((part, None, "source_failed", None));
  causes
}

/// Collects the reports that differ from `report` in one thing.
struct Neighbors<'report> {
  report: &'report Report,
  found: Vec<Neighbor>,
}

impl Neighbors<'_> {
  /// Adds the report with that change.
  fn add(&mut self, what: &'static str, change: impl FnOnce(&mut Report)) {
    let mut other = self.report.clone();
    change(&mut other);
    self.found.push((what, other));
  }

  /// Adds those of other requests and of other counts.
  fn add_requests(&mut self) {
    for place in 0..self.report.entries.len() {
      for outcome in OUTCOMES.map(|(outcome, _, _)| outcome).into_iter().chain([NEWER]) {
        self.add("the outcome of an entry", |report| report.entries[place] = outcome);
      }
    }
    for input in [Input::Opened, Input::Failed, Input::Newer] {
      self.add("the outcome of the probed file", |report| report.input = input);
    }
    for (source, outcome) in (1..).zip(&self.report.entries) {
      self.add("a source that gave bytes", |report| {
        report.giver = Some(source);
        report.dry = report.dry.filter(|dry| *dry != source);
      });
      self.add("a source that gave none", |report| {
        report.dry = Some(source);
        report.giver = report.giver.filter(|giver| *giver != source);
      });
      // An alias was opened, and is that of an earlier source.
      for first in (0..source).filter(|_| ["opened", NEWER].contains(outcome)) {
        self.add("a source opened once more", |report| {
          report.alias = Some((source, first));
        });
        self.add("a source opened once more that gave none", |report| {
          (report.alias, report.dry) = (Some((source, first)), Some(source));
          report.giver = report.giver.filter(|giver| *giver != source);
        });
      }
    }
    for kind in ["companion_not_found", "companion_declined"] {
      self.add("a reason of an entry of a newer outcome", |report| {
        report.unknown_reason = Some(kind);
      });
    }
    for (outcome, _, _) in OUTCOMES {
      self.add("an entry more", |report| report.entries.push(outcome));
      self.add("an entry and a source opened more", |report| {
        report.entries.push(outcome);
        report.opens = report.opens.saturating_add(1);
      });
    }
    self.add("an entry less", |report| {
      report.entries.pop();
      (report.alias, report.giver, report.dry) = (None, None, None);
      report.listed = report.listed.min(report.entries.len());
    });
    self.add("a source opened more", |report| {
      report.opens = report.opens.saturating_add(1);
    });
    self.add("a source opened less", |report| {
      report.opens = report.opens.saturating_sub(1);
    });
  }

  /// Adds those of other reasons and of others in another order. A part that had none gets its first with it, and a
  /// limit that stopped nothing before is paired with the part.
  fn add_reasons(&mut self) {
    for cause in causes_beside(&self.report.entries) {
      let (part, _, _, limit) = cause;
      let place = part_place(part);
      if self.report.firsts.contains_key(&place) {
        self.add("the first reason of a part", |report| {
          report.firsts.insert(place, cause);
        });
      }
      for at in 0..=self.report.kept.len() {
        let mut with_it = |what, takes_the_limit: bool| {
          self.add(what, |report| {
            report.firsts.entry(place).or_insert(cause);
            report.kept.insert(at, cause);
            if let Some(limit) = limit.filter(|_| takes_the_limit) {
              report.stops.entry(place_of(limit)).or_insert(place);
            }
          });
        };
        with_it("a reason more", false);
        with_it("a reason and its limit more", true);
      }
    }
    for place in 0..self.report.kept.len() {
      self.add("a reason less", |report| {
        report.kept.remove(place);
      });
      self.add("a reason counted", |report| {
        report.kept.remove(place);
        report.omitted_reasons = report.omitted_reasons.saturating_add(1);
      });
      for other in 0..place {
        self.add("the order of two reasons", |report| report.kept.swap(place, other));
      }
    }
    let parts: Vec<usize> = self.report.firsts.keys().copied().collect();
    for place in parts {
      self.add("a part less", |report| {
        report.firsts.remove(&place);
        report.kept.retain(|(part, _, _, _)| part_place(part) != place);
        report.stops.retain(|_, part| *part != place);
      });
    }
    self.add("a reason counted more", |report| {
      report.omitted_reasons = report.omitted_reasons.saturating_add(1);
    });
    self.add("a reason counted less", |report| {
      report.omitted_reasons = report.omitted_reasons.saturating_sub(1);
    });
  }

  /// Adds those of another state of a header, with its reason in each place, counted, or neither.
  fn add_headers(&mut self) {
    for (stream, part) in HEADERS.into_iter().enumerate() {
      if self.report.headers[stream].is_some() {
        self.add("a header less", |report| report.headers[stream] = None);
        continue;
      }
      let causes = causes_of_a_header(part, &self.report.entries);
      for (cause, search) in causes
        .into_iter()
        .flat_map(|cause| SEARCHES.map(|search| (cause, search)))
      {
        let (_, _, kind, limit) = cause;
        let is_unread = kind.starts_with("companion") || kind == "source_failed";
        if search == Search::Began && !is_unread {
          continue;
        }
        let (place, count) = (part_place(part), self.report.kept.len());
        let mut with_it = |what, at: Option<usize>| {
          self.add(what, |report| {
            report.headers[stream] = Some(Header { kind, limit, search });
            report.firsts.entry(place).or_insert(cause);
            if let Some(limit) = limit {
              let stopped = if kind == "companion_limited" {
                "companions"
              } else {
                part
              };
              report.stops.entry(place_of(limit)).or_insert(part_place(stopped));
            }
            match at {
              Some(at) => report.kept.insert(at, cause),
              None => report.omitted_reasons = report.omitted_reasons.saturating_add(1),
            }
          });
        };
        // A request's reason that names no source is none, so only the state can hold it.
        let is_whole = !["companion_not_found", "companion_declined"].contains(&kind) || cause.1.is_some();
        for at in (0..=count).filter(|_| is_whole) {
          with_it("a header more", Some(at));
        }
        with_it("a header more, its reason counted", None);
      }
      break;
    }
  }

  /// Adds those whose headers lost their fields to a limit of the storage, for a reason in each place or counted.
  fn add_losses(&mut self) {
    let count = self.report.kept.len();
    let streams = HEADERS.into_iter().zip(self.report.headers);
    let lost = streams.filter_map(|(part, header)| Some((part, header?)));
    for (part, limit) in lost
      .flat_map(|(part, header)| STORAGE.map(|limit| (part, header, limit)))
      .filter(|(_, header, limit)| header.can_lose_its_fields_to(limit))
      .map(|(part, _, limit)| (part, limit))
    {
      let cause = (part, None, "limit_exhausted", Some(limit));
      let stop = |report: &mut Report| {
        report.stops.entry(place_of(limit)).or_insert(part_place(part));
      };
      for at in 0..=count {
        self.add("a header's fields lost", |report| {
          report.kept.insert(at, cause);
          stop(report);
        });
      }
      self.add("a header's fields lost, the reason counted", |report| {
        report.omitted_reasons = report.omitted_reasons.saturating_add(1);
        stop(report);
      });
    }
  }

  /// Adds those of other limits that stopped a part.
  fn add_limits(&mut self) {
    let parts: Vec<usize> = self.report.firsts.keys().copied().collect();
    for limit in 0..LIMITS.len() {
      self.add("a limit less", |report| {
        report.stops.remove(&limit);
      });
      for part in &parts {
        self.add("a limit that stopped a part", |report| {
          report.stops.insert(limit, *part);
        });
        for count in 1..=2_usize {
          self.add("a limit and reasons counted", |report| {
            report.stops.insert(limit, *part);
            report.omitted_reasons = report.omitted_reasons.saturating_add(count);
          });
        }
      }
    }
  }

  /// Adds those of other references.
  fn add_references(&mut self) {
    self.add("the reference without a name", |report| report.lists_nameless ^= true);
    self.add("the reference of no entry", |report| report.lists_another ^= true);
    for listed in (0..=self.report.entries.len()).filter(|listed| *listed != self.report.listed) {
      self.add("the references of the entries", |report| report.listed = listed);
    }
    self.add("the references counted", |report| {
      report.omitted_references = usize::from(report.omitted_references == 0);
    });
    self.add("the reference of no entry, counted", |report| {
      (report.lists_another, report.omitted_references) = (false, 1);
    });
  }
}

/// The reports that differ from `report` in one thing.
pub(super) fn neighbors(report: &Report) -> Vec<Neighbor> {
  let mut neighbors = Neighbors {
    report,
    found: Vec::new(),
  };
  neighbors.add_requests();
  neighbors.add_reasons();
  neighbors.add_headers();
  neighbors.add_losses();
  neighbors.add_limits();
  neighbors.add_references();
  neighbors.found
}
