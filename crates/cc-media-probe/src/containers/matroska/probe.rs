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

//! Outcomes on either side of the Tracks header (RFC 9559 section 5.1.4 and API section 5.1).

use super::{Walk, reading::Stop};
use crate::completeness::{Baseline, Part, Reason, ReasonKind, SectionStatus, TimingStatus};
use crate::error::{Established, Observations};
use crate::input::{Budget, Failure, InternalSource};
use crate::model::{InventoryClass, ReportContents};
use crate::source::{PrimaryInput, SourceIdentifier, SourceOutcome};
use crate::{Error, Format, MediaReport};
use std::path::Path;

impl Walk {
  /// The parts that what ended the walk leaves short: behind the first segment, discovery alone.
  fn unfinished(&self) -> Vec<Part> {
    let mut parts = vec![Part::Discovery];
    if !self.enumerated {
      parts.extend(self.sections());
    }
    parts
  }

  pub(crate) async fn probe<Source: InternalSource>(
    mut self,
    source: &mut Source,
    path: Option<&Path>,
    budget: &mut Budget,
    format: Format,
    pending: Option<Failure>,
    candidates: &[crate::error::CandidateCheck],
  ) -> Result<MediaReport, Error> {
    self.pending = pending;
    self.web = format == Format::WebM;
    self.details.document_type = Some(format.as_str().to_owned());
    let charged = budget.charge_retained(PrimaryInput::charge_of(path)).is_ok();
    let primary = PrimaryInput::new(path.filter(|_| charged));
    let result = async {
      let mut none = crate::input::NoOptionalMemory;
      let room = super::reading::reclaimable(source, self.pending.as_ref(), &mut none);
      self.alternatives(budget, room, candidates)?;
      self.length = if self.pending.is_some() {
        source.known_length()
      } else {
        source
          .length()
          .await
          .map_err(|cause| Stop::Failure(Failure::new(None, cause)))?
      };
      self.enumerate(source, budget).await
    }
    .await;
    self.length = self.length.or_else(|| source.observed_length());
    let bytes_read = source.bytes_read();
    source.release(budget);
    self.outcome(budget, format, primary, bytes_read, result)
  }

  /// All input types finish the same way once the last read has settled.
  fn outcome(
    mut self,
    budget: &mut Budget,
    format: Format,
    primary: PrimaryInput,
    bytes_read: u64,
    result: Result<(), Stop>,
  ) -> Result<MediaReport, Error> {
    let reached = self.shortfalls.reached_inventory();
    let identifier = SourceIdentifier::primary();
    let mut failure = None;
    let damaged = Reason::of_kind(ReasonKind::DamagedStructure);
    let reason = match result {
      Ok(()) if reached && !self.damaged => None,
      Ok(()) => Some(damaged.clone()),
      Err(Stop::End) => Some(Reason::of_kind(ReasonKind::TruncatedInput)),
      Err(Stop::Cause(reason)) => Some(reason),
      Err(Stop::Failure(failed)) => {
        failure = Some(failed);
        Some(Reason::of_kind(ReasonKind::SourceFailed))
      }
    };
    // Data that start no document say where the input ends for the report (plan Phase 5, task 4). The walk's own end,
    // which `finish` brings about, says nothing of it.
    let is_open = !self.following.trailing && (reason.is_some() || self.navigator.is_cut());
    self.finish(budget, reason.as_ref());
    let parts = self.unfinished();
    if failure.is_some() {
      self.shortfalls.fail_source(budget, &parts, identifier);
    } else if let Some(reason) = &reason {
      self.shortfalls.stop(budget, &parts, reason);
    }
    // The input's length says by itself that a segment which declares more was cut, whatever ended the walk ahead of
    // that (plan Phase 5, task 4).
    let ends = self.segment_end.zip(self.length);
    if ends.is_some_and(|(segment, input)| input < segment) {
      self.short(budget, &parts, &Reason::of_kind(ReasonKind::TruncatedInput));
    }
    if self.length.is_none() && is_open {
      self.short(
        budget,
        &[Part::Discovery],
        &Reason::of_kind(ReasonKind::EndOfInputNotObserved),
      );
    }
    let outcome = if failure.is_some() {
      SourceOutcome::Failed
    } else {
      SourceOutcome::Opened
    };
    let entry = primary.entry(outcome, bytes_read);
    if !reached {
      let diagnostics = self.findings.diagnostics(budget, 0);
      let record = self.shortfalls.record(budget, self.findings.omitted());
      self.findings.release(budget);
      self.shortfalls.release(budget);
      let position = self.position;
      let observations = Observations::new(diagnostics, vec![entry]).with_details(self.format_details());
      if let Some(failed) = failure {
        let observed = Established::Observed {
          format,
          observations: Box::new(observations),
          record,
          usage: budget.usage(),
        };
        return Err(Error::source_failed(
          identifier,
          failed.cause,
          failed.position,
          observed,
        ));
      }
      return Err(Error::stopped_before_inventory(
        format,
        reason.unwrap_or(damaged),
        Some(position),
        observations,
        budget.usage(),
        record,
      ));
    }

    let whole_input = reason.is_none() && self.enumerated && !self.following.segment;
    self.report(budget, format, entry, failure, whole_input)
  }

  fn report(
    mut self,
    budget: &mut Budget,
    format: Format,
    entry: crate::source::SourceEntry,
    failure: Option<Failure>,
    whole_input: bool,
  ) -> Result<MediaReport, Error> {
    let identifier = SourceIdentifier::primary();
    let streams = self.streams(budget);
    let external_references = self.links(budget);
    let (duration, rate) = self.quantities(budget);
    let diagnostics = self.findings.diagnostics(budget, streams.len());
    let created = self.details.created();
    let media_type = self.media_type(&streams, whole_input);
    let baseline = Baseline {
      tags: SectionStatus::Complete,
      chapters: SectionStatus::Complete,
      attachments: SectionStatus::Complete,
      timing: if self.details.stored_duration().is_some() {
        TimingStatus::Established
      } else {
        TimingStatus::NotAvailableByDesign
      },
      companions_expected: false,
    };
    let statuses = self.shortfalls.statuses(baseline, &streams);
    let completeness = self.shortfalls.completeness(budget, statuses, self.findings.omitted());
    self.shortfalls.release(budget);
    self.findings.release(budget);
    let report = MediaReport::new(ReportContents {
      format,
      size: self.length,
      streams,
      tag_sets: Vec::new(),
      external_references,
      diagnostics,
      completeness,
      inventory_class: InventoryClass::Declared,
      usage: budget.usage(),
      sources: vec![entry],
      format_details: Some(self.format_details()),
    })
    .with_segment(media_type, duration, rate, created);
    if let Some(failed) = failure {
      return Err(Error::source_failed(
        identifier,
        failed.cause,
        failed.position,
        Established::Report(Box::new(report)),
      ));
    }
    Ok(report)
  }
}
