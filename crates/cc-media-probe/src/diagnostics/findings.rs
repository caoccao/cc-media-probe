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

//! `Findings`, the diagnostics that a walk keeps as it goes, which every format's walk shares (plan section 7.5;
//! `api.md` section 6.13), as the maintainer chose at plan Phase 3, task 13, on 2026-12-01. Each names its offset in
//! the source that the list holds the findings of, where it has one, and the stream that it concerns, and the list
//! names that source in each diagnostic: as the maintainer chose at the review of task 13, a finding keeps no source
//! of its own, whose 8 bytes made a segment of 64 findings 512 bytes larger and a complete probe partial under a
//! working memory of 3,000 bytes. A walk that reads several sources, which plan Phase 14 brings, decides then how it
//! keeps their findings.
//!
//! A finding is kept within the diagnostics limit and the retained data, charged at its entry, its code and its
//! message (`docs/design/limits.md` section 3). Beyond the diagnostics limit, it is counted and not kept, and that
//! limit is exhausted; beyond the retained data, it is counted and not kept, and the retained data is exhausted while
//! the diagnostics limit stays available, as the review of task 13 found this paragraph to say otherwise. Neither
//! names a part that it stopped. A format describes each kind of its findings with a code and a message of its
//! constants module (R33).
//!
//! A finding can also own the ranked list of unused detection candidates (API section 5.1).

use super::constants::BEHIND_SUBJECT;
use super::{Diagnostic, DiagnosticCode, Severity};
use crate::Limit;
use crate::input::{Budget, DIAGNOSTIC_CHARGE, Room, Segments};
use crate::source::SourceIdentifier;
use crate::utilities::widen;

/// A kind of finding of a format, which describes its diagnostic.
pub(crate) trait Described {
  /// The severity, the code and the message of a diagnostic of this kind.
  fn description(&self) -> (Severity, &'static str, &str);

  /// The specification's name of what the message speaks of, which stands ahead of it, where the message does not say
  /// it itself: one message so serves each element of a format, without a text of the finding's own.
  fn subject(&self) -> Option<&'static str> {
    None
  }
}

/// A diagnostic as a walk keeps it: what was found, where in the list's source, and of which stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Finding<Kind> {
  /// The offset in the list's source, absent for a finding of the whole source.
  pub(crate) offset: Option<u64>,
  /// What was found.
  pub(crate) kind: Kind,
  /// The stream that the finding concerns, by its index in the report.
  pub(crate) stream: Option<usize>,
}

/// The diagnostics that a walk keeps of one source, and how many it counted and did not keep.
#[derive(Debug)]
pub(crate) struct Findings<Kind> {
  /// The source in which the findings were found, which each diagnostic names.
  source: SourceIdentifier,
  /// The findings kept, within the diagnostics limit and the retained data, in the order found.
  kept: Segments<Finding<Kind>>,
  /// The diagnostics beyond either limit, or that the walk's storage or the report's list could not hold, counted.
  omitted: u64,
}

impl<Kind: Described> Findings<Kind> {
  /// The list of the findings of `source`, with none kept or counted yet.
  pub(crate) fn new(source: SourceIdentifier) -> Findings<Kind> {
    let (kept, omitted) = (Segments::default(), 0);
    Findings { source, kept, omitted }
  }

  /// Keeps `finding` within the diagnostics limit and the retained data; beyond either, it is counted, and the limit
  /// that it lay beyond is marked exhausted, without a part that it stopped. A finding that the
  /// walk's storage cannot hold, a segment of working memory, is counted too, and the error names the working memory,
  /// whose shortfall ends the walk (plan section 7.5, "Optional memory gives way").
  ///
  /// # Errors
  ///
  /// `Limit::WorkingMemory` where the walk's storage cannot hold the finding.
  pub(crate) fn record(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    finding: Finding<Kind>,
  ) -> Result<(), Limit> {
    let within = widen(self.kept.len()) < budget.limits().diagnostics();
    let charge = diagnostic_charge(&finding.kind);
    if !within {
      budget.exhaust(&Limit::Diagnostics);
    }
    if !within || budget.charge_retained(charge).is_err() {
      self.omitted = self.omitted.saturating_add(1);
      return Ok(());
    }
    self.kept.push(budget, room, finding).inspect_err(|_| {
      budget.release_retained(charge);
      self.omitted = self.omitted.saturating_add(1);
    })
  }

