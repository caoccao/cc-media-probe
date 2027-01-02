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

//! `probe` and `detect_format`, a probe and a detection of a toy file over the internal source, with the endings of
//! the ordered procedure that they reach (`api.md` section 5.1; `docs/design/toy-format.md` sections 4 and 5):
//!
//! - a source that fails is the error of kind `SourceFailed`, with nothing before detection found the format, the
//!   walk's observations before the stream inventory, and the partial report after it (R19);
//! - bytes that rule the format out are `UnknownFormat`, and too few bytes, or a first element's code beyond a
//!   forward-only input's pinned prefix, `FormatNotDetermined`, the second with the toy format as a candidate that
//!   could not be checked, as the maintainer chose on 2026-11-29;
//! - a walk stopped before the stream inventory is `NoStreamInventory` with the walk's reason and observations (R20),
//!   and `FeatureDisabled` where compressed declarations hold the inventory in a build without the `zlib` feature
//!   (plan Phase 3, task 14).

use std::path::Path;

use super::constants::{IDENTIFIED_CONFIDENCE, UNCHECKED_CONFIDENCE};
use super::detection::{Rejection, detect};
use super::report::{error_record, report};
use super::walker::{Walk, walk_file};
use crate::codecs::SearchEnd;
use crate::completeness::{Part, Reason, ReasonKind, Shortfalls, insufficient_reason};
use crate::error::{CandidateCheck, Established, Observations};
use crate::input::{Budget, InternalSource};
use crate::model::{Confidence, Detection};
use crate::prober::Requests;
use crate::source::{PrimaryInput, SourceEntry, SourceIdentifier, SourceOutcome};
use crate::{Error, Format, MediaReport, Prober};

/// Probes the toy file that `source` holds, the primary input, a file at `path` where the library opened one, with
/// the options of `prober`, through `walk`, a walk with nothing found yet under those options, which keeps the budget
/// for the caller to read after: the report, or the error that ends the probe. One budget covers detection and the
/// walk; the path of the primary input is its first charge to the retained data once detection found the format,
/// measured before its portable form is built, and a path that the limit cannot hold is left out of its entry, with
/// the limit exhausted and no part stopped (plan section 7.5, "Paths"). The portable form moves into the one entry
/// that the probe's ending builds. The source returns every charge of working memory by the end, however the probe
/// ends.
///
/// # Errors
///
/// `SourceFailed`, `UnknownFormat`, `FormatNotDetermined`, `NoStreamInventory` or `FeatureDisabled`, as the module
/// says.
pub(crate) async fn probe<Source: InternalSource>(
  source: &mut Source,
  prober: &Prober,
  path: Option<&Path>,
  walk: &mut Walk,
) -> Result<MediaReport, Error> {
  let mut detection = Shortfalls::of_detection(Requests::of(prober));
  let first_element = match detect(source, &mut walk.budget).await {
    Ok(Ok(first_element)) => first_element,
    // Bytes that rule the toy format out are the detection inventory's to judge, under the same budget.
    Ok(Err(Rejection::Unknown)) => {
      return Box::pin(prober.probe_inventory(source, path, &mut walk.budget, &mut detection)).await;
    }
    Ok(Err(rejection)) => {
      source.release(&mut walk.budget);
      return Err(rejected(rejection, &mut walk.budget, &mut detection));
    }
    Err(failure) => {
      source.release(&mut walk.budget);
      return Err(Error::failed_in_detection(failure, &mut walk.budget, &mut detection, 0));
    }
  };
  source.end_detection();
  let kept_path = walk.budget.charge_retained(PrimaryInput::charge_of(path)).is_ok();
  let primary = PrimaryInput::new(path.filter(|_| kept_path));
  let walked = walk_file(source, walk, first_element).await;
  let bytes_read = source.bytes_read();
  if let Err(failure) = walked {
    walk.source_failed();
    let failed = Reason::of_kind(ReasonKind::SourceFailed);
    walk.end_headers(source, SearchEnd::Stopped(failed), Some(SourceIdentifier::primary()));
    source.release(&mut walk.budget);
    let entry = primary.entry(SourceOutcome::Failed, bytes_read);
    let established = if walk.shortfalls.reached_inventory() {
      Established::Report(Box::new(report(walk, None, entry)))
    } else {
      let observations = observations(walk, entry);
      let record = error_record(walk);
      Established::Observed {
        format: Format::Toy,
        observations: Box::new(observations),
        usage: walk.budget.usage(),
        record,
      }
    };
    let source = SourceIdentifier::primary();
    return Err(Error::source_failed(
      source,
      failure.cause,
      failure.position,
      established,
    ));
  }
  let header_end = walk.header_end();
  walk.end_headers(source, header_end, None);
  if let Some(reason) = walk.shortfalls.stopped_before_inventory().cloned() {
    source.release(&mut walk.budget);
    let observations = observations(walk, primary.entry(SourceOutcome::Opened, bytes_read));
    let record = error_record(walk);
    return Err(Error::stopped_before_inventory(
      Format::Toy,
      reason,
      walk.header_stop,
      observations,
      walk.budget.usage(),
      record,
    ));
  }
  // A length query that fails leaves the length that the reads observed, which the partial report keeps beside the
  // query's error, as the second review of plan Phase 3, task 6, found.
  let (length, failed) = match source.length().await {
    Ok(length) => (length, None),
    Err(cause) => (source.observed_length(), Some(cause)),
  };
  let size = walk.take_length(source, length);
  source.release(&mut walk.budget);
  let Some(cause) = failed else {
    return Ok(report(walk, size, primary.entry(SourceOutcome::Opened, bytes_read)));
  };
  let partial = report(walk, size, primary.entry(SourceOutcome::Failed, bytes_read));
  let established = Established::Report(Box::new(partial));
  Err(Error::source_failed(
    SourceIdentifier::primary(),
    cause,
    None,
    established,
  ))
}

