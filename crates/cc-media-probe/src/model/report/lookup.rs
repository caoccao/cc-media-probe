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

//! Whether some course of companion lookup gives what a report says of its companions: their causes, the order of the
//! reasons, the sources opened, the external references and the count of omitted reasons (`api.md` sections 5.3, 6.12,
//! 6.14 and 13).
//!
//! Most of it is said outright. What is left open is tried in turn, and one way that explains it all is enough:
//!
//! - **The limit that refused a companion** of which only the external reference tells: each that can have
//!   (`can_have_refused`), as the review of plan revision 292 asked, whose search found one by the limit of the sources
//!   opened beside a usage of none, and one by the storage beside a failure that had ended lookup.
//! - **The cause of a companion** of which only a reference tells that was not kept: that no name could be built, or
//!   one of those limits; or another part had found it.
//! - **A limit of the storage that stopped the companions first,** ahead of the reasons that name it: it can have
//!   refused a companion too, for a reason that was counted.
//! - **The companion that a limit refused** and no reference names: one that an entry requested later, where the limit
//!   had room again, or one whose reference was not kept.
//!
//! What every way has is asked ahead of them all (`super::every_way`).
//!
//! An error that holds a report is held to the same with what it says beside it (`Beside`).

use std::collections::HashSet;

use super::MediaReport;
use super::companions::{
  Referenced, another_can_have_found, causes_not_given, header_requests_exist, lost_an_unrequested,
  refuses_a_companion, requests, unrequested_by_the_headers, untold_by_the_headers,
};
use super::constants::{SHORTFALL_MESSAGE, UNCOUNTED_REASON_MESSAGE, UNREFERENCED_COMPANION_MESSAGE};
use super::header_reasons::{header_reasons, header_reasons_not_kept, leaves_its_end_open, lost_fields};
use crate::completeness::{
  COMPANION_LOOKUP_MESSAGE, Counted, Course, Evidence, Finder, HeaderState, Lacking, NAME_UNAVAILABLE, Part,
  PartReason, Reason, ReasonKind, Requested, SOURCE_FAILED, STORAGE_LIMITS, Stated, StatedReason, Streams, Tries,
  can_have_refused, last_request, lasting_causes, lookup_agrees, of_the_unrequested, omitted_at_least,
  stated_reasons_not_kept,
};
use crate::model::Program;
use crate::source::{
  Need, Openings, Requests, Rows, SourceEntry, SourceIdentifier, Told, lookup_counted, opens_leave,
  request_reasons_not_kept,
};

/// What an error says of companion lookup beside the report that it holds.
#[derive(Clone, Copy, Default)]
pub(crate) struct Beside<'error> {
  /// Its own reason, where that is of a companion which was never requested.
  pub(crate) cause: Option<&'error Reason>,
  /// The source in which it names an offset.
  pub(crate) place: Option<SourceIdentifier>,
  /// The source that failed.
  pub(crate) failed: Option<SourceIdentifier>,
  /// The reasons of discovery that the consistency check finds untold in the format's details. The reader has none.
  pub(crate) untold: &'error [StatedReason<'error>],
  /// What that check finds the report to lack for a reason that it does not give. The reader has none.
  pub(crate) lacking: Option<&'error Lacking>,
}

impl MediaReport {
  /// What the report says of its sources beside its table and its usage, with what stands `beside` it: by its reasons,
  /// by the places in them that its diagnostics name, and by its headers. A header lies in a companion where its state
  /// has a companion's reason, and where a reason of the headers for its stream names the source of one, unless either
  /// is of a newer version, which only that version knows (the reviews of plan revisions 292 and 294). Its search had
  /// begun in one unless it was not attempted, and one gave a part of it where a part was read (`api.md` section 5.4).
  pub(super) fn told_of_sources(&self, beside: &Beside<'_>) -> Told {
    let record = self.completeness.record();
    let reasons = || self.completeness.reasons().iter().chain(record.first_reasons());
    let mut told = Told::by(reasons());
    for diagnostic in self
      .diagnostics
      .iter()
      .filter(|diagnostic| diagnostic.offset().is_some())
    {
      told.add_opened(diagnostic.source_identifier());
    }
    if let Some(place) = beside.place {
      told.add_opened(place);
    }
    if let Some(failed) = beside.failed {
      told.add_failure(failed);
    }
    for (_, need) in self.searched_in_companions() {
      told.add_need(need);
    }
    told
  }