  /// The diagnostics kept, listed as a report lists them, at exactly their number, in an outcome that holds the first
  /// `streams` of the walk's streams, each naming the list's source: a finding whose stream the outcome does not hold
  /// keeps its source and its offset without it, since every stream index names a stream of its report (`json-output.md` section 10), as a
  /// report whose list of streams the allocator refused and an error's observations, which hold none, do. Where the
  /// list cannot be reserved, they are counted as not kept, as the review of plan Phase 3, task 9, found a list
  /// collected beyond the budget, with room for four uncharged.
  pub(crate) fn diagnostics(&mut self, budget: &mut Budget, streams: usize) -> Vec<Diagnostic> {
    let (findings, source) = (self.kept.drain(), self.source);
    let listed = budget.listed(
      findings,
      |finding| diagnostic_charge(&finding.kind),
      |finding| diagnostic(&finding, source, streams),
    );
    listed.unwrap_or_else(|unlisted| {
      self.omitted = self.omitted.saturating_add(unlisted.count);
      Vec::new()
    })
  }
}

impl<Kind> Findings<Kind> {
  /// The diagnostics counted and not kept.
  pub(crate) fn omitted(&self) -> u64 {
    self.omitted
  }

  /// The findings kept, in the order found, which the tests read.
  #[cfg(test)]
  pub(crate) fn iter(&self) -> impl Iterator<Item = &Finding<Kind>> {
    self.kept.iter()
  }

  /// Releases the walk's storage of the findings, with its charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    self.kept.release(budget);
  }
}

/// What stands ahead of the message of `kind`: its subject, where it has one, and what parts the two.
fn introduction<Kind: Described>(kind: &Kind) -> (&'static str, &'static str) {
  let subject = kind.subject().map(|subject| (subject, BEHIND_SUBJECT));
  subject.unwrap_or_default()
}

/// The charge of a diagnostic of `kind`: its entry, its code and its message, with what stands ahead of it.
fn diagnostic_charge<Kind: Described>(kind: &Kind) -> u64 {
  let (_, code, message) = kind.description();
  let (subject, behind) = introduction(kind);
  let texts = [code, subject, behind, message].into_iter();
  texts.fold(DIAGNOSTIC_CHARGE, |charge, text| {
    charge.saturating_add(widen(text.len()))
  })
}

/// The diagnostic of `finding`, found in `source`, in an outcome that holds `streams` streams.
fn diagnostic<Kind: Described>(finding: &Finding<Kind>, source: SourceIdentifier, streams: usize) -> Diagnostic {
  let (severity, code, message) = finding.kind.description();
  let (subject, behind) = introduction(&finding.kind);
  Diagnostic::new(
    severity,
    DiagnosticCode::new(code),
    [subject, behind, message].concat(),
    source,
    finding.offset,
    finding.stream.filter(|index| *index < streams),
  )
}

#[cfg(test)]
mod tests {
  use super::{Described, Finding, Findings, diagnostic_charge};
  use crate::diagnostics::{Diagnostic, Severity};
  use crate::input::{Budget, DIAGNOSTIC_CHARGE, NoOptionalMemory};
  use crate::source::SourceIdentifier;
  use crate::{Limit, Limits};

  /// A kind of finding of a format made up for the tests.
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  enum Noticed {
    /// A byte that the format does not allow.
    OddByte,
    /// A header shorter than the format allows.
    ShortHeader,
  }

  impl Described for Noticed {
    fn description(&self) -> (Severity, &'static str, &str) {
      match self {
        Noticed::OddByte => (Severity::Warning, "test.odd_byte", "an odd byte"),
        Noticed::ShortHeader => (Severity::Information, "test.short_header", "a short header"),
      }
    }
  }

  /// A finding at `offset`, of the stream at `stream` where one is given.
  fn at(offset: u64, stream: Option<usize>) -> Finding<Noticed> {
    let kind = if stream.is_some() {
      Noticed::ShortHeader
    } else {
      Noticed::OddByte
    };
    Finding {
      offset: Some(offset),
      kind,
      stream,
    }
  }

  /// The findings of the primary input at `offsets`, recorded under `limits`, with the budget that they charged.
  fn recorded(limits: &Limits, offsets: &[u64]) -> (Findings<Noticed>, Budget) {
    let (mut findings, mut budget) = (Findings::new(SourceIdentifier::primary()), Budget::new(limits));
    for offset in offsets {
      findings
        .record(&mut budget, &mut NoOptionalMemory, at(*offset, None))
        .unwrap();
    }
    (findings, budget)
  }

  /// A finding of one element of a format, which its message leaves to its subject.
  struct OfAnElement;

  impl Described for OfAnElement {
    fn description(&self) -> (Severity, &'static str, &str) {
      (Severity::Warning, "test.odd_element", "an odd size")
    }