/// Detects the toy format in `source`, the file at `path` where the library opened one, with the options of `prober`:
/// identified by its header and its first element's code, or with too few bytes to decide, for the input's end or a
/// limit; bytes that rule it out are the detection inventory's to judge, under the same budget.
///
/// # Errors
///
/// `SourceFailed` for a source that fails, and nothing else.
pub(crate) async fn detect_format<Source: InternalSource>(
  source: &mut Source,
  prober: &Prober,
  path: Option<&Path>,
) -> Result<Detection, Error> {
  let mut budget = Budget::new(prober.limits());
  let detected = detect(source, &mut budget).await;
  if matches!(detected, Ok(Err(Rejection::Unknown))) {
    return prober.detect_inventory(source, path, &mut budget).await;
  }
  source.release(&mut budget);
  let usage = budget.usage();
  match detected {
    Ok(Ok(_)) => Ok(Detection::of_format(
      Format::Toy,
      Confidence::of(IDENTIFIED_CONFIDENCE),
      usage,
    )),
    // A forward-only input whose bytes would put the first element's code beyond its pinned prefix needs no length
    // that it can give, so it gives none.
    Ok(Err(Rejection::InsufficientData { needed, limit, .. })) => {
      Ok(Detection::insufficient(needed, Some(insufficient_reason(limit)), usage))
    }
    // The first element's code lies beyond the pinned prefix, or the bytes rule the toy format out, which the
    // inventory judged above: no longer input decides, and no reason of an insufficient detection names the
    // unreadable range (`api.md` section 8).
    Ok(Err(Rejection::Unavailable { .. } | Rejection::Unknown)) => Ok(Detection::insufficient(None, None, usage)),
    Err(failure) => {
      let mut detection = Shortfalls::of_detection(Requests::of(prober));
      Err(Error::failed_in_detection(failure, &mut budget, &mut detection, 0))
    }
  }
}

/// The error of a probe whose detection found no toy file, for `rejection`, with the record of `detection`, what
/// detection recorded of its checks, which the cause of the one check of the toy format's detection stops. Too few
/// bytes, and a code that cannot be checked, name where reading stopped, as the second review of plan Phase 3, task
/// 6, asked, which read the four bytes `CCTo` without it; a limit that refused a read is exhausted, and stopped
/// detection, as the record's pairs say of each check's cause that the error keeps. Detection of a toy file gives no
/// diagnostic, so its record counts none. Bytes that rule the toy format out reach the detection inventory before
/// this, so they end where a code cannot be checked, which no probe reaches.
fn rejected(rejection: Rejection, budget: &mut Budget, detection: &mut Shortfalls) -> Error {
  match rejection {
    Rejection::InsufficientData { stop, limit, .. } => {
      let insufficient = insufficient_reason(limit);
      detection.stop(budget, &[Part::Detection], &insufficient);
      let record = detection.record(budget, 0);
      Error::format_not_determined(Some(insufficient), Vec::new(), Some(stop), budget.usage(), record)
    }
    Rejection::Unavailable { stop } => unavailable(Some(stop), budget, detection),
    Rejection::Unknown => unavailable(None, budget, detection),
  }
}