  /// The streams whose header was searched for in a companion, each with what that needs of one.
  fn searched_in_companions(&self) -> Vec<(usize, Need)> {
    let reasons = || {
      self
        .completeness
        .reasons()
        .iter()
        .chain(self.completeness.record().first_reasons())
    };
    let in_a_companion: HashSet<usize> = reasons()
      .filter(|reason| *reason.part() == Part::Headers && !reason.reason().is_newer())
      .filter(|reason| {
        reason
          .source_identifier()
          .is_some_and(|source| source != SourceIdentifier::primary())
      })
      .filter_map(PartReason::stream)
      .collect();
    let headers = self
      .streams
      .iter()
      .map(|stream| (stream.index(), stream.header_status()));
    let of_a_companion =
      headers.filter(|(index, status)| status.has_a_known_companions_reason() || in_a_companion.contains(index));
    let needed = of_a_companion.filter_map(|(index, status)| match status.state() {
      HeaderState::NotFoundWithinBudget => Some((index, Need::Searched)),
      HeaderState::PartiallyParsedForLackOfBytes | HeaderState::Malformed => Some((index, Need::Part)),
      _ => None,
    });
    needed.collect()
  }

  /// Checks that some course of lookup gives what the report says of its companions, and what an error says `beside`
  /// it.
  pub(crate) fn lookup_is_explained(&self, beside: &Beside<'_>) -> Result<(), &'static str> {
    let completeness = &self.completeness;
    let ran = requests(self).next().is_some() || completeness.record().charges_lookup();
    if !lookup_agrees(self.given_reasons(), ran) || !header_requests_exist(self, beside.failed) {
      return Err(COMPANION_LOOKUP_MESSAGE);
    }
    let told = self.told_of_sources(beside);
    let rows = Rows::of(&self.sources, &told);
    let record = completeness.record();
    let of_the_states = || header_reasons(&self.streams).map(|(_, reason)| reason);
    let requested = Requested {
      record,
      kept: completeness.reasons(),
      stated: untold_by_the_headers(self).chain(beside.cause).collect(),
      sources: &self.sources,
      told: &told,
      rows: &rows,
      failed: beside.failed,
      has_failed: of_the_states().any(|reason| *reason.kind() == ReasonKind::SourceFailed),
    };
    let Some(endings) = requested.endings() else {
      return Err(COMPANION_LOOKUP_MESSAGE);
    };
    let table = endings.told(&self.sources);
    if !opens_leave(&table, &self.usage, endings.unopened()) {
      return Err(COMPANION_LOOKUP_MESSAGE);
    }
    let causes: Vec<&Reason> = endings.causes().collect();
    let of_every_way = Lookup::of(self, beside, (&told, &rows), (&causes, table));
    if !of_every_way.is_in_order() {
      return Err(COMPANION_LOOKUP_MESSAGE);
    }
    if !of_every_way.counts_enough() {
      return Err(UNCOUNTED_REASON_MESSAGE);
    }
    let sizes = [
      completeness.reasons().len(),
      record.first_reasons().len(),
      self.sources.len(),
      self.streams.len(),
    ];
    let mut tries = Tries::of(sizes.into_iter().fold(0, usize::saturating_add));
    let mut explained = Err(COMPANION_LOOKUP_MESSAGE);
    let mut ways = endings.ways();
    for way in ways.by_ref() {
      if !tries.take() {
        return Ok(());
      }
      let table = endings.table(&way, &self.sources);
      explained = Lookup::of(self, beside, (&told, &rows), (&way.refused, table)).is_explained(&mut tries);
      if explained.is_ok() {
        return explained;
      }
    }
    if ways.is_cut() { Ok(()) } else { explained }
  }
}

/// What a report says of its lookup, by one way in which its requests can have ended, or by what every way has.
pub(super) struct Lookup<'report> {
  pub(super) report: &'report MediaReport,
  beside: &'report Beside<'report>,
  /// Its source table, by that way.
  pub(super) sources: Vec<SourceEntry>,
  /// What else it says of its sources, and which of the requests that leaves alike.
  pub(super) told: &'report Told,
  rows: &'report Rows,
  /// The causes for which companions were refused before a request, by that way.
  pub(super) refused: &'report [&'report Reason],
  /// The error's own cause, where no request gave it.
  own: Option<&'report Reason>,
  /// The causes that its headers give of companions that were never requested.
  pub(super) of_the_headers: Vec<&'report Reason>,
}

/// The reason of the companions that the entry of `source` states.
fn of_a_source((source, reason): (SourceIdentifier, &Reason)) -> StatedReason<'_> {
  StatedReason {
    source: Some(source),
    ..StatedReason::new(&Part::Companions, reason)
  }
}

