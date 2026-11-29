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

//! The endings of the ordered procedure that a probe of the toy format reaches (`api.md` section 5.1), with what
//! each carries: a source that failed, too few bytes to decide, a candidate that could not be checked, and a walk
//! stopped before the stream inventory. Only the toy walker reads an input before the detection inventory of plan
//! Phase 3, task 18, so they are compiled in repository builds and for fuzzing alone until then.

use std::io;

use super::parts::ErrorParts;
use super::{CandidateCheck, Error, ErrorKind, Observations};
use crate::Format;
use crate::completeness::{LimitRecord, Reason};
use crate::model::{MediaReport, Usage};
use crate::source::SourceIdentifier;

/// What a probe that a source failed had established, which its error carries beside the cause (R19).
#[derive(Debug)]
pub(crate) enum Established {
  /// Nothing: detection had not found the format, so no prober ran.
  Nothing {
    /// The usage so far.
    usage: Usage,
    /// The record, which names detection alone.
    record: LimitRecord,
  },
  /// The format, and what the probe observed before its stream inventory.
  Observed {
    /// The format that detection found.
    format: Format,
    /// What the probe observed.
    observations: Observations,
    /// The usage so far.
    usage: Usage,
    /// The record so far.
    record: LimitRecord,
  },
  /// The report built so far, once the stream inventory was reached, boxed as the error keeps it.
  Report(Box<MediaReport>),
}

impl Error {
  /// The error of the primary input, which failed with `cause` at `offset`, where a read failed, after what the probe
  /// `established`: `SourceFailed`, with the partial report's format, usage and record where there is one.
  pub(crate) fn source_failed(cause: io::Error, offset: Option<u64>, established: Established) -> Error {
    let mut parts = match established {
      Established::Nothing { usage, record } => {
        let mut parts = ErrorParts::new(ErrorKind::SourceFailed, usage);
        parts.record = record;
        parts
      }
      Established::Observed {
        format,
        observations,
        usage,
        record,
      } => {
        let mut parts = ErrorParts::new(ErrorKind::SourceFailed, usage);
        parts.format = Some(format);
        parts.observations = Some(observations);
        parts.record = record;
        parts
      }
      Established::Report(report) => {
        let mut parts = ErrorParts::new(ErrorKind::SourceFailed, report.usage().clone());
        parts.format = Some(report.format().clone());
        parts.record = report.completeness().record().clone();
        parts.partial_report = Some(report);
        parts
      }
    };
    parts.source_identifier = Some(SourceIdentifier::primary());
    parts.offset = offset;
    Error::of_parts(parts, Some(cause))
  }

  /// The error of a probe of `format` whose prober stopped before the stream inventory for `reason`, at `offset` of
  /// the primary input where it is known, with what it observed: `NoStreamInventory` (R20). It names the primary
  /// input and where reading stopped, so that a caller finds the stop without the diagnostics, as the review of plan
  /// Phase 3, task 6, asked (`api.md` section 10.1).
  pub(crate) fn no_stream_inventory(
    format: Format,
    reason: Reason,
    offset: Option<u64>,
    observations: Observations,
    usage: Usage,
    record: LimitRecord,
  ) -> Error {
    let mut parts = ErrorParts::new(ErrorKind::NoStreamInventory, usage);
    parts.format = Some(format);
    parts.reason = Some(reason);
    parts.source_identifier = Some(SourceIdentifier::primary());
    parts.offset = offset;
    parts.observations = Some(observations);
    parts.record = record;
    Error::of_parts(parts, None)
  }

  /// The error of a detection that could not decide: `FormatNotDetermined`, whose record names detection. Either
  /// too few bytes were there, for `reason`, the input's end or a limit, beside no candidate, or no `reason` stands
  /// beside `candidates` that could not be checked, each with its own cause (`api.md` section 5.1). It names the
  /// primary input, which detection reads, and `offset`, where reading stopped, as the second review of plan Phase
  /// 3, task 6, asked (`api.md` section 10.1).
  pub(crate) fn format_not_determined(
    reason: Option<Reason>,
    candidates: Vec<CandidateCheck>,
    offset: Option<u64>,
    usage: Usage,
    record: LimitRecord,
  ) -> Error {
    let mut parts = ErrorParts::new(ErrorKind::FormatNotDetermined, usage);
    parts.reason = reason;
    parts.candidates = candidates;
    parts.source_identifier = Some(SourceIdentifier::primary());
    parts.offset = offset;
    parts.record = record;
    Error::of_parts(parts, None)
  }
}