    fn subject(&self) -> Option<&'static str> {
      Some("Name")
    }
  }

  #[test]
  fn puts_the_subject_ahead_of_the_message_and_charges_it() {
    let mut findings = Findings::new(SourceIdentifier::primary());
    let mut budget = Budget::new(&Limits::new());
    let finding = Finding {
      offset: None,
      kind: OfAnElement,
      stream: None,
    };
    findings.record(&mut budget, &mut NoOptionalMemory, finding).unwrap();
    let diagnostics = findings.diagnostics(&mut budget, 0);
    assert_eq!(diagnostics[0].message(), "Name: an odd size");
    let texts = "test.odd_element".len() + "Name: an odd size".len();
    assert_eq!(budget.usage().retained_data(), DIAGNOSTIC_CHARGE + texts as u64);
  }

  #[test]
  fn charges_a_diagnostic_at_its_entry_its_code_and_its_message() {
    let charge = DIAGNOSTIC_CHARGE + 13 + 11;
    assert_eq!(diagnostic_charge(&Noticed::OddByte), charge);
    let (findings, budget) = recorded(&Limits::new(), &[4, 9]);
    assert_eq!(findings.iter().count(), 2);
    assert_eq!(budget.usage().retained_data(), 2 * charge);
    assert_eq!(findings.omitted(), 0);
  }

  #[test]
  fn counts_the_diagnostics_beyond_their_limit_without_a_part_that_they_stopped() {
    let (findings, budget) = recorded(&Limits::new().with_diagnostics(1), &[4, 9, 16]);
    let offsets: Vec<Option<u64>> = findings.iter().map(|finding| finding.offset).collect();
    assert_eq!(offsets, [Some(4)]);
    assert_eq!(findings.omitted(), 2);
    assert_eq!(budget.exhausted(), [Limit::Diagnostics]);
  }

  #[test]
  fn counts_a_diagnostic_that_the_retained_data_cannot_hold_without_naming_the_diagnostics_limit() {
    let (findings, budget) = recorded(&Limits::new().with_retained_data(DIAGNOSTIC_CHARGE), &[4]);
    assert_eq!((findings.iter().count(), findings.omitted()), (0, 1));
    assert_eq!(budget.exhausted(), [Limit::RetainedData]);
  }

  #[test]
  fn names_the_working_memory_where_the_walk_s_storage_cannot_hold_a_finding() {
    let mut findings = Findings::new(SourceIdentifier::primary());
    let mut budget = Budget::new(&Limits::new().with_working_memory(0));
    let kept = findings.record(&mut budget, &mut NoOptionalMemory, at(4, None));
    assert_eq!(kept, Err(Limit::WorkingMemory));
    assert_eq!((findings.iter().count(), findings.omitted()), (0, 1));
    assert_eq!(budget.usage().retained_data(), 0);
  }

  #[test]
  fn lists_each_diagnostic_with_the_list_s_source_and_only_a_stream_that_the_outcome_holds() {
    // A source other than the primary input, so that a list that named the primary input whatever its source fails,
    // as the review of plan Phase 3, task 13, asked of every test of a source.
    let companion = SourceIdentifier::sample(2);
    let mut findings = Findings::new(companion);
    let mut budget = Budget::new(&Limits::new());
    for finding in [at(4, Some(0)), at(9, Some(1))] {
      findings.record(&mut budget, &mut NoOptionalMemory, finding).unwrap();
    }
    let diagnostics = findings.diagnostics(&mut budget, 1);
    let described: Vec<(SourceIdentifier, Option<u64>, Option<usize>)> = diagnostics
      .iter()
      .map(|diagnostic| (diagnostic.source_identifier(), diagnostic.offset(), diagnostic.stream()))
      .collect();
    assert_eq!(described, [(companion, Some(4), Some(0)), (companion, Some(9), None)]);
    assert_eq!(diagnostics[0].code().as_str(), "test.short_header");
    assert_eq!(diagnostics[0].message(), "a short header");
    assert_eq!(diagnostics[0].severity(), &Severity::Information);
  }

  #[test]
  fn counts_every_diagnostic_where_their_list_cannot_be_reserved() {
    let (mut findings, mut budget) = recorded(&Limits::new(), &[4, 9]);
    budget.refuse_lists_of::<Diagnostic>();
    assert_eq!(findings.diagnostics(&mut budget, 0), []);
    assert_eq!(findings.omitted(), 2);
    findings.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }

  #[cfg(target_pointer_width = "64")]
  #[test]
  fn keeps_a_finding_in_forty_bytes_on_a_64_bit_target() {
    // `docs/design/limits.md` section 4: a finding of a kind of more than one value keeps no source of its own, so it
    // is no larger than the toy walker's own was before plan Phase 3, task 13, as the maintainer chose at that task's
    // review, which read a finding of 48 bytes turn a complete probe partial.
    assert_eq!(size_of::<Finding<Noticed>>(), 40);
  }
}
