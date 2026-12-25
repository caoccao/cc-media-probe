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

//! The endings of the ordered procedure that every format's probe shares (`api.md` section 5.1), with what each
//! carries: a source that failed, naming the source, before detection found a format or after; too few bytes to
//! decide; a candidate that could not be checked; and a walk stopped before the stream inventory, for a disabled
//! feature that holds the inventory or any other reason. The detection inventory of plan Phase 3, task 18, reads an
//! input in every build, so the endings that detection gives are compiled in every build, `UnsupportedFormat` among
//! them, which joined with it; those that only a walk reaches, before or after its stream inventory, are compiled in
//! repository builds and for fuzzing alone, whose toy walker reaches them, until a format of the published build
//! walks a file, as the maintainer chose at task 13, on 2026-12-01.

use std::io;

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::Observations;
use super::parts::ErrorParts;
use super::{CandidateCheck, Error, ErrorKind};
use crate::Format;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::completeness::ReasonKind;
use crate::completeness::{LimitRecord, Part, Reason, Shortfalls};
use crate::input::{Budget, Failure};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::model::MediaReport;
use crate::model::Usage;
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
  #[cfg(any(fuzzing, cc_media_probe_repository))]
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
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Report(Box<MediaReport>),
}

impl Error {
  /// The error of `source`, which failed with `cause` at `offset` of that source, where a read failed, after what the
  /// probe `established`: `SourceFailed`, with the partial report's format, usage and record where there is one. It
  /// names the source that failed, as every part that the failure stopped names it (`api.md` sections 5.5 and 10.1).
  pub(crate) fn source_failed(
    source: SourceIdentifier,
    cause: io::Error,
    offset: Option<u64>,
    established: Established,
  ) -> Error {
    let mut parts = match established {
      Established::Nothing { usage, record } => {
        let mut parts = ErrorParts::new(ErrorKind::SourceFailed, usage);
        parts.record = record;
        parts
      }
      #[cfg(any(fuzzing, cc_media_probe_repository))]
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
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Established::Report(report) => {
        let mut parts = ErrorParts::new(ErrorKind::SourceFailed, report.usage().clone());
        parts.format = Some(report.format().clone());
        parts.record = report.completeness().record().clone();
        parts.partial_report = Some(report);
        parts
      }
    };
    parts.source_identifier = Some(source);
    parts.offset = offset;
    Error::of_parts(parts, Some(cause))
  }

  /// The error of the primary input, which failed while detection read it, before it found a format, as `failure`
  /// says, under `budget`: no prober ran, so the record is that of `detection`, what detection recorded of its checks
  /// (`Shortfalls::of_detection`), with the source failure recorded against detection after them, beside the limits
  /// that `budget` exhausted and the `omitted_diagnostics` that detection counted before the failure (plan section
  /// 7.5; `api.md` section 10.2). The second review of plan Phase 3, task 13, read a diagnostic that detection
  /// counted, and the diagnostics limit that it exhausted, dropped here, and its third the cause of an earlier check
  /// that a limit stopped, with the limit's pair with detection, replaced by the failure. The cause of an earlier
  /// check stays first whatever it is, as its fourth review asked section 5.3 to say.
  pub(crate) fn failed_in_detection(
    failure: Failure,
    budget: &mut Budget,
    detection: &mut Shortfalls,
    omitted_diagnostics: u64,
  ) -> Error {
    let primary = SourceIdentifier::primary();
    detection.fail_source(budget, &[Part::Detection], primary);
    let established = Established::Nothing {
      usage: budget.usage(),
      record: detection.record(budget, omitted_diagnostics),
    };
    Error::source_failed(primary, failure.cause, failure.position, established)
  }

