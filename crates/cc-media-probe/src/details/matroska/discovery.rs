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

//! What a report that is read lacks of its first segment, and what explains that (JSON guide section 8; API section
//! 5.3). A probe leaves nothing out without a reason of discovery. So each thing that is missing needs one that can
//! have kept it from the report: one that is kept or first, or one that was omitted. An omitted reason tells neither
//! its part nor its kind, but it is one reason, so it explains nothing where another of the report's needs has it
//! (`omitted_at_least`). The review of plan revision 309 read reports in which one reason of the headers, or one of a
//! field that this version does not read, excused everything.
//!
//! **An omitted reason settles no more than one that is given,** so whatever a given one rules out, one that something
//! else in the report states does too (`told`). The review of plan revision 310 read a report with a type of audio
//! alone beside an end that was not observed, once that reason had been omitted.

use std::collections::HashSet;

use super::MatroskaDetails;
use super::constants::{LEAST_DOCUMENT, LEAST_HEADERS, LEAST_MASTER};
use super::timing::SegmentSize;
use crate::completeness::{
  DAMAGED_STRUCTURE, DiscoveryStatus, END_NOT_OBSERVED, FURTHER_SEGMENTS, Lacking, Missing, Part, PartReason, Reason,
  ReasonKind, SectionStatus, StatedReason, TRUNCATED_INPUT, stated_reasons_not_kept, stores,
};
use crate::constants::{
  BEYOND_EXACT_RANGE_CODE, MATROSKA_AUDIO, REPEATED_SEGMENT_CODE, SEEK_RECOVERY_CODE, TRAILING_DATA_CODE, WEB_AUDIO,
};
use crate::model::MediaType;
use crate::utilities::widen;
use crate::{Limit, MediaReport, StreamKind};

/// The reasons of discovery, those kept and the first.
pub(super) fn reasons_of_discovery(report: &MediaReport) -> impl Iterator<Item = &PartReason> {
  let completeness = report.completeness();
  let first = completeness.record().first_reasons();
  let reasons = completeness.reasons().iter().chain(first);
  reasons.filter(|reason| reason.part() == &Part::Discovery)
}

/// Those of them that name no stream.
fn open_reasons(report: &MediaReport) -> impl Iterator<Item = &Reason> {
  reasons_of_discovery(report)
    .filter(|reason| reason.stream().is_none())
    .map(PartReason::reason)
}

/// Whether the reason tells of a part of the input that was not walked: neither of a field that this version does not
/// read, nor of what follows the first segment, nor of the input's end alone, which another reason kept from sight.
pub(super) fn takes_a_part(reason: &Reason) -> bool {
  !matches!(
    reason.kind(),
    ReasonKind::UnsupportedStructure | ReasonKind::FurtherSegmentsNotExamined | ReasonKind::EndOfInputNotObserved
  )
}

/// Whether the reason names a limit that keeps an item from being stored, or one of a newer version.
pub(super) fn names_the_storage(reason: &Reason) -> bool {
  reason.exhausted_limit().is_some_and(stores)
}

/// Whether the reason is damage, or one of a newer kind, which can stand for it.
pub(super) fn tells_of_damage(reason: &Reason) -> bool {
  reason.kind() == &ReasonKind::DamagedStructure || reason.is_of_a_newer_kind()
}

fn tells_of_further_segments(reason: &Reason) -> bool {
  reason.kind() == &ReasonKind::FurtherSegmentsNotExamined
}

/// Whether the reason tells what ended the walk, whichever part it stands against: the input's end, a source that
/// failed, or a limit behind which nothing more is read.
fn ends_the_walk(reason: &Reason) -> bool {
  matches!(reason.kind(), ReasonKind::TruncatedInput | ReasonKind::SourceFailed)
    || matches!(reason.exhausted_limit(), Some(Limit::BytesRead | Limit::WorkUnits))
}

/// What ended the walk by the parts that the first segment holds beside its streams.
fn ends_in_a_section(report: &MediaReport) -> impl Iterator<Item = &Reason> {
  let completeness = report.completeness();
  let reasons = completeness
    .reasons()
    .iter()
    .chain(completeness.record().first_reasons());
  let of_the_segment = reasons.filter(|reason| {
    matches!(
      reason.part(),
      Part::Tags | Part::Chapters | Part::Attachments | Part::Timing
    )
  });
  of_the_segment
    .map(PartReason::reason)
    .filter(|reason| ends_the_walk(reason))
}

