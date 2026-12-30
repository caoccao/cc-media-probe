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

//! The search: the reports of every short course and of longer ones taken by chance, each with its neighbors, read, and
//! held to whether a course gives it.

use std::collections::{BTreeMap, HashSet};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use super::course::{Choice, Course, courses, walk};
use super::neighbors::neighbors;
use super::newer::{another, newer};
use super::report::{Form, Report};
use super::terms::{Input, NEWER};
use super::timeline::is_possible;
use crate::later_formats::read;

use cc_media_probe::completeness::Completeness;
use cc_media_probe::error::ErrorRecord;

/// How many of a kind of wrong report are shown.
const SHOWN: usize = 3;
/// Of how many short courses one is taken. Each search is kept to a few seconds in a build that is not optimized, as the
/// maintainer asked on 2026-12-30.
const EVERY: usize = 101;
/// How many longer courses are taken, how many whose reports a newer version wrote, how many whose reports an error
/// holds, how many of which a completeness is read alone, and how many neighbors of each of their reports.
const LONGER: usize = 40;
const OF_A_NEWER_VERSION: usize = 18;
const HELD_BY_AN_ERROR: usize = 15;
const ESTABLISHED: usize = 15;
/// How many courses of many requests are taken, and how many of these stand in a row at the most.
const MANY: usize = 4_000;
const LONGEST_ROW: usize = 8;
const NEIGHBORS: usize = 40;
/// How many requests more than it names a completeness alone is searched with: one for each of two limits. One that is
/// not needed was opened, and tells nothing.
const MORE: usize = 2;

/// The reports read so far and those that were read otherwise than a course says.
#[derive(Default)]
struct Found {
  /// The hash of each report, so that none is read twice.
  known: HashSet<u64>,
  /// How many of them were too much to decide.
  undecided: usize,
  /// How many were wrong of each kind, and the shortest of them.
  wrong: BTreeMap<(&'static str, bool), (usize, Vec<String>)>,
}

impl Found {
  /// Whether the report was not read in that form before.
  fn is_new(&mut self, report: &Report, form: Form) -> bool {
    let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one((report, form));
    self.known.insert(hash)
  }

  /// Reads the report in that form and compares.
  fn check(&mut self, what: &'static str, report: &Report, form: Form) {
    if !self.is_new(report, form) {
      return;
    }
    let expected = match form {
      Form::Completeness => is_possible(&report.established(MORE), form),
      _ => is_possible(report, form),
    };
    match expected {
      Some(expected) => self.compare(what, report, form, expected),
      None => self.undecided = self.undecided.saturating_add(1),
    }
  }

  /// Reads the report in that form and compares it to what is `expected` of it.
  fn compare(&mut self, what: &'static str, report: &Report, form: Form, expected: bool) {
    let written = report.written(form);
    let read = match form {
      Form::Alone => read(&written).map(drop),
      Form::Completeness => serde_json::from_value::<Completeness>(written)
        .map(drop)
        .map_err(|error| error.to_string()),
      _ => serde_json::from_value::<ErrorRecord>(written)
        .map(drop)
        .map_err(|error| error.to_string()),
    };
    if read.is_ok() == expected {
      return;
    }
    let (count, shown) = self.wrong.entry((what, expected)).or_default();
    *count = count.saturating_add(1);
    shown.push(format!("{form:?} {report:?} {}", read.err().unwrap_or_default()));
    shown.sort_by_key(String::len);
    shown.truncate(SHOWN);
  }