  /// The error of a probe of `format` whose prober stopped before the stream inventory for `reason`, at `offset` of
  /// the primary input where it is known, with what it observed: `FeatureDisabled` where the inventory lies behind a
  /// disabled feature, which `reason` names, so that no stream can be enumerated, and `NoStreamInventory` for any
  /// other reason (R20; `api.md` section 5.1). It names the primary input and where reading stopped, so that a caller
  /// finds the stop without the diagnostics, as the review of plan Phase 3, task 6, asked (`api.md` section 10.1).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn stopped_before_inventory(
    format: Format,
    reason: Reason,
    offset: Option<u64>,
    observations: Observations,
    usage: Usage,
    record: LimitRecord,
  ) -> Error {
    let kind = if matches!(reason.kind(), ReasonKind::FeatureDisabled) {
      ErrorKind::FeatureDisabled
    } else {
      ErrorKind::NoStreamInventory
    };
    let mut parts = ErrorParts::new(kind, usage);
    parts.format = Some(format);
    parts.reason = Some(reason);
    parts.source_identifier = Some(SourceIdentifier::primary());
    parts.offset = offset;
    parts.observations = Some(observations);
    parts.record = record;
    Error::of_parts(parts, None)
  }

  /// The error of a probe whose detection found `format`, a format or a family, that this build cannot walk:
  /// `UnsupportedFormat`, which names it (R20; `api.md` section 5.1), with `candidates`, the usage and the record of
  /// detection. Until a format of the published build has a walker, every format that a probe would walk ends here,
  /// with the candidates that a report's diagnostic will list once it walks one, as the maintainer chose before the
  /// fourth part of plan Phase 3, task 18: an ambiguous detection's candidates in their states, the one used validated,
  /// and the entries with a check that wait beside it, each with its cause, which the record names first.
  pub(crate) fn unsupported(
    format: Format,
    candidates: Vec<CandidateCheck>,
    usage: Usage,
    record: LimitRecord,
  ) -> Error {
    let mut parts = ErrorParts::new(ErrorKind::UnsupportedFormat, usage);
    parts.format = Some(format);
    parts.candidates = candidates;
    parts.record = record;
    Error::of_parts(parts, None)
  }

  /// The error of a probe whose every candidate its validation check rejected: `UnknownFormat`, carrying `candidates`,
  /// each at the confidence at which detection matched it (`api.md` sections 5.1 and 10.1), with the usage and the
  /// record of detection.
  pub(crate) fn rejected(candidates: Vec<CandidateCheck>, usage: Usage, record: LimitRecord) -> Error {
    let mut parts = ErrorParts::new(ErrorKind::UnknownFormat, usage);
    parts.candidates = candidates;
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

#[cfg(test)]
mod tests {
  use std::io;

  use super::Established;
  use crate::completeness::{LimitRecord, Omitted, Part, PartReason, Reason, ReasonKind, Shortfalls};
  use crate::error::Observations;
  use crate::input::{Budget, Failure, NoOptionalMemory};
  use crate::model::Usage;
  use crate::prober::Requests;
  use crate::source::{AttemptedIdentity, SourceIdentifier};
  use crate::{Error, ErrorKind, Format, Limit, Limits, Prober};

  /// A read of the primary input that failed at 8.
  fn unplugged() -> Failure {
    Failure::new(Some(8), io::Error::other("unplugged"))
  }

  /// What a probe records of detection under the default options, with nothing recorded yet.
  fn detection() -> Shortfalls {
    Shortfalls::of_detection(Requests::of(&Prober::new()))
  }

  /// `error`'s record, read back through the strict reader with `serde`.
  fn reads_back(error: &Error) {
    #[cfg(feature = "serde")]
    {
      let record = error.to_record();
      let text = serde_json::to_string(&record).unwrap();
      let read: crate::error::ErrorRecord =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
      assert_eq!(read, record);
    }
    #[cfg(not(feature = "serde"))]
    let _ = error;
  }

  /// A companion that failed while the probe read it before the stream inventory, which the observations' source
  /// table names, so that an error that named the primary input whatever failed fails, as the review of plan Phase 3,
  /// task 13, asked, which found every test of a failing source naming the primary input. Its second review read this
  /// test name a companion during detection, beside no table that holds it, which reading refuses.
  #[test]
  fn names_the_source_that_failed_where_it_failed() {
    let companion = SourceIdentifier::sample(1);
    let failed = Reason::of_kind(ReasonKind::SourceFailed);
    let first = PartReason::at_source(Part::Discovery, failed, Some(companion));
    let record = LimitRecord::new(Vec::new(), Vec::new(), vec![first.clone()], Omitted::default());
    let established = Established::Observed {
      format: Format::Matroska,
      observations: Observations::of_a_failed_companion(),
      usage: Usage::with_a_companion(),
      record,
    };
    let cause = io::Error::other("unplugged");
    let error = Error::source_failed(companion, cause, Some(2_048), established);
    assert_eq!(error.kind(), &ErrorKind::SourceFailed);
    assert_eq!(
      (error.source_identifier(), error.offset()),
      (Some(companion), Some(2_048))
    );
    let identity = error.attempted_identity().and_then(AttemptedIdentity::requested_name);
    assert_eq!(identity, Some("movie.sub"));
    assert_eq!(error.record().first_reason(&Part::Discovery), Some(&first));
    assert!(std::error::Error::source(&error).is_some());
    reads_back(&error);
  }

  /// The second review of plan Phase 3, task 13, read a diagnostic that detection counted under a diagnostics limit
  /// of 0, and the limit that it exhausted, dropped from the error of a source that failed after them.
  #[test]
  fn keeps_what_detection_recorded_before_its_source_failed() {
    let mut budget = Budget::new(&Limits::new().with_diagnostics(0));
    budget.exhaust(&Limit::Diagnostics);
    let error = Error::failed_in_detection(unplugged(), &mut budget, &mut detection(), 1);
    let record = error.record();
    assert_eq!(
      (record.omitted_diagnostics(), record.exhausted(&Limit::Diagnostics)),
      (1, true)
    );
    let first = record.first_reason(&Part::Detection).map(PartReason::source_identifier);
    assert_eq!(first, Some(Some(SourceIdentifier::primary())));
    reads_back(&error);
  }

  /// The third review of plan Phase 3, task 13, read a check of detection that the read limit stopped, then a read
  /// that failed, lose the check's cause, detection's first reason, and the limit's pair with detection to the
  /// failure, since the error's record started afresh.
  #[test]
  fn keeps_the_cause_of_a_check_that_a_limit_stopped_before_detection_s_source_failed() {
    let mut budget = Budget::new(&Limits::new());
    let mut detection = detection();
    let read_limit = Reason::exhausted(Limit::BytesRead);
    detection.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Detection], &read_limit);
    let error = Error::failed_in_detection(unplugged(), &mut budget, &mut detection, 0);
    let record = error.record();
    let first = record.first_reason(&Part::Detection).map(PartReason::reason);
    assert_eq!(first, Some(&read_limit));
    assert_eq!(record.first_stopped(&Limit::BytesRead), Some(&Part::Detection));
    assert_eq!(error.source_identifier(), Some(SourceIdentifier::primary()));
    reads_back(&error);
  }

  /// The fourth review of plan Phase 3, task 13, read `api.md` section 5.3 give detection's first reason to an earlier
  /// check only where a limit stopped it, while a check whose cause names no limit keeps it as well: the first cause
  /// recorded is first, and the failure only where no check recorded one.
  #[test]
  fn keeps_first_the_cause_of_an_earlier_check_that_names_no_limit() {
    for kind in [ReasonKind::RangeUnavailable, ReasonKind::TruncatedInput] {
      let mut budget = Budget::new(&Limits::new());
      let mut detection = detection();
      let cause = Reason::of_kind(kind);
      detection.fall_short(&mut budget, &mut NoOptionalMemory, &[Part::Detection], &cause);
      let error = Error::failed_in_detection(unplugged(), &mut budget, &mut detection, 0);
      let first = error.record().first_reason(&Part::Detection).map(PartReason::reason);
      assert_eq!((first, budget.exhausted()), (Some(&cause), vec![]));
      reads_back(&error);
    }
  }
}