/// The error of a probe whose first element's code lies beyond a forward-only input's pinned prefix, where reading
/// stopped at `stop`: the toy format a candidate that could not be checked.
fn unavailable(stop: Option<u64>, budget: &mut Budget, detection: &mut Shortfalls) -> Error {
  let unavailable = Reason::of_kind(ReasonKind::RangeUnavailable);
  detection.stop(budget, &[Part::Detection], &unavailable);
  let record = detection.record(budget, 0);
  let candidates = vec![CandidateCheck::not_checkable(
    Format::Toy,
    Confidence::of(UNCHECKED_CONFIDENCE),
    Some(unavailable),
  )];
  Error::format_not_determined(None, candidates, stop, budget.usage(), record)
}

/// What a walk that stopped before the stream inventory observed: its diagnostics, which name no stream, since none
/// is declared before the inventory, and the primary input's `entry`, with the walk's storage then released. The
/// diagnostics are listed as a report lists them, at exactly their number, and counted as not kept where their list
/// cannot be reserved, so the record that the error then builds counts them, as the review of plan Phase 3, task 9,
/// found a list collected beyond the budget, with room for four uncharged.
fn observations(walk: &mut Walk, entry: SourceEntry) -> Observations {
  let diagnostics = walk.findings.diagnostics(&mut walk.budget, 0);
  walk.release();
  Observations::new(diagnostics, vec![entry])
}

#[cfg(test)]
mod tests {
  use std::io::{self, Cursor};