  /// Fails where a report that a course gives was refused, where one was taken that none gives, or where fewer than
  /// `least` were read.
  fn finish(&self, least: usize) {
    let count = self.known.len();
    let wrong = |expected: bool| {
      let of_that = self.wrong.iter().filter(|((_, own), _)| *own == expected);
      of_that.map(|(_, (count, _))| *count).sum::<usize>()
    };
    let (refused, taken) = (wrong(true), wrong(false));
    let shown: Vec<String> = self
      .wrong
      .iter()
      .map(|((what, expected), (number, all))| {
        let all = all.join("\n    ");
        format!("  {what}, expected {expected}: {number} times\n    {all}\n")
      })
      .collect();
    assert!(
      self.wrong.is_empty(),
      "of {count} reports, {refused} refused and {taken} taken:\n{}",
      shown.concat()
    );
    assert!(count > least, "{count}");
    // One in twenty can be too much to decide, or the search says less than it seems to.
    let undecided = self.undecided;
    assert!(undecided.saturating_mul(20) < count, "{undecided} of {count}");
  }
}

/// What the courses of two steps give and what differs from it in one thing.
#[test]
fn takes_the_reports_that_a_short_course_gives_and_no_other() {
  let mut found = Found::default();
  let mut courses: Vec<Course> = courses(2).into_iter().collect();
  courses.sort();
  for report in courses.iter().step_by(EVERY).flat_map(Report::given_by) {
    assert!(is_possible(&report, Form::Alone) != Some(false), "{report:?}");
    found.check("nothing", &report, Form::Alone);
    for (what, neighbor) in neighbors(&report) {
      found.check(what, &neighbor, Form::Alone);
    }
  }
  found.finish(1_500);
}

/// The reports around `report` that are tried: some that differ from it in one thing, and as many that differ in two,
/// which some need to contradict themselves, as the review of plan revision 296 found.
fn around(report: &Report, choice: &mut Choice) -> Vec<(&'static str, Report)> {
  let near = neighbors(report);
  let mut some: Vec<(&'static str, Report)> = Vec::new();
  for _ in 0..NEIGHBORS {
    let one = &near[choice.below(near.len())];
    some.push(one.clone());
    if choice.below(4) == 0 {
      let further = neighbors(&one.1);
      for _ in 0..3 {
        some.push(further[choice.below(further.len())].clone());
      }
    }
  }
  some
}

/// One of the reports that the course gives. Half of them keep few of its reasons, so that what was counted has to be
/// told from the rest.
fn one_given_by(course: &Course, choice: &mut Choice) -> Report {
  let count = 1 << course.recorded.len();
  let kept = choice.below(count);
  let is_short = choice.below(2) == 0;
  Report::keeping(course, if is_short { kept & choice.below(count) } else { kept })
}

/// Courses of three to six steps, which are too many to take each, and which join what the short ones have apart, as
/// the review of plan revision 294 asked: a limit that had stopped another part behind what was read out of a
/// companion.
#[test]
fn takes_the_reports_that_a_longer_course_gives_and_no_other() {
  let (mut found, mut choice) = (Found::default(), Choice::new());
  for length in (3..=6).cycle().take(LONGER) {
    let report = another(&one_given_by(&walk(length, &mut choice), &mut choice), &mut choice);
    assert!(is_possible(&report, Form::Alone) != Some(false), "{report:?}");
    found.check("nothing", &report, Form::Alone);
    for (what, neighbor) in around(&report, &mut choice) {
      found.check(what, &neighbor, Form::Alone);
    }
  }
  found.finish(1_000);
}

/// The same as a newer version could have written them, as the review of plan revision 296 asked, which found an entry
/// of a newer outcome that was one thing for one check and another for the next.
#[test]
fn takes_what_a_newer_version_can_have_written_and_no_other() {
  let (mut found, mut choice) = (Found::default(), Choice::new());
  for length in (1..=6).cycle().take(OF_A_NEWER_VERSION) {
    let given = one_given_by(&walk(length, &mut choice), &mut choice);
    let report = newer(&given, &mut choice);
    assert!(is_possible(&report, Form::Alone) != Some(false), "{report:?}");
    found.check("nothing", &report, Form::Alone);
    for (what, neighbor) in around(&report, &mut choice) {
      found.check(what, &neighbor, Form::Alone);
    }
  }
  found.finish(500);
}

/// The same with rows of requests between the others that gave nothing, of an outcome that only a newer version knows,
/// too many for a search over all that can have become of them. What such a report gives is taken all the same, as the
/// review of plan revision 298 asked, where one request of nine alone explained a report.
#[test]
fn takes_what_a_course_of_many_requests_gives() {
  let (mut found, mut choice) = (Found::default(), Choice::new());
  for length in (4..=10).cycle().take(MANY) {
    let given = one_given_by(&walk(length, &mut choice), &mut choice);
    let mut report = newer(&given, &mut choice);
    let places = report.entries.len().saturating_add(usize::from(given.can_go_on()));
    if places == 0 {
      continue;
    }
    for _ in 0..=choice.below(3) {
      report = report.padded(choice.below(places), LONGEST_ROW.min(1 << choice.below(4)));
    }
    if found.is_new(&report, Form::Alone) {
      found.compare("nothing", &report, Form::Alone, true);
    }
  }
  found.finish(1_000);
}

/// What was established alone, without what it is of: it is taken where some report can hold it, as that review asked,
/// which read a completeness in which one companion had given an answer and failed.
#[test]
fn takes_what_a_course_establishes_and_no_other() {
  let (mut found, mut choice) = (Found::default(), Choice::new());
  for length in (1..=5).cycle().take(ESTABLISHED) {
    let given = one_given_by(&walk(length, &mut choice), &mut choice);
    let report = if choice.below(2) == 0 {
      newer(&given, &mut choice)
    } else {
      another(&given, &mut choice)
    };
    for (what, neighbor) in around(&report, &mut choice) {
      found.check(what, &neighbor, Form::Completeness);
    }
  }
  found.finish(500);
}

/// The errors that hold such a report or its first reasons alone, for the source that failed in it, for each one that
/// can have by a newer outcome, and for none.
#[test]
fn takes_the_errors_that_a_course_gives_and_no_other() {
  let (mut found, mut choice) = (Found::default(), Choice::new());
  for length in (1..=5).cycle().take(HELD_BY_AN_ERROR) {
    let given = one_given_by(&walk(length, &mut choice), &mut choice);
    let report = if choice.below(2) == 0 {
      newer(&given, &mut choice)
    } else {
      given
    };
    let mut all = around(&report, &mut choice);
    all.push(("nothing", report));
    for (what, neighbor) in all {
      let has_failed = |entry: &&str| ["failed", NEWER].contains(entry);
      let entries = (1..).zip(&neighbor.entries).filter(|(_, entry)| has_failed(entry));
      let failed = (neighbor.input != Input::Opened)
        .then_some(0)
        .into_iter()
        .chain(entries.map(|(source, _)| source));
      for source in failed {
        found.check(what, &neighbor, Form::Partial(source));
        if let Some(observed) = neighbor.observed() {
          found.check(what, &observed, Form::Observed(Some(source)));
        }
      }
      if let Some(observed) = neighbor.observed() {
        found.check(what, &observed, Form::Observed(None));
      }
    }
  }
  found.finish(500);
}