/// Whether the end of the input was not observed, by a reason that the report gives.
pub(super) fn missed_the_end(report: &MediaReport) -> bool {
  open_reasons(report).any(|reason| reason.kind() == &ReasonKind::EndOfInputNotObserved)
}

impl MatroskaDetails {
  /// The fewest bytes ahead of the first segment's data: an EBML header with the `DocType` alone and the header of the
  /// `Segment`.
  pub(super) fn ahead(&self) -> u64 {
    LEAST_HEADERS.saturating_add(widen(self.document_type().len()))
  }

  /// Whether the first segment, which has a `Tracks`, each document that follows it and the input's end lie one behind
  /// the other.
  pub(super) fn has_room_for_its_documents(&self, length: Option<u64>) -> bool {
    let first = self.ahead().saturating_add(LEAST_MASTER);
    let mut further = self.further_segments().iter();
    // Nothing lies past the largest offset, whatever the length of the input.
    let end = further.try_fold(first, |least, segment| {
      let position = segment.position().offset();
      position.checked_add(LEAST_DOCUMENT).filter(|_| position >= least)
    });
    end.is_some_and(|end| length.is_none_or(|length| length >= end))
  }

  /// Whether data of so many `bytes` in the first segment end ahead of `end`, and ahead of the largest offset.
  fn fits(&self, bytes: u64, end: Option<u64>) -> bool {
    let reaches = bytes.checked_add(self.ahead());
    reaches.is_some_and(|reaches| end.is_none_or(|end| reaches <= end))
  }

  /// Whether the first segment can have data of that size: they hold a `Tracks`, and end ahead of the next document
  /// and, where the probe walked the segment to its end, of the input's. A probe that did knows the size, and nothing
  /// ended it in the segment.
  pub(super) fn can_have(&self, size: &SegmentSize, report: &MediaReport) -> bool {
    let next = self
      .further_segments()
      .first()
      .map(|segment| segment.position().offset());
    let has_ended = self.has_ended(report);
    if has_ended && self.ends_in_the_segment(report).next().is_some() {
      return false;
    }
    match size {
      SegmentSize::Stated(bytes) => {
        *bytes >= LEAST_MASTER
          && self.fits(*bytes, next)
          && (!has_ended || self.fits(*bytes, self.input_length(report)))
      }
      SegmentSize::Missing => !has_ended,
      SegmentSize::Open => true,
    }
  }