  use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};

  use super::{Walk, detect_format, probe};
  use crate::completeness::{Part, Reason, ReasonKind, SectionStatus};
  use crate::error::CheckState;
  use crate::input::tests::{Scripted, run};
  use crate::input::{Budget, Delivery, Failure, Forward, InternalSource, Memory, Window, WindowSizes, poll_once};
  use crate::model::{DetectionOutcome, Hint, Tag};
  use crate::prober::{AttachmentHandling, SectionRequest};
  use crate::source::{PositionalSource, SourceIdentifier, SourceOutcome};
  use crate::{Error, ErrorKind, Format, Limit, Limits, MediaReport, Prober};

  /// The file of a title and a stream, whose first element's header ends at 20.
  fn titled() -> Vec<u8> {
    ToyFile::new()
      .element(ToyElement::title("First"))
      .element(ToyElement::toy_stream(1, ToyFraming::Packet))
      .build()
      .unwrap()
  }

  /// The probe of `source` with `prober`'s options, its error's record read back through the strict reader.
  fn probed<Source: InternalSource>(source: &mut Source, prober: &Prober) -> Result<MediaReport, Error> {
    let (outcome, _) = run(probe(source, prober, None, &mut Walk::new(prober)));
    #[cfg(feature = "serde")]
    if let Err(error) = &outcome {
      let record = error.to_record();
      let text = serde_json::to_string(&record).unwrap();
      let read: crate::error::ErrorRecord =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
      assert_eq!(read, record);
    }
    outcome
  }

  /// The probe of `bytes` in memory with the default options but `limits`.
  fn probed_bytes(bytes: &[u8], limits: &Limits) -> Result<MediaReport, Error> {
    probed(&mut Memory::new(bytes), &Prober::new().with_limits(limits.clone()))
  }

  /// An empty packet element gives one diagnostic, which a working memory of 3,000 bytes keeps beside the walk's other
  /// storage, as before plan Phase 3, task 13: that task's review read a finding that named its source, 8 bytes
  /// larger, turn this probe partial, with its diagnostic counted and not kept.
  #[test]
  fn keeps_the_diagnostic_of_an_empty_packet_within_a_working_memory_of_3000_bytes() {
    let file = ToyFile::new().element(ToyElement::new(*b"PACK", &[])).build().unwrap();
    let report = probed_bytes(&file, &Limits::new().with_working_memory(3000)).unwrap();
    let omitted = report.completeness().record().omitted_diagnostics();
    let kept = (report.completeness().is_complete(), report.diagnostics().len(), omitted);
    assert_eq!(kept, (true, 1, 0));
  }

  #[test]
  fn reports_once_the_walk_read_its_first_element_and_stops_before_with_the_reason() {
    let file = titled();
    let stopped = probed_bytes(&file, &Limits::new().with_work_units(0)).unwrap_err();
    assert_eq!(stopped.kind(), &ErrorKind::NoStreamInventory);
    assert_eq!(stopped.format(), Some(&Format::Toy));
    // The stop names the primary input and the element whose work unit the limit refused.
    let located = (stopped.source_identifier(), stopped.offset());
    assert_eq!(located, (Some(SourceIdentifier::primary()), Some(12)));
    assert_eq!(
      stopped.reason().and_then(|reason| reason.limit()),
      Some(&Limit::WorkUnits)
    );
    // Detection's 16 bytes, and the first element's header of 8, whose code the walk reads again from memory.
    let observed = stopped.observations().unwrap();
    assert_eq!(observed.sources()[0].bytes_read(), Some(24));
    assert_eq!(stopped.usage().bytes_read(), 24);
    let one = probed_bytes(&file, &Limits::new().with_work_units(1)).unwrap();
    assert_eq!((one.streams().len(), one.usage().work_units()), (0, 1));
    let whole = probed_bytes(&file, &Limits::new()).unwrap();
    assert_eq!(whole.streams().len(), 1);
    assert_eq!((whole.size(), whole.usage().bytes_read()), (Some(40), 44));
    assert_eq!(whole.sources()[0].outcome(), &SourceOutcome::Opened);
    for cut in [16, 18, 19] {
      let truncated = probed_bytes(&file[..cut], &Limits::new()).unwrap_err();
      assert_eq!(truncated.kind(), &ErrorKind::NoStreamInventory, "{cut}");
      assert_eq!(truncated.reason().map(Reason::kind), Some(&ReasonKind::TruncatedInput));
      // Where reading stopped: the input's end, inside the first element's header.
      let located = (truncated.source_identifier(), truncated.offset());
      assert_eq!(located, (Some(SourceIdentifier::primary()), u64::try_from(cut).ok()));
    }
    assert!(probed_bytes(&file[..20], &Limits::new()).is_ok());
  }

  /// Bytes in memory that end at `kept` after the source's first `whole_reads` reads, as a file that shrinks
  /// between detection and the walk.
  struct Shrinking<'bytes> {
    bytes: &'bytes [u8],
    kept: usize,
    whole_reads: usize,
  }

  impl InternalSource for Shrinking<'_> {
    fn read_at(
      &mut self,
      budget: &mut Budget,
      position: u64,
      buffer: &mut [u8],
    ) -> impl Future<Output = Result<Delivery, Failure>> {
      std::future::ready(Ok(self.read_now(budget, position, buffer).unwrap()))
    }

    fn read_now(&mut self, budget: &mut Budget, position: u64, buffer: &mut [u8]) -> Option<Delivery> {
      let visible = if self.whole_reads > 0 {
        self.whole_reads = self.whole_reads.saturating_sub(1);
        self.bytes
      } else {
        &self.bytes[..self.kept]
      };
      Memory::new(visible).read_now(budget, position, buffer)
    }

    fn delivered_before(&self, position: u64) -> bool {
      position <= u64::try_from(self.kept).unwrap()
    }

    fn length(&mut self) -> impl Future<Output = io::Result<Option<u64>>> {
      std::future::ready(Ok(None))
    }

    fn bytes_read(&self) -> u64 {
      0
    }
  }

  #[test]
  fn gives_no_report_where_the_source_ends_at_the_first_element_after_detection_read_its_code() {
    let file = ToyFile::new().element(ToyElement::title("First")).build().unwrap();
    let mut source = Shrinking {
      bytes: &file,
      kept: 12,
      whole_reads: 2,
    };
    let stopped = probed(&mut source, &Prober::new()).unwrap_err();
    assert_eq!(stopped.reason().map(Reason::kind), Some(&ReasonKind::TruncatedInput));
  }

  #[test]
  fn ends_with_the_detection_s_outcome_where_no_toy_file_is_found() {
    let hinted = Prober::new().with_format_hint(Format::Avi);
    let unknown = probed(&mut Memory::new(b"RIFF\0\0\0\0WAVE"), &hinted).unwrap_err();
    assert_eq!(unknown.kind(), &ErrorKind::UnknownFormat);
    assert_eq!(unknown.hint().map(Hint::format), Some(&Format::Avi));
    // The toy format's detection copies the 12 bytes, and the detection inventory, which they leave to judge, copies
    // the first eight again from bytes in memory, whose size of 0 rules every RIFF form out before its form type.
    assert_eq!(unknown.usage().bytes_read(), 20);
    let short = probed(&mut Memory::new(b"CCTo"), &hinted).unwrap_err();
    assert_eq!(short.kind(), &ErrorKind::FormatNotDetermined);
    assert_eq!(short.reason().map(Reason::kind), Some(&ReasonKind::TruncatedInput));
    assert_eq!(short.candidates(), []);
    // The primary input ended at byte 4, where reading stopped.
    let located = (short.source_identifier(), short.offset());
    assert_eq!(located, (Some(SourceIdentifier::primary()), Some(4)));
    let padded = [&b"CCToy\0\x01\0\0\0\0\x10"[..], b"pad!", b"TITL\0\0\0\0"].concat();
    let sizes = WindowSizes {
      prefix: 16,
      window: 64,
      chunk: 8,
    };
    let mut forward = Window::sized(Forward(Cursor::new(&padded)), sizes);
    let unchecked = probed(&mut forward, &Prober::new()).unwrap_err();
    assert_eq!(unchecked.kind(), &ErrorKind::FormatNotDetermined);
    assert_eq!(unchecked.reason(), None);
    // The first code at 16 starts where the prefix ends.
    let located = (unchecked.source_identifier(), unchecked.offset());
    assert_eq!(located, (Some(SourceIdentifier::primary()), Some(16)));
    let candidate = &unchecked.candidates()[0];
    assert_eq!(
      (candidate.format(), candidate.state()),
      (&Format::Toy, &CheckState::NotCheckable)
    );
    assert_eq!(
      candidate.reason().map(Reason::kind),
      Some(&ReasonKind::RangeUnavailable)
    );
    let first = unchecked.record().first_reason(&Part::Detection);
    assert_eq!(
      first.map(|first| first.reason().kind()),
      Some(&ReasonKind::RangeUnavailable)
    );
  }

  #[test]
  fn keeps_what_the_probe_established_before_its_source_failed() {
    let file = titled();
    let detecting = probed(
      &mut Scripted::failing(&file, 6, io::ErrorKind::TimedOut),
      &Prober::new(),
    )
    .unwrap_err();
    assert_eq!(
      (detecting.kind(), detecting.offset()),
      (&ErrorKind::SourceFailed, Some(6))
    );
    assert_eq!(detecting.format(), None);
    assert!(detecting.observations().is_none() && detecting.partial_report().is_none());
    assert_eq!(detecting.to_string(), "the source failed at byte 6");
    let walking = probed(
      &mut Scripted::failing(&file, 18, io::ErrorKind::TimedOut),
      &Prober::new(),
    )
    .unwrap_err();
    assert_eq!((walking.format(), walking.offset()), (Some(&Format::Toy), Some(18)));
    let observed = walking.observations().unwrap();
    assert_eq!(observed.sources()[0].outcome(), &SourceOutcome::Failed);
    let after = probed(
      &mut Scripted::failing(&file, 30, io::ErrorKind::TimedOut),
      &Prober::new(),
    )
    .unwrap_err();
    let partial = after.partial_report().unwrap();
    assert_eq!(partial.sources()[0].outcome(), &SourceOutcome::Failed);
    assert_eq!(partial.size(), None);
    let failed = partial.completeness().record().first_reason(&Part::Discovery).unwrap();
    assert_eq!(failed.reason().kind(), &ReasonKind::SourceFailed);
    assert_eq!(failed.source_identifier().map(|source| source.value()), Some(0));
    assert_eq!(after.record(), partial.completeness().record());
    assert_eq!(
      after.source_failure().map(io::Error::kind),
      Some(io::ErrorKind::TimedOut)
    );
  }

  #[test]
  fn detects_each_outcome_and_fails_with_its_source() {
    let prober = Prober::new();
    let detected = |bytes: &[u8]| poll_once(detect_format(&mut Memory::new(bytes), &prober, None)).unwrap();
    let identified = detected(&titled()).unwrap();
    assert_eq!(identified.outcome(), &DetectionOutcome::Identified);
    assert_eq!(identified.format(), Some(&Format::Toy));
    assert_eq!(identified.confidence().map(|confidence| confidence.value()), Some(100));
    assert_eq!(identified.usage().bytes_read(), 16);
    // bytes that rule the toy format out are the inventory's to judge: a RIFF header that the input's end cut
    assert_eq!(
      detected(b"RIFF").unwrap().outcome(),
      &DetectionOutcome::InsufficientData
    );
    assert_eq!(
      detected(b"garbage of no format").unwrap().outcome(),
      &DetectionOutcome::Unknown
    );
    let short = detected(b"CCToy").unwrap();
    assert_eq!(
      (short.outcome(), short.bytes_needed()),
      (&DetectionOutcome::InsufficientData, Some(16))
    );
    let padded = [&b"CCToy\0\x01\0\0\0\0\x10"[..], b"pad!", b"TITL"].concat();
    let sizes = WindowSizes {
      prefix: 16,
      window: 64,
      chunk: 8,
    };
    let mut forward = Window::sized(Forward(Cursor::new(&padded)), sizes);
    let unchecked = poll_once(detect_format(&mut forward, &prober, None)).unwrap().unwrap();
    assert_eq!(unchecked.outcome(), &DetectionOutcome::InsufficientData);
    assert_eq!(
      (unchecked.bytes_needed(), unchecked.insufficient_reason()),
      (None, None)
    );
    let mut failing = Scripted::failing(&padded, 2, io::ErrorKind::TimedOut);
    let (failed, _) = run(detect_format(&mut failing, &prober, None));
    assert_eq!(failed.unwrap_err().kind(), &ErrorKind::SourceFailed);
    // `00 01` as the offset's first bytes put the first code beyond a forward-only input's prefix of 64 KiB, so no
    // length that the input could give decides, while the same bytes in memory need 65,540.
    let cut = b"CCToy\0\x01\0\0\x01";
    let mut forward = Window::new(Forward(Cursor::new(cut)));
    let beyond = poll_once(detect_format(&mut forward, &prober, None)).unwrap().unwrap();
    assert_eq!(
      (beyond.outcome(), beyond.bytes_needed()),
      (&DetectionOutcome::InsufficientData, None)
    );
    assert_eq!(
      beyond.insufficient_reason().map(Reason::kind),
      Some(&ReasonKind::TruncatedInput)
    );
    assert_eq!(detected(cut).unwrap().bytes_needed(), Some(65_540));
  }

  /// A caller's source of a toy file that states the length `length`, however long the file is.
  struct Stating {
    bytes: Vec<u8>,
    length: u64,
  }

  impl PositionalSource for Stating {
    fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
      let start = usize::try_from(position).unwrap().min(self.bytes.len());
      io::Read::read(&mut &self.bytes[start..], buffer)
    }

    fn length(&mut self) -> io::Result<Option<u64>> {
      Ok(Some(self.length))
    }
  }

  /// A caller's source of `bytes` whose length query fails.
  struct Unmeasured(Vec<u8>);

  impl PositionalSource for Unmeasured {
    fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
      let start = usize::try_from(position).unwrap().min(self.0.len());
      io::Read::read(&mut &self.0[start..], buffer)
    }

    fn length(&mut self) -> io::Result<Option<u64>> {
      Err(io::Error::from(io::ErrorKind::TimedOut))
    }
  }

  #[test]
  fn keeps_the_size_that_the_reads_observed_when_the_length_query_fails() {
    let error = Prober::new()
      .add_toy_format()
      .probe_source(Unmeasured(titled()))
      .unwrap_err();
    assert_eq!((error.kind(), error.offset()), (&ErrorKind::SourceFailed, None));
    assert_eq!(
      error.source_failure().map(io::Error::kind),
      Some(io::ErrorKind::TimedOut)
    );
    // The walk delivered all 40 bytes and read nothing at 40.
    let partial = error.partial_report().unwrap();
    assert_eq!(partial.size(), Some(40));
    assert_eq!(partial.sources()[0].outcome(), &SourceOutcome::Failed);
  }

  #[test]
  fn leaves_a_length_beyond_the_exact_range_out_of_the_size_and_keeps_it_in_the_details() {
    let bytes = titled();
    let stated = |length| {
      let source = Stating {
        bytes: bytes.clone(),
        length,
      };
      Prober::new().add_toy_format().probe_source(source).unwrap()
    };
    let largest = (1 << 53) - 1;
    let within = stated(largest);
    assert_eq!((within.size(), within.format_details()), (Some(largest), None));
    let beyond = stated(1 << 53);
    assert_eq!(beyond.size(), None);
    let diagnostic = beyond.diagnostics().last().unwrap();
    assert_eq!(diagnostic.code().as_str(), "toy.size_beyond_exact_range");
    assert_eq!(diagnostic.offset(), None);
    let details = beyond.format_details().unwrap();
    assert_eq!(details.as_str(), "toy");
    let exact = &details.exact_values()[0];
    assert_eq!(
      (exact.field(), exact.numerator(), exact.denominator()),
      ("size", "9007199254740992", None)
    );
    assert_eq!(
      (exact.inputs()[0].name(), exact.inputs()[0].value()),
      ("length", "9007199254740992")
    );
    #[cfg(feature = "serde")]
    {
      let text = serde_json::to_string(&beyond).unwrap();
      let read: MediaReport = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
      assert_eq!(read, beyond);
    }
  }

  /// What the strict reader says of `value`, a record of type `Record`: nothing where it reads, or its message.
  #[cfg(feature = "serde")]
  fn refusal<Record: serde::de::DeserializeOwned>(value: &serde_json::Value) -> Option<String> {
    serde_json::from_value::<Record>(value.clone())
      .err()
      .map(|error| error.to_string())
  }

  #[cfg(feature = "serde")]
  #[test]
  fn refuses_toy_details_beside_another_format_and_a_field_of_the_report_beside_its_exact_value() {
    use serde_json::json;
    let source = Stating {
      bytes: titled(),
      length: 1 << 53,
    };
    let written = serde_json::to_value(Prober::new().add_toy_format().probe_source(source).unwrap()).unwrap();
    assert_eq!(refusal::<MediaReport>(&written), None);
    let mut avi = written.clone();
    avi["format"] = json!("avi");
    let refused = refusal::<MediaReport>(&avi).unwrap();
    assert!(refused.contains("of a kind that the format does not have"), "{refused}");
    let rational = json!({ "numerator": 1, "denominator": 1 });
    let estimate = json!({ "value": rational, "method": "constant_bit_rate_over_size" });
    let members = [
      ("size", None, vec![("size", json!(40))]),
      (
        "duration",
        Some("1"),
        vec![
          ("duration", rational.clone()),
          ("duration_provenance", json!("declared")),
        ],
      ),
      (
        "bit_rate",
        Some("1"),
        vec![
          ("bit_rate", rational.clone()),
          ("bit_rate_provenance", json!("declared")),
        ],
      ),
      (
        "estimated_duration",
        Some("1"),
        vec![("estimated_duration", estimate.clone())],
      ),
      ("estimated_bit_rate", Some("1"), vec![("estimated_bit_rate", estimate)]),
    ];
    for (field, denominator, values) in members {
      let mut report = written.clone();
      for (name, value) in values {
        report[name] = value;
      }
      // The member reads beside the exact size, and not beside its own exact value.
      if field != "size" {
        assert_eq!(refusal::<MediaReport>(&report), None, "{field}");
      }
      let exact = &mut report["format_details"]["exact_values"][0];
      exact["field"] = json!(field);
      if let Some(denominator) = denominator {
        exact["denominator"] = json!(denominator);
      }
      let refused = refusal::<MediaReport>(&report).unwrap();
      assert!(
        refused.contains("beside its value beyond the exact range"),
        "{field}: {refused}"
      );
      // An owned exact value of the same field is the phases' to check.
      report["format_details"]["exact_values"][0]["owner"] =
        json!({ "kind": "stream", "index": 0, "chapter_path": [] });
      report["format_details"]["exact_values"][0]["stream"] = json!(0);
      assert_eq!(refusal::<MediaReport>(&report), None, "{field}");
    }
  }

  #[cfg(feature = "serde")]
  #[test]
  fn refuses_observed_toy_details_beside_another_format_or_with_an_owner() {
    use serde_json::json;
    let stopped = probed_bytes(&titled(), &Limits::new().with_work_units(0)).unwrap_err();
    let mut written = serde_json::to_value(stopped.to_record()).unwrap();
    let exact = json!({ "field": "size", "numerator": "9007199254740992", "inputs": [] });
    written["observations"]["format_details"] = json!({
      "kind": "toy",
      "conflicts": [],
      "observed_lower_bounds": [],
      "exact_values": [exact],
      "undecoded_titles": [],
    });
    assert_eq!(refusal::<crate::error::ErrorRecord>(&written), None);
    let mut avi = written.clone();
    avi["format"] = json!("avi");
    let refused = refusal::<crate::error::ErrorRecord>(&avi).unwrap();
    assert!(refused.contains("of a kind that the format does not have"), "{refused}");
    let owners = [
      (json!({ "kind": "stream", "index": 999, "chapter_path": [] }), Some(999)),
      (json!({ "kind": "edition", "index": 0, "chapter_path": [] }), None),
    ];
    for (owner, stream) in owners {
      let mut owned = written.clone();
      let entry = &mut owned["observations"]["format_details"]["exact_values"][0];
      entry["owner"] = owner;
      if let Some(stream) = stream {
        entry["stream"] = json!(stream);
      }
      let refused = refusal::<crate::error::ErrorRecord>(&owned).unwrap();
      assert!(refused.contains("observed format details name an owner"), "{refused}");
    }
  }

  #[test]
  fn keeps_what_a_header_established_when_the_read_of_its_body_fails() {
    let failed = |file: &[u8], at| {
      let error = probed(
        &mut Scripted::failing(file, at, io::ErrorKind::TimedOut),
        &Prober::new(),
      )
      .unwrap_err();
      error.partial_report().cloned().unwrap()
    };
    // The title's header ends at 20, where its text's read fails.
    let cut_title = failed(&titled(), 20);
    let titles = cut_title.tag_sets()[0].tags();
    assert_eq!(titles.iter().map(Tag::value).collect::<Vec<_>>(), [None]);
    let companion = ToyFile::new()
      .element(ToyElement::companion("extra"))
      .element(ToyElement::toy_stream(1, ToyFraming::Packet))
      .build()
      .unwrap();
    let expected = failed(&companion, 20);
    let reference = &expected.external_references()[0];
    assert_eq!(reference.identifier(), None);
    let first = expected.completeness().record().first_reason(&Part::Companions);
    assert_eq!(
      first.map(|first| first.reason().kind()),
      Some(&ReasonKind::CompanionsNotEnabled)
    );
    // A reference after a title at 12, whose offset's read at 33 fails.
    let referenced = ToyFile::new()
      .element(ToyElement::title("First").labeled("first"))
      .element(ToyElement::title_reference("first"))
      .build()
      .unwrap();
    let both = failed(&referenced, 33);
    let values: Vec<_> = both.tag_sets()[0]
      .tags()
      .iter()
      .map(|tag| tag.value().is_some())
      .collect();
    assert_eq!(values, [true, false]);
  }

  #[test]
  fn leaves_out_every_section_that_the_caller_skipped_and_reads_no_title_for_skipped_tags() {
    let file = ToyFile::new()
      .element(ToyElement::title("Kept"))
      .element(ToyElement::title_reference_at(4))
      .element(ToyElement::new(*b"TITL", &[b'x'; 300]))
      .element(ToyElement::stream(
        1,
        ToyFraming::Packet,
        ToyRepresentation::OneByteLengths,
        *b"XCOD",
      ))
      .build()
      .unwrap();
    let skipping = Prober::new()
      .with_tags(SectionRequest::Skip)
      .with_chapters(SectionRequest::Skip)
      .with_attachments(AttachmentHandling::Skip);
    let report = probed(&mut Memory::new(&file), &skipping).unwrap();
    let completeness = report.completeness();
    assert_eq!(report.tag_sets(), []);
    assert_eq!(
      (completeness.tags(), completeness.chapters()),
      (&SectionStatus::NotRequested, &SectionStatus::NotRequested)
    );
    assert_eq!(completeness.attachments(), &SectionStatus::NotApplicable);
    assert_eq!((report.diagnostics(), completeness.reasons()), (&[][..], &[][..]));
    assert!(completeness.is_complete());
    let no_attachment = skipping.with_cover_art(AttachmentHandling::Skip);
    let cut = probed(&mut Memory::new(&file[..file.len() - 3]), &no_attachment).unwrap();
    assert_eq!(cut.completeness().attachments(), &SectionStatus::NotRequested);
    let parts: Vec<_> = cut
      .completeness()
      .reasons()
      .iter()
      .map(|reason| reason.part().clone())
      .collect();
    assert_eq!(parts, [Part::Discovery, Part::Companions]);
    #[cfg(feature = "serde")]
    for skipped in [report, cut] {
      let text = serde_json::to_string(&skipped).unwrap();
      let read: MediaReport = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));
      assert_eq!(read, skipped);
    }
  }

  #[test]
  fn judges_a_first_code_that_crosses_the_pinned_prefix_by_its_bytes_inside() {
    let crossing = |code: &[u8]| {
      let mut file = ToyFile::new().with_first_element(65_535).build().unwrap();
      file.resize(65_535, 0);
      file.extend_from_slice(code);
      let mut forward = Window::new(Forward(Cursor::new(file)));
      poll_once(detect_format(&mut forward, &Prober::new(), None))
        .unwrap()
        .unwrap()
    };
    assert_eq!(crossing(b"XXXX\0\0\0\0").outcome(), &DetectionOutcome::Unknown);
    let unchecked = crossing(b"TITL\0\0\0\0");
    assert_eq!(
      (unchecked.outcome(), unchecked.bytes_needed()),
      (&DetectionOutcome::InsufficientData, None)
    );
  }
}
