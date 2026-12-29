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

//! What the warnings of a report that is read, or of an error's observations, can tell of the first segment (JSON guide
//! section 8). A probe warns of each value that the specification forbids, of each text that it could not decode, of
//! each quantity beyond the exact range, of an entry that lacks an identity and of what stands where another document
//! would, always at the place of the element. So each such thing has a warning there, or one that was omitted.
//!
//! **An omitted diagnostic stands for one thing alone.** It tells neither its code nor its place, but it is one, as an
//! omitted reason is one reason (`omitted_at_least`). The review of plan revision 314 read reports in which one stood
//! for a forbidden version and for the length of the input, and for a number of 0 and for a missing codec. So what the
//! warnings that are kept leave open is counted together. A length and a version that are missing can have a reason of
//! discovery instead, so they take what the others leave.
//!
//! **An error has no status that tells of its header.** A version that it lacks was stored with a length that no number
//! has, damaged, or never read, since the probe ended ahead of it. Of the last a warning of the header tells. The
//! review of plan revision 315 read an error without any of them.

use super::constants::LEAST_MASTER;
use super::discovery::tells_of_damage;
use super::places::{Extent, Layout, Places};
use super::timing::SegmentSize;
use super::{LinkedSegment, MatroskaDetails};
use crate::MediaReport;
use crate::completeness::{LimitRecord, Part};
use crate::constants::{BIT_RATE_FIELD, DURATION_FIELD, SIZE_FIELD};
use crate::diagnostics::Diagnostic;
use crate::utilities::widen;

/// How many entries that the probe read whole lack an identity which nothing but damage explains, by whether the
/// `CodecID` is it. One warning tells whatever an entry lacks, and one of its own that an identity was stored with a
/// length that no number has.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Entries {
  pub(super) without_a_codec: u64,
  pub(super) without_another: u64,
}

/// The diagnostics that stand beside the details, and what else of their report bears on them.
struct Warnings {
  /// Where those stand that are kept, or nothing where no input has them there.
  places: Option<Places>,
  omitted: u64,
  entries: Entries,
}

/// What `given` leaves open of `needed`, taken out of it.
fn left_open(needed: u64, given: &mut u64) -> u64 {
  let own = needed.min(*given);
  *given = given.saturating_sub(own);
  needed.saturating_sub(own)
}

impl MatroskaDetails {
  /// What the details alone tell of where the first segment lies, which has data of `least` bytes or more.
  fn extent(&self, least: u64) -> Extent {
    let place = |segment: &crate::details::FurtherSegment| segment.position().offset();
    let further = self.further_segments();
    Extent {
      ahead: self.ahead(),
      least,
      further: further.first().map(place).zip(further.last().map(place)),
      ..Extent::default()
    }
  }

  fn warnings(&self, report: &MediaReport) -> Warnings {
    let bytes = match self.segment_size(report) {
      Some(SegmentSize::Stated(bytes)) => Some(bytes),
      _ => None,
    };
    let extent = Extent {
      bytes,
      has_ended: self.has_ended(report),
      length: self.input_length(report),
      ..self.extent(LEAST_MASTER)
    };
    Warnings {
      places: Places::of(report.diagnostics(), &extent),
      omitted: report.completeness().record().omitted_diagnostics(),
      entries: self.entries_to_warn_of(report),
    }
  }

  /// How many texts the details keep undecoded, each of an element of its own.
  fn undecoded_texts(&self) -> u64 {
    let links = [self.previous_segment(), self.next_segment()].into_iter().flatten();
    let of_the_segment = [
      self.undecoded_title(),
      self.undecoded_muxing_application(),
      self.undecoded_writing_application(),
    ];
    let of_the_tracks = self.tracks().iter().map(|track| track.undecoded_codec_name());
    let texts = of_the_segment
      .into_iter()
      .chain(links.map(LinkedSegment::undecoded_filename))
      .chain(of_the_tracks);
    widen(texts.flatten().count())
  }