  /// What ended the walk inside the first segment.
  fn ends_in_the_segment<'report>(&self, report: &'report MediaReport) -> impl Iterator<Item = &'report Reason> {
    ends_in_a_section(report).chain(self.ends_in_an_entry(report))
  }

  /// Whether the first segment declares more bytes than the input has, by its bit rate.
  fn is_cut_by_the_end(&self, report: &MediaReport) -> bool {
    match self.segment_size(report) {
      Some(SegmentSize::Stated(bytes)) => !self.fits(bytes, self.input_length(report)),
      _ => false,
    }
  }

  /// Whether the report says that another segment follows the first one: one that the details list, or one behind the
  /// same EBML header, which has no position to start from and so a warning alone (the review of plan revision 311).
  fn has_another_segment(&self, report: &MediaReport) -> bool {
    !self.further_segments().is_empty() || has_diagnostic(report, REPEATED_SEGMENT_CODE)
  }

  /// The reasons without a stream that discovery has by what the report says elsewhere: that of another segment, that
  /// of damage behind which the index gave an element, that of a length which is missing, that of a segment which
  /// declares more than the input has, and what ended the walk, since discovery is complete only where the walk reached
  /// the input's end (plan Phase 5, task 4).
  fn stated<'report>(&self, report: &'report MediaReport) -> impl Iterator<Item = &'report Reason> {
    let stated = [
      (self.has_another_segment(report), &FURTHER_SEGMENTS),
      (recovered(report), &DAMAGED_STRUCTURE),
      (self.lacks_its_length(report), &END_NOT_OBSERVED),
      (self.is_cut_by_the_end(report), &TRUNCATED_INPUT),
    ];
    let stated = stated
      .into_iter()
      .filter_map(|(is_stated, reason)| is_stated.then_some(reason));
    stated.chain(self.ends_in_the_segment(report))
  }

  /// The reasons without a stream that discovery has, those that the report gives and those that it states elsewhere.
  pub(super) fn told<'report>(&self, report: &'report MediaReport) -> impl Iterator<Item = &'report Reason> {
    open_reasons(report).chain(self.stated(report))
  }

  /// Whether the report says that the probe walked the first segment to its end: another one or other data follow, no
  /// tags were left behind (plan Phase 5, task 13) or the audio type says that nothing was.
  pub(super) fn has_ended(&self, report: &MediaReport) -> bool {
    let media_type = report.media_type().map(MediaType::as_str);
    self.has_another_segment(report)
      || report.completeness().tags() == &SectionStatus::Complete
      || media_type.is_some_and(|own| own == MATROSKA_AUDIO || own == WEB_AUDIO)
      || open_reasons(report).any(tells_of_further_segments)
      || has_trailing_data(report)
  }

  /// The reasons that discovery has by what the report says elsewhere, and that it does not give: those that `stated`
  /// lists, and that of each entry for which a header falls short, which names the stream. One of a newer kind can
  /// stand for each. And that of the timing for a time that no segment can have.
  pub(in crate::details) fn untold<'report>(&self, report: &'report MediaReport) -> Vec<StatedReason<'report>> {
    let completeness = report.completeness();
    let of_the_timing = self.untold_of_the_timing(report);
    if matches!(completeness.discovery(), DiscoveryStatus::Unrecognized(_)) {
      return of_the_timing.into_iter().collect();
    }
    // What a reason is of: a stream, or the whole of discovery.
    let of = |reason: &PartReason| Some(reason.stream());
    let newer = reasons_of_discovery(report).filter(|reason| reason.reason().is_of_a_newer_kind());
    let newer: HashSet<Option<usize>> = newer.map(PartReason::stream).collect();
    let mut causes = HashSet::new();
    let open = self.stated(report).map(|reason| (None, reason));
    let of_streams = self.told_by_headers(report).map(|told| (Some(told.index), told.cause));
    let stated = open.chain(of_streams).filter(|(stream, _)| !newer.contains(stream));
    let stated = stated.filter(|(stream, reason)| causes.insert((*stream, reason.stated_cause())));
    let lacking = stated_reasons_not_kept(completeness, &Part::Discovery, of, stated).into_iter();
    let lacking = lacking.map(|(stream, reason)| StatedReason {
      stream,
      ..StatedReason::new(&Part::Discovery, reason)
    });
    lacking.chain(of_the_timing).collect()
  }

  /// What the report lacks that no reason explains which it gives or `untold` asks for, beside a first segment of that
  /// `size`. A discovery status of a newer version leaves it open, since only that version knows what it says.
  pub(super) fn lacks(&self, size: &SegmentSize, report: &MediaReport) -> Lacking {
    if matches!(report.completeness().discovery(), DiscoveryStatus::Unrecognized(_)) {
      return Lacking::default();
    }
    let told: Vec<&Reason> = self.told(report).collect();
    let is_told = |explains: &dyn Fn(&Reason) -> bool| told.iter().any(|reason| explains(reason));
    let is_refused = |reason: &Reason| names_the_storage(reason) || reason.is_of_a_newer_kind();
    // What stopped the walk behind the first segment took nothing of that one, but damage and a limit of the storage
    // can have come before.
    let has_ended = self.has_ended(report);
    let hides_a_part = |reason: &Reason| {
      let can_come_before = is_refused(reason) || reason.kind() == &ReasonKind::DamagedStructure;
      takes_a_part(reason) && (!has_ended || can_come_before)
    };
    let lacks_a_part = self.tracks().is_empty() || matches!(size, SegmentSize::Missing);
    // The end of an input that was not observed has a cause of its own, whether the report gives that reason or not.
    let is_open = lacks_the_audio_type(report) || missed_the_end(report) || self.lacks_its_length(report);
    let leaves_it_open = |reason: &Reason| takes_a_part(reason) || tells_of_further_segments(reason);
    // The storage alone keeps a link from having its reference, and a length from standing anywhere.
    let is_unkept = self.is_too_long(report) || self.links_without_references(report).is_some_and(|links| links > 0);
    let of_a_part = if has_ended { Missing::ByEither } else { Missing::Open };
    let needs = [
      (lacks_a_part && !is_told(&hides_a_part), of_a_part),
      (
        self.lacks_a_version(report) && !is_told(&tells_of_damage),
        Missing::ByDamage,
      ),
      (is_open && !is_told(&leaves_it_open), Missing::Open),
      (is_unkept && !is_told(&is_refused), Missing::ByStorage),
    ];
    Lacking {
      beyond: needs
        .into_iter()
        .filter_map(|(is_missing, by)| is_missing.then_some(by))
        .collect(),
      ..self.unexplained_tracks(report)
    }
  }

  /// Whether the report lacks a version of the document type that no warning tells of as one of a length that no number
  /// has, beside those of what else it warns of. A header that was read whole has a default for each (API section
  /// 11.4), so damage cut this one short.
  fn lacks_a_version(&self, report: &MediaReport) -> bool {
    let missing = self.missing_versions();
    // An omitted diagnostic that can tell of the length does, where no reason is given for that. The length's reason
    // would explain nothing else and need another one beside it, while damage explains every version.
    let is_of_the_length = !missed_the_end(report) && self.leaves_its_length_open(report);
    let has_one = is_of_the_length && self.has_warnings_for(report, 0, 1);
    missing > 0 && !self.has_warnings_for(report, missing, u64::from(has_one))
  }

  /// Whether the report has no length of its input and no diagnostic that tells why: that data of no document follow
  /// the segment, which count as the end (plan Phase 5, task 4), or that the length is beyond the exact range.
  fn leaves_its_length_open(&self, report: &MediaReport) -> bool {
    self.input_length(report).is_none() && !has_trailing_data(report) && !is_beyond_the_exact_range(report)
  }

  /// Whether nothing but a reason of discovery can tell why the report has no length of its input. An omitted
  /// diagnostic can, where it is of nothing else.
  fn lacks_its_length(&self, report: &MediaReport) -> bool {
    self.leaves_its_length_open(report) && !self.has_warnings_for(report, 0, 1)
  }

  /// Whether the length of the input is beyond the exact range and stands nowhere, which only the storage can refuse.
  fn is_too_long(&self, report: &MediaReport) -> bool {
    self.input_length(report).is_none() && is_beyond_the_exact_range(report)
  }
}

