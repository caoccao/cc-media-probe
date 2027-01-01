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

//! What the warnings of a report that is read, or of an error's observations, can tell of the first segment (consistency
//! check). A probe warns of each value that the specification forbids, of each text that it could not decode, of
//! each quantity beyond the exact range, of an entry that lacks an identity and of what stands where another document
//! would, always at the place of the element. So each such thing has a warning there, or one that was omitted.
//!
//! **An omitted diagnostic stands for one thing alone.** It tells neither its code nor its place, but it is one, as an
//! omitted reason is one reason (`omitted_at_least`). The review of plan revision 314 read reports in which one stood
//! for a forbidden version and for the length of the input, and for a number of 0 and for a missing codec. So what the
//! warnings that are kept leave open is counted together. A length and a version that are missing can have a reason of
//! discovery instead, so they take what the others leave. Which warning can be of what is in `needs`.

use super::constants::{LEAST_MASTER, LONGEST_SIZE, MOST_WORK};
use super::content::largest_size;
use super::discovery::trails;
use super::needs::Needs;
use super::places::{Extent, Places, Stop};
use super::rooms::Search;
use super::timing::Timing;
use crate::MediaReport;
use crate::constants::{BIT_RATE_FIELD, DURATION_FIELD, SIZE_FIELD};
use crate::details::MatroskaDetails;
use crate::utilities::widen;

/// The diagnostics that stand beside the details, and what else of their report bears on them.
pub(super) struct Warnings {
  pub(super) storage_cut: bool,
  /// Where those stand that are kept, or nothing where no input has them there.
  pub(super) places: Option<Places>,
  pub(super) omitted: u64,
  /// What needs one in the first segment.
  pub(super) needs: Needs,
  /// The bytes that these can need.
  pub(super) sizes: Vec<u64>,
  /// Each possible size of a track element together with all later entries.
  pub(super) tails: Option<Vec<u64>>,
  /// The bytes of the first segment's data, where they are known.
  pub(super) bytes: Option<u64>,
  /// Whether nothing but data that start no document stands behind the first segment. They end none of unknown size.
  pub(super) trail: bool,
  /// Whether the probe walked the first segment to its end.
  pub(super) has_ended: bool,
  /// How many of the duration and the bit rate are known to be beyond the exact range.
  pub(super) times: u64,
}

/// What else an input has beside what a report or an error tells, as one account of it says.
#[derive(Clone, Copy, Debug)]
pub(super) struct Untold {
  /// How many versions are missing for their length.
  pub(super) versions: u64,
  /// How many warnings more were omitted, of whatever stands behind the first segment.
  pub(super) others: u64,
}

/// The size field of the first segment.
#[derive(Clone, Copy, Debug)]
pub(super) struct SizeField {
  /// The octets that it has beside the first one.
  more: u64,
  /// The most bytes that it can state, or the largest number where the segment has a size that it does not state.
  pub(super) most: u64,
}

impl SizeField {
  /// One of a segment of unknown size, which the end of the input ends or the next element of the top level.
  pub(super) const UNKNOWN: SizeField = SizeField {
    more: 0,
    most: u64::MAX,
  };

  /// One of so many `octets`, which states the size.
  pub(super) fn of(octets: u32) -> SizeField {
    SizeField {
      more: u64::from(octets.saturating_sub(1)),
      most: largest_size(octets),
    }
  }

  /// Each that states a size.
  pub(super) fn all() -> impl Iterator<Item = SizeField> {
    (1..=LONGEST_SIZE).map(SizeField::of)
  }
}

/// What a report says elsewhere, or an account of it, that bears on where its warnings stand.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Behind {
  pub(super) storage_cut: Option<usize>,
  /// Whether trailing data have an omitted warning.
  pub(super) trails: bool,
  /// Whether another segment stands nowhere in the report.
  pub(super) hides_a_segment: bool,
  /// Where the source failed.
  pub(super) failed_at: Option<u64>,
}

/// A start of the first segment's data that suits the warnings.
#[derive(Clone, Copy, Debug)]
pub(super) struct Start {
  pub(super) place: u64,
  /// The fewest bytes of those data.
  pub(super) bytes: u64,
}

impl MatroskaDetails {
  /// What the details alone tell of where the first segment lies, which has data of `least` bytes or more.
  pub(super) fn extent(&self, least: u64) -> Extent {
    let further = self.further_segments().iter();
    Extent {
      ahead: self.ahead(0),
      least,
      further: further.map(|segment| segment.position().offset()).collect(),
      ..Extent::default()
    }
  }