  /// How many omitted diagnostics the details need at the least, beside so many `versions` that they lack for a length
  /// which no number has: the fewest by where the segment can lie, or nothing where it can lie nowhere.
  fn omitted_warnings(&self, warnings: &Warnings, versions: u64) -> Option<u64> {
    let places = warnings.places.as_ref()?;
    let is_exact = |field: &&str| self.exact(field).is_some();
    let quantities = |fields: &[&str]| widen(fields.iter().filter(|field| is_exact(field)).count());
    // The duration and the bit rate have theirs at one place, the start of the segment's data.
    let wherever = [
      self.undecoded_texts().saturating_sub(places.texts),
      quantities(&[SIZE_FIELD]).saturating_sub(places.sizes),
      quantities(&[DURATION_FIELD, BIT_RATE_FIELD]).saturating_sub(places.times),
    ];
    let wherever = wherever.into_iter().fold(0, u64::saturating_add);
    let versions = versions.saturating_add(self.forbidden_versions());
    let values = self.forbidden_values();
    let by_place = |layout: Layout| {
      let Layout {
        settings,
        values: mut of_the_segment,
        entries: mut of_entries,
      } = layout;
      // Each of these takes the warnings that nothing else can have ahead of those that something else can.
      let others = left_open(warnings.entries.without_a_codec, &mut of_entries)
        .saturating_add(left_open(values, &mut of_the_segment));
      let entries = left_open(warnings.entries.without_another, &mut of_entries);
      let entries = left_open(entries, &mut of_the_segment);
      let versions = versions.saturating_sub(settings);
      [others, entries, versions, wherever]
        .into_iter()
        .fold(0, u64::saturating_add)
    };
    places.layouts().map(by_place).min()
  }

  /// Whether the `warnings` suffice for everything in the details that a probe warns of, and for so many `versions` and
  /// so many `others` that they lack beside.
  fn are_told(&self, warnings: &Warnings, versions: u64, others: u64) -> bool {
    let needed = self.omitted_warnings(warnings, versions);
    needed.is_some_and(|needed| needed.saturating_add(others) <= warnings.omitted)
  }

  /// Whether those of `report` do.
  pub(super) fn has_warnings_for(&self, report: &MediaReport, versions: u64, others: u64) -> bool {
    self.are_told(&self.warnings(report), versions, others)
  }

  /// Whether the diagnostics of `report` are those of its details.
  pub(super) fn has_its_warnings(&self, report: &MediaReport) -> bool {
    self.has_warnings_for(report, 0, 0)
  }

  /// How many versions of the document type the details lack.
  pub(super) fn missing_versions(&self) -> u64 {
    let versions = [self.document_type_version(), self.document_type_read_version()];
    widen(versions.into_iter().filter(Option::is_none).count())
  }

  /// Whether the details have anything of an `Info`.
  fn has_information(&self) -> bool {
    let fields = [
      self.timestamp_scale().is_some(),
      self.stored_duration().is_some(),
      self.date_utc().is_some(),
      self.segment_unique_identifier().is_some(),
      self.previous_segment().is_some(),
      self.next_segment().is_some(),
      !self.segment_families().is_empty(),
      self.title().is_some(),
      self.muxing_application().is_some(),
      self.writing_application().is_some(),
    ];
    fields.contains(&true) || self.undecoded_texts() > 0
  }

  /// Whether the `diagnostics` of an error, of which the `record` counts those omitted, are those of the details that
  /// it observed. A version that is missing needs one of its own, or the damage of the header, which discovery met
  /// first. Where nothing says that the probe came to the segment, it can have ended in the header, for which one is
  /// enough.
  pub(in crate::details) fn has_its_observed_warnings(&self, diagnostics: &[Diagnostic], record: &LimitRecord) -> bool {
    let least = if self.has_information() { LEAST_MASTER } else { 0 };
    let warnings = Warnings {
      places: Places::of(diagnostics, &self.extent(least)),
      omitted: record.omitted_diagnostics(),
      entries: Entries::default(),
    };
    let first = record.first_reason(&Part::Discovery);
    let is_damaged = first.is_some_and(|first| tells_of_damage(first.reason()));
    let is_cut = warnings.places.as_ref().is_some_and(|places| places.has_a_cut_header);
    let can_be_cut = warnings.places.as_ref().is_some_and(Places::can_lack_the_segment);
    let missing = if is_damaged || is_cut {
      0
    } else {
      self.missing_versions()
    };
    self.are_told(&warnings, missing, 0) || (can_be_cut && self.are_told(&warnings, 0, 1))
  }
}