/// Whether the report has the warning of that `code`.
pub(super) fn has_diagnostic(report: &MediaReport, code: &str) -> bool {
  report.diagnostics().iter().any(|entry| entry.warns_of(code))
}

/// Whether the report has the diagnostic of an element that the index gave, which only damage right in the segment has
/// the probe look for (plan Phase 5, task 13).
pub(super) fn recovered(report: &MediaReport) -> bool {
  has_diagnostic(report, SEEK_RECOVERY_CODE)
}

/// Whether the report has the diagnostic of data behind the first segment that start no document.
fn has_trailing_data(report: &MediaReport) -> bool {
  has_diagnostic(report, TRAILING_DATA_CODE)
}

/// Whether the report has the diagnostic of a length beyond the exact range, which names the start of the input.
fn is_beyond_the_exact_range(report: &MediaReport) -> bool {
  let mut diagnostics = report.diagnostics().iter();
  diagnostics.any(|entry| entry.warns_of(BEYOND_EXACT_RANGE_CODE) && entry.offset() == Some(0))
}

/// Whether the report has audio streams, no other stream that can be video and no media type.
fn lacks_the_audio_type(report: &MediaReport) -> bool {
  let has = |is_meant: fn(&StreamKind) -> bool| report.streams().iter().any(|stream| is_meant(stream.kind()));
  let can_be_video = |kind: &StreamKind| {
    matches!(
      kind,
      StreamKind::Video | StreamKind::Unknown | StreamKind::Unrecognized(_)
    )
  };
  report.media_type().is_none() && has(|kind| kind == &StreamKind::Audio) && !has(can_be_video)
}