impl<'report> Lookup<'report> {
  /// That of `report` with what stands `beside` it.
  fn of(
    report: &'report MediaReport,
    beside: &'report Beside<'report>,
    (told, rows): (&'report Told, &'report Rows),
    (refused, sources): (&'report [&'report Reason], Vec<SourceEntry>),
  ) -> Lookup<'report> {
    let requests = Requests::settled(&sources);
    let own = beside
      .cause
      .filter(|cause| !(cause.is_a_requests() && requests.can_give(cause)));
    Lookup {
      report,
      beside,
      told,
      rows,
      refused,
      own,
      of_the_headers: unrequested_by_the_headers(report, &requests),
      sources,
    }
  }

  /// The reasons that the companions and the headers have and that the report neither keeps nor gives first, where
  /// companions were never requested for `causes` too and for the `lasting` ones.
  pub(super) fn counted<'result>(
    &'result self,
    causes: &'result [Reason],
    lasting: &'result [Reason],
  ) -> Vec<StatedReason<'result>> {
    let report = self.report;
    let mut counted = causes_not_given(report, &self.untold(causes), lasting);
    let of_the_requests = request_reasons_not_kept(&self.sources, &report.completeness).into_iter();
    counted.extend(of_the_requests.map(of_a_source));
    let of_the_headers = header_reasons_not_kept(report).into_iter();
    counted.extend(of_the_headers.map(|(stream, reason)| StatedReason {
      stream: Some(stream),
      ..StatedReason::new(&Part::Headers, reason)
    }));
    counted.extend(self.beside.untold.iter().copied());
    counted
  }

  /// What the records of the report say fell short, those `reasons` and what a program lacks, where `finder` found one
  /// of the references that were not kept.
  pub(super) fn stated<'result>(&self, reasons: Vec<StatedReason<'result>>, finder: Finder) -> Stated<'result> {
    Stated {
      reasons,
      counted: Counted::default(),
      lacks_streams: self.report.programs.iter().any(Program::lacks_streams),
      finder,
      lacking: self.beside.lacking.cloned().unwrap_or_default(),
    }
  }

  /// Checks that a course gives it all, or that no more of them can be tried.
  fn is_explained(&self, tries: &mut Tries) -> Result<(), &'static str> {
    if !lookup_counted(&self.sources, &self.report.usage) {
      return Err(COMPANION_LOOKUP_MESSAGE);
    }
    let mut told = Err(SHORTFALL_MESSAGE);
    for (causes, finder) in self.left_open() {
      told = self.is_explained_by(&causes, finder, tries);
      if told.is_ok() {
        break;
      }
    }
    told
  }

  /// The causes that something else than the companions' own reasons gives, `causes` among them, for each of which they
  /// have one of their own. The error's can be one of a newer kind.
  fn untold<'result>(&'result self, causes: &'result [Reason]) -> Vec<&'result Reason> {
    let is_open = || of_the_unrequested(&self.report.completeness).any(Reason::is_of_a_newer_kind);
    let of_the_error = self.own.filter(|_| !is_open());
    self
      .of_the_headers
      .iter()
      .copied()
      .chain(of_the_error)
      .chain(self.refused.iter().copied())
      .chain(causes)
      .collect()
  }

  /// What the report says that tells of the order of its events, where companions were never requested for `causes`
  /// too.
  pub(super) fn evidence<'result>(&'result self, causes: &'result [Reason]) -> Evidence<'result> {
    let completeness = &self.report.completeness;
    let given = of_the_unrequested(completeness).chain(self.of_the_headers.iter().copied());
    Evidence {
      unrequested: given
        .chain(self.own)
        .chain(self.refused.iter().copied())
        .chain(causes)
        .collect(),
      streams: Some(Streams {
        count: self.report.streams.len(),
        counted: header_reasons_not_kept(self.report),
        lost_fields: lost_fields(self.report),
        searched: self.report.searched_in_companions(),
        has_an_open_one: self.report.streams.iter().any(leaves_its_end_open),
      }),
      sources: Some(&self.sources),
      rows: Some(self.rows),
      failed: self.beside.failed,
      ..Evidence::of(completeness.record(), completeness.reasons())
    }
  }

  /// The ways in which what the report leaves open can be explained, each by the causes of companions that it does not
  /// tell and by the part that found a reference which was not kept.
  pub(super) fn left_open(&self) -> Vec<(Vec<Reason>, Finder)> {
    let report = self.report;
    let evidence = self.evidence(&[]);
    let lasting = lasting_causes(&evidence);
    let causes = causes_not_given(report, &self.untold(&[]), &lasting);
    let answered = self.sources.iter().filter_map(SourceEntry::answer);
    let limits = can_have_refused(&report.completeness, answered.filter_map(Reason::named_limit));
    let refusals = limits.into_iter().map(|limit| vec![Reason::limited(limit.clone())]);
    let ways: Vec<(Vec<Reason>, Finder)> = if refuses_a_companion(report, &causes) {
      refusals.map(|refusal| (refusal, Finder::Any)).collect()
    } else if lost_an_unrequested(report, &causes) {
      let of_a_companion = refusals.chain([vec![NAME_UNAVAILABLE.clone()]]);
      let of_another = another_can_have_found(report).then_some((Vec::new(), Finder::Another));
      let of_a_companion = of_a_companion.map(|cause| (cause, Finder::Companions));
      of_a_companion.chain(of_another).collect()
    } else {
      vec![(Vec::new(), Finder::Any)]
    };
    // A limit of the storage that stopped the companions first can have refused one of which nothing else tells.
    let record = report.completeness.record();
    let mut every = ways;
    for limit in STORAGE_LIMITS {
      let refusal = Reason::limited(limit);
      let stopped_them = refusal
        .limit()
        .is_some_and(|limit| record.first_stopped(limit) == Some(&Part::Companions));
      if stopped_them && !evidence.unrequested.contains(&&refusal) {
        let others = every.iter().filter(|(causes, _)| !causes.contains(&refusal));
        let with_it =
          others.map(|(causes, finder)| ([causes.as_slice(), std::slice::from_ref(&refusal)].concat(), *finder));
        let with_it: Vec<(Vec<Reason>, Finder)> = with_it.collect();
        every.extend(with_it);
      }
    }
    every
  }

  /// Checks that a course gives it all, where companions were never requested for `causes` too, and `finder` found one
  /// of the references that were not kept.
  fn is_explained_by(&self, causes: &[Reason], finder: Finder, tries: &mut Tries) -> Result<(), &'static str> {
    let report = self.report;
    let mut evidence = self.evidence(causes);
    let lasting = lasting_causes(&evidence);
    let mut told = self.told.clone();
    told.last = last_request(&lasting);
    let count = evidence.needs_of_a_row();
    let openings = Openings::of(&self.sources, &report.usage, &told, Some((self.rows, count)));
    let Some(openings) = openings else {
      return Err(COMPANION_LOOKUP_MESSAGE);
    };
    evidence.unrequested.extend(&lasting);
    if !openings.can_be_in_order(&evidence) {
      return Err(COMPANION_LOOKUP_MESSAGE);
    }
    let referenced = Referenced::of(report, &evidence.unrequested);
    let counted = self.counted(causes, &lasting);
    let mut explained = Err(COMPANION_LOOKUP_MESSAGE);
    // A header was searched for in one companion or in another, and one that a limit refused was requested later or its
    // reference was not kept.
    let ways = referenced.ways();
    let mut readings = openings.readings();
    for reading in readings.by_ref() {
      let mut evidence: Evidence<'_> = evidence.clone();
      (evidence.reading, evidence.unread) = (Some(&reading), reading.unread);
      for way in &ways {
        if !tries.take() {
          return Ok(());
        }
        if let Some(told) = self.is_ordered(&evidence, (&referenced, *way), (&counted, finder), tries) {
          explained = told;
        }
        if explained.is_ok() {
          return explained;
        }
      }
    }
    if readings.is_cut() { Ok(()) } else { explained }
  }

  /// Whether the events of the `evidence` can have come in some order, nothing where they cannot, beside the companion
  /// that a limit refused and that was requested `later`, and whether the report counts the references that are then
  /// `lacking` and the reasons that are not given, those `counted` among them.
  fn is_ordered(
    &self,
    evidence: &Evidence<'_>,
    (referenced, (later, lacking)): (&Referenced<'_>, (Option<SourceIdentifier>, u64)),
    (counted, finder): (&[StatedReason<'_>], Finder),
    tries: &mut Tries,
  ) -> Option<Result<(), &'static str>> {
    let report = self.report;
    let mut course = Course::of(evidence);
    if let Some(source) = later {
      for limit in referenced.refusing() {
        course.request_after_a_refusal(limit, source);
      }
    }
    // One that failed at its opening was not read, so the companions have its reason.
    let unread = stated_reasons_not_kept(
      &report.completeness,
      &Part::Companions,
      |reason| reason.source_identifier().filter(|_| reason.stream().is_none()),
      evidence.unread.map(|source| (source, &SOURCE_FAILED)).into_iter(),
    );
    let unread = unread.into_iter().map(of_a_source);
    let finder = if lacking > 0 { Finder::Companions } else { finder };
    let mut stated = self.stated(counted.iter().copied().chain(unread).collect(), finder);
    let record = report.completeness.record();
    let mut told = None;
    let is_explained = course.solve(evidence, tries, &mut |ahead| {
      stated.counted = ahead.clone();
      let explained = if lacking > record.omitted_references() {
        Err(UNREFERENCED_COMPANION_MESSAGE)
      } else if omitted_at_least(&report.completeness, &stated) > record.omitted_reasons() {
        Err(UNCOUNTED_REASON_MESSAGE)
      } else {
        Ok(())
      };
      told = Some(explained);
      explained.is_ok()
    });
    if is_explained { Some(Ok(())) } else { told }
  }
}