  /// The warnings of `report`, whose timing this is, with what stands `behind` its first segment. Trailing data take a byte
  /// behind everything else whether or not their warning is there (the review of plan revision 317), and a segment its
  /// header (that of plan revision 319).
  pub(super) fn warnings(
    &self,
    timing: &Timing,
    behind: Behind,
    report: &MediaReport,
  ) -> impl Iterator<Item = Warnings> {
    let has_ended = behind.trails || behind.hides_a_segment || self.has_ended(report);
    let length = self.input_length(report);
    let extent = Extent {
      bytes: timing.size.bytes(),
      // A quantity that the report has in its plain form is none beyond the exact range.
      sizes: u64::from(report.size().is_none()),
      times: timing.most_warnings,
      has_ended,
      hidden: if behind.hides_a_segment { LEAST_MASTER } else { 0 },
      length: length.or(behind.trails.then_some(u64::MAX.saturating_sub(1))),
      stop: behind.failed_at.map(|offset| Stop {
        offset,
        has_failed: true,
        last: None,
      }),
      ..self.extent(self.contents())
    };
    self
      .entries_to_warn_of(report, behind.storage_cut, behind.failed_at)
      .map(move |entries| {
        let needs = self.needs(Some(entries));
        let mut omitted = report.completeness().record().omitted_diagnostics();
        let trail = behind.trails || trails(report.diagnostics());
        Warnings {
          storage_cut: behind.storage_cut.is_some(),
          places: if needs.warnings.impossible {
            None
          } else {
            Places::of(report.diagnostics(), &extent, &needs.warnings.noted, &mut omitted)
          },
          omitted,
          sizes: needs.sizes(),
          tails: extent.bytes.and_then(|_| needs.tails()),
          needs,
          bytes: timing.size.bytes(),
          trail: trail && !behind.hides_a_segment && !self.has_another_segment(report.diagnostics()),
          has_ended,
          times: timing.least_warnings,
        }
      })
  }

  /// Where the first segment's data can start at the least where the `warnings` suffice for everything in the details
  /// that a probe warns of, and for what is `untold`, or nothing where they suffice nowhere, behind that `field` of its
  /// size.
  pub(super) fn first_start(&self, warnings: &Warnings, untold: Untold, field: SizeField) -> Option<Start> {
    let places = warnings.places.as_ref()?;
    // The header stands in the input whether or not a segment does.
    if self.ahead(untold.versions).saturating_sub(LEAST_MASTER) > places.end {
      return None;
    }
    let is_exact = |field: &&str| self.exact(field).is_some();
    let quantities = |fields: &[&str]| widen(fields.iter().filter(|field| is_exact(field)).count());
    // The duration and the bit rate have theirs at one place, the start of the segment's data.
    let of_the_times = quantities(&[DURATION_FIELD, BIT_RATE_FIELD]).max(warnings.times);
    let needed = [
      quantities(&[SIZE_FIELD]).saturating_sub(places.sizes),
      of_the_times.saturating_sub(places.times),
      untold.others,
    ];
    let omitted = needed.into_iter().try_fold(warnings.omitted, u64::checked_sub)?;
    let mut forbidden: Vec<u64> = self.forbidden_versions().collect();
    forbidden.sort_unstable();
    let search = Search {
      starts: (0, u64::MAX),
      more: field.more,
      header: self.header(untold.versions),
      forbidden: &forbidden,
      missing: untold.versions,
      sizes: &warnings.sizes,
      tails: warnings.tails.as_deref(),
      work: places.count().saturating_add(warnings.needs.work()),
    };
    let mut work = MOST_WORK;
    let mut notes = None;
    places.layouts(search).find_map(|layout| {
      let omitted = omitted.checked_sub(layout.versions)?;
      let rooms = places.rooms(layout)?;
      let minimum = warnings.needs.note_minimum(&rooms, &mut notes, &mut work)?;
      let mut held = warnings.needs.met_by(&rooms, omitted, &mut work)?;
      held.whole = held.whole.max(minimum);
      held.read = held.read.max(minimum);
      let place = layout.start;
      let bytes = held.whole.max(places.reached.saturating_sub(place));
      let suffices = bytes <= warnings.bytes.unwrap_or(field.most) && places.hold(place, held);
      suffices.then_some(Start { place, bytes })
    })
  }

  /// That behind a field that states a size, where nothing else can end the segment, or behind any.
  pub(super) fn start_of_a_segment(&self, warnings: &Warnings, untold: Untold) -> Option<Start> {
    if warnings.trail {
      SizeField::all().find_map(|field| self.first_start(warnings, untold, field))
    } else {
      self.first_start(warnings, untold, SizeField::UNKNOWN)
    }
  }

  /// How many versions of the document type the details lack.
  pub(super) fn missing_versions(&self) -> u64 {
    let versions = [self.document_type_version(), self.document_type_read_version()];
    widen(versions.into_iter().filter(Option::is_none).count())
  }
}
