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

//! What an error observed of the first segment, ahead of its `Tracks` (consistency check). Its warnings are those of
//! the details, as in a report (`warnings`), and nothing in it comes from behind what ended the probe: neither the
//! tracks nor a quantity, which a probe computes last.
//!
//! **An error has no status that tells of its header.** A version that it lacks was stored with a length that no number
//! has, damaged, or never read, since the probe ended ahead of it. Of the last a warning of the header tells. The
//! review of plan revision 315 read an error without any of them.
//!
//! **What ended the probe** is told by the error itself, by the record of its limits and, unless discovery met
//! something else first, by the first reason of discovery. The review of plan revision 317 read an error that the first
//! of these alone gave away, and that of plan revision 318 one whose own reason hid that its source had failed, and one
//! that told of elements behind the place where it had stopped. That of revision 319 read errors whose details had more
//! than their input had up to there, and one that met another segment behind what had ended its walk.

use super::accounts::came_to_the_end;
use super::constants::LEAST_MASTER;
use super::discovery::{
  comes_ahead_of_another_segment, has_a_full_storage, tells_of_damage, tells_of_further_segments, trails,
};
use super::places::{Extent, Places, Stop};
use super::warnings::{Untold, Warnings};
use crate::Limit;
use crate::completeness::{Part, PartReason, Reason, ReasonKind};
use crate::constants::{BIT_RATE_FIELD, DURATION_FIELD, SIZE_FIELD};
use crate::details::Ending;
use crate::details::MatroskaDetails;
use crate::diagnostics::Diagnostic;

/// Whether the reason is the limit that ends a walk where a warning finds no room, or one of a newer version. Every other
/// limit leaves the warning out and lets the walk go on.
fn can_refuse_a_warning(reason: &Reason) -> bool {
  let is_meant = |limit: &Limit| *limit == Limit::WorkingMemory || limit.is_newer();
  reason.exhausted_limit().is_some_and(is_meant)
}

impl MatroskaDetails {
  /// Whether the details have nothing that a probe reads or computes behind the end of an error.
  fn end_ahead_of_the_tracks(&self) -> bool {
    let quantities = [SIZE_FIELD, DURATION_FIELD, BIT_RATE_FIELD];
    self.tracks().is_empty() && quantities.iter().all(|field| self.exact(field).is_none())
  }

  /// Whether the `diagnostics` of an error are those of the details that it observed until its `ending`, whose record
  /// counts those omitted. A version that is missing needs one of its own, or the damage of the header, which discovery
  /// met first. Where nothing says that the probe came to the segment, it can have ended in the header, for which one
  /// is enough, unless damage ended it, which has another.
  pub(in crate::details) fn has_its_observed_warnings(&self, diagnostics: &[Diagnostic], ending: &Ending<'_>) -> bool {
    let record = ending.record;
    let first = record.first_reason(&Part::Discovery).map(PartReason::reason);
    let hides_a_segment = first.is_some_and(tells_of_further_segments) && !self.has_another_segment(diagnostics);
    // The warning of the last element had no room, so the probe stopped at the start of that one.
    let is_refused =
      !ending.has_failed && record.omitted_diagnostics() > 0 && ending.reason.is_some_and(can_refuse_a_warning);
    let last = is_refused.then(|| self.longest_element());
    let extent = Extent {
      stop: Some(Stop {
        offset: ending.offset,
        has_failed: ending.has_failed,
        last,
      }),
      hidden: if hides_a_segment { LEAST_MASTER } else { 0 },
      // The input ended where it cut the probe short.
      length: ending.has(&ReasonKind::TruncatedInput).then_some(ending.offset),
      ..self.extent(self.information())
    };
    let is_followed = hides_a_segment || self.has_another_segment(diagnostics);
    let mut omitted = record.omitted_diagnostics();
    let warnings = Warnings {
      storage_cut: false,
      places: Places::of(diagnostics, &extent, &[], &mut omitted),
      omitted,
      needs: self.needs(None),
      sizes: Vec::new(),
      tails: None,
      bytes: None,
      trail: trails(diagnostics) && !is_followed,
      has_ended: is_followed,
      times: 0,
    };
    let Some(places) = &warnings.places else {
      return false;
    };
    let is_ended_by_damage = ending.has(&ReasonKind::DamagedStructure);
    let is_cut = places.has_a_cut_header;
    let can_be_cut = places.can_lack_the_segment && !is_ended_by_damage;
    let missing = if first.is_some_and(tells_of_damage) || is_cut {
      0
    } else {
      self.missing_versions()
    };
    let suffice = |versions, others| {
      let untold = Untold { versions, others };
      self.start_of_a_segment(&warnings, untold).is_some()
    };
    let others = u64::from(hides_a_segment && !has_a_full_storage(record));
    self.end_ahead_of_the_tracks()
      && self.read_ahead_of_the_tracks().saturating_sub(last.unwrap_or(0)) <= ending.offset
      && (!is_followed || comes_ahead_of_another_segment(first))
      && (!trails(diagnostics) || came_to_the_end(first.into_iter().chain(ending.causes()), record))
      && !(is_cut && is_ended_by_damage)
      && (suffice(missing, others) || (can_be_cut && suffice(0, 1)))
  }
}
