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

//! The accounts that a report which is read can give of its input (consistency check). Some of what it says leaves
//! open what happened: where the data of the first segment start, why the length of the input is missing, what hid a
//! version of the document type, and what an omitted diagnostic was of. Each of these bears on others. So the check
//! looks for one account that suits the whole report, and asks for the reasons that this one needs.
//!
//! The review of plan revision 316 read reports whose rules each had an account of their own: a segment that its
//! warnings placed so that the input cut it, without that reason, and an omitted diagnostic for the data behind a
//! segment whose end the walk never reached. That of revision 319 read a segment whose size no field could state, which
//! only an element behind it can end, beside data that start none.

use super::content::size_octets;
use super::discovery::{
  has_a_full_storage, is_beyond_the_exact_range, missed_the_end, open_reasons, tells_of_further_segments, trails,
};
use super::rates::warns_of_a_missing_rate;
use super::report::{keeps_a_part_unread, leaves_a_part_unread};
use super::timing::Timing;
use super::warnings::{Behind, SizeField, Start, Untold, Warnings};
use crate::MediaReport;
use crate::completeness::{LimitRecord, Part, Reason, ReasonKind, Stated, omitted_at_least, stores};
use crate::details::MatroskaDetails;

/// What became of the length of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Length {
  /// The report has it.
  Given,
  /// Data that start no document count as the end (plan Phase 5, task 4).
  Trailing,
  /// It is beyond the exact range, and the storage refused the value that holds it.
  Refused,
  /// The probe did not come to the end.
  Unobserved,
}

/// One way in which an input can have given a report.
#[derive(Clone, Copy, Debug)]
pub(super) struct Account {
  /// The stream whose storage limit ended discovery, if any.
  pub(super) storage_cut: Option<usize>,
  /// Discovery reasons required by the chosen interpretation of uncertain entries.
  pub(super) entry_reasons: usize,
  /// Stream reasons that can also explain a storage limit's first stop.
  pub(super) missing_streams: usize,
  pub(super) length: Length,
  /// Whether damage hid the versions of the document type that the report lacks, rather than lengths of theirs that no
  /// number has, of each of which a warning tells.
  pub(super) has_a_damaged_header: bool,
  /// Whether the first segment declares more bytes than the input has.
  pub(super) is_cut: bool,
  /// Whether another segment follows it that stands nowhere in the report.
  pub(super) hides_a_segment: bool,
}

/// Whether the reason of discovery is one of a walk that did not come to the end of the input or to data that count as
/// it.
pub(super) fn ends_ahead_of_the_end(reason: &Reason) -> bool {
  reason.kind() != &ReasonKind::FurtherSegmentsNotExamined && keeps_a_part_unread(reason)
}

/// Whether a walk whose discovery has these `reasons` without a stream, and whose limits the `record` tells, can have
/// come to data behind the first segment that start no document: nothing is read behind them, so nothing ended it
/// before.
pub(super) fn came_to_the_end<'report>(
  mut reasons: impl Iterator<Item = &'report Reason>,
  record: &LimitRecord,
) -> bool {
  let mut stops = record.stops().filter(|(_, part)| **part == Part::Discovery);
  !reasons.any(ends_ahead_of_the_end) && !stops.any(|(limit, _)| leaves_a_part_unread(limit))
}

fn has_trailing_data(report: &MediaReport) -> bool {
  trails(report.diagnostics())
}

impl MatroskaDetails {
  /// What can have become of the length, each with how many omitted diagnostics tell of it.
  fn lengths(&self, report: &MediaReport) -> Vec<(Length, u64)> {
    let has_trailing_data = has_trailing_data(report);
    let record = report.completeness().record();
    if has_trailing_data && !came_to_the_end(open_reasons(report), record) {
      return Vec::new();
    }
    let missed = missed_the_end(report);
    if self.input_length(report).is_some() || is_beyond_the_exact_range(report) || has_trailing_data {
      let own = if self.input_length(report).is_some() {
        Length::Given
      } else if is_beyond_the_exact_range(report) {
        Length::Refused
      } else {
        Length::Trailing
      };
      return if missed { Vec::new() } else { vec![(own, 0)] };
    }
    let mut lengths = vec![(Length::Unobserved, 0)];
    if !missed {
      lengths.push((Length::Refused, 1));
      lengths.extend(came_to_the_end(open_reasons(report), record).then_some((Length::Trailing, 1)));
    }
    lengths
  }

  /// Whether the input cut the first segment, beside the `warnings` and what is `untold`, or nothing where no segment has
  /// what the report says of its size: the bytes that give its bit rate, or a warning of a rate that stands nowhere and
  /// that some size has to give.
  ///
  /// A segment states its size in a field ahead of its data, which has the more octets the larger the size is. One that
  /// states none has the size that the walk found at its end.
  fn is_cut_beside(&self, warnings: &Warnings, untold: Untold, timing: &Timing, report: &MediaReport) -> Option<bool> {
    let end = warnings.places.as_ref()?.end;
    // The next element of the top level ends a segment of unknown size, or the input does.
    let can_have_ended = !warnings.storage_cut && self.ends_in_the_segment(report).next().is_none() && !warnings.trail;
    let unknown = can_have_ended.then_some(SizeField::UNKNOWN);
    if let Some(bytes) = timing.size.bytes() {
      let ends_at = |field: SizeField| self.first_start(warnings, untold, field)?.place.checked_add(bytes);
      if unknown.and_then(ends_at).is_some_and(|own| own <= end) {
        return Some(false);
      }
      let is_cut = ends_at(SizeField::of(size_octets(bytes)?))? > end;
      return (!is_cut || !warnings.has_ended).then_some(is_cut);
    }
    let Some(time) = timing.time.filter(|_| warns_of_a_missing_rate(timing, report)) else {
      return self.start_of_a_segment(warnings, untold).map(|_| false);
    };
    let fields: Vec<SizeField> = unknown.into_iter().chain(SizeField::all()).collect();
    let with_a_start = |field: &SizeField| Some((self.first_start(warnings, untold, *field)?, field.most));
    let fields: Vec<(Start, u64)> = fields.iter().filter_map(with_a_start).collect();
    let is_there = |(start, most): &(Start, u64)| {
      let room = end.saturating_sub(start.place);
      time.has_a_rate_beyond(start.bytes, room.min(*most))
    };
    let is_cut = |(start, most): &(Start, u64)| {
      let beyond = end.saturating_sub(start.place).saturating_add(1);
      let most = u64::MAX.saturating_sub(start.place).min(*most);
      time.has_a_rate_beyond(start.bytes.max(beyond), most)
    };
    if fields.iter().any(is_there) {
      return Some(false);
    }
    let mut stated = fields.iter().filter(|(_, most)| *most < u64::MAX);
    (!warnings.has_ended && stated.any(is_cut)).then_some(true)
  }

  /// Whether another segment stands behind the first one that nothing in the report has a place of: always where its
  /// reason is there, and else perhaps where that can have been omitted and trailing data follow, which end no segment
  /// (the review of plan revision 320).
  fn hidden_segments(&self, trails: bool, report: &MediaReport) -> &'static [bool] {
    let has_another = self.has_another_segment(report.diagnostics());
    let can_be_untold =
      report.completeness().record().omitted_reasons() > 0 || open_reasons(report).any(Reason::is_of_a_newer_kind);
    if has_another {
      &[false]
    } else if open_reasons(report).any(tells_of_further_segments) {
      &[true]
    } else if trails && can_be_untold {
      &[false, true]
    } else {
      &[false]
    }
  }

  /// Find the fewest additional reasons that let the inventory fit. A
  /// larger allowance preserves each cheaper interpretation. Search by
  /// halves because the reason count can exceed the entry choice bound.
  fn least_reasons(
    &self,
    warnings: &mut Warnings,
    untold: Untold,
    timing: &Timing,
    report: &MediaReport,
    require_complete: bool,
  ) -> Option<(usize, bool)> {
    let mut lower = 0_usize;
    let mut upper = warnings.needs.possible_reasons().checked_add(1)?;
    let mut found = None;
    while lower < upper {
      let count = lower.midpoint(upper);
      warnings.needs.entry_reasons = count;
      match self.is_cut_beside(warnings, untold, timing, report) {
        Some(is_cut) if !require_complete || !is_cut => {
          found = Some((count, is_cut));
          upper = count;
        }
        _ => lower = count.saturating_add(1),
      }
    }
    found
  }

  /// Every account that the warnings of `report`, whose timing this is, and its other parts leave open, where its source
  /// `failed_at` that offset, if it did.
  fn accounts(&self, timing: &Timing, report: &MediaReport, failed_at: Option<u64>) -> Vec<Account> {
    let missing = self.missing_versions();
    let versions = [(missing, false), (0, true)];
    let versions = versions
      .into_iter()
      .filter(|(_, is_damaged)| !is_damaged || missing > 0);
    let versions: Vec<(u64, bool)> = versions.collect();
    let is_stored = !has_a_full_storage(report.completeness().record());
    let mut accounts = Vec::new();
    for (length, others) in self.lengths(report) {
      let trails = length == Length::Trailing && others > 0;
      for hides_a_segment in self.hidden_segments(trails || has_trailing_data(report), report) {
        let interruption = self.possible_storage_cut(report);
        for storage_cut in std::iter::once(None).chain(interruption.map(Some)) {
          if storage_cut.is_some() && (*hides_a_segment || length == Length::Trailing) {
            continue;
          }
          let behind = Behind {
            storage_cut,
            trails,
            hides_a_segment: *hides_a_segment,
            failed_at,
          };
          for mut warnings in self.warnings(timing, behind, report) {
            // The storage alone keeps one from the details instead.
            let others = others.saturating_add(u64::from(*hides_a_segment && is_stored));
            for (versions, has_a_damaged_header) in &versions {
              let untold = Untold {
                versions: *versions,
                others,
              };
              // A conditional note loss may explain a storage stop that
              // otherwise has no reason. Try each possible overlap. The
              // account pays for each reserved stream even if unused.
              let stops = report
                .completeness()
                .record()
                .stops()
                .filter(|(limit, part)| **part == Part::Discovery && stores(limit))
                .count();
              let maximum = if warnings.needs.warnings.could_omit {
                stops
                  .saturating_sub(warnings.needs.warnings.missing_streams)
                  .min(warnings.needs.payloads.len())
              } else {
                0
              };
              for shared in 0..=maximum {
                warnings.needs.shared = shared;
                // A complete input can save a truncation reason even if its
                // entries need more reasons than the cheapest interpretation.
                for complete in [false, true] {
                  let Some((entry_reasons, is_cut)) =
                    self.least_reasons(&mut warnings, untold, timing, report, complete)
                  else {
                    break;
                  };
                  accounts.push(Account {
                    storage_cut,
                    entry_reasons: entry_reasons.saturating_add(warnings.needs.warnings.missing_reasons),
                    missing_streams: warnings.needs.warnings.missing_streams.saturating_add(shared),
                    length,
                    has_a_damaged_header: *has_a_damaged_header,
                    is_cut,
                    hides_a_segment: *hides_a_segment,
                  });
                  if !is_cut {
                    break;
                  }
                }
              }
            }
          }
        }
      }
    }
    accounts.retain(|account| {
      let account = *account;
      self.can_have(&timing.size, account, report)
        && self.can_meet_another_segment(account, report)
        && self.has_its_media_type(account, report)
        && self.can_lack_what_it_lacks(timing, account, report)
    });
    accounts
  }

  /// Whether the source of the `report` can have failed at `offset`: an account of it holds up to there (the reviews of
  /// plan revisions 319 and 320).
  pub(in crate::details) fn failed_at(&self, offset: u64, report: &MediaReport) -> bool {
    let timing = self.timing(report);
    timing.is_some_and(|timing| {
      self
        .accounts(&timing, report, Some(offset))
        .into_iter()
        .any(|account| self.reason_count(&timing, account, report) <= report.completeness().record().omitted_reasons())
    })
  }

  /// The account of `report` that needs the fewest reasons which it omitted, or nothing where no input gives it.
  pub(super) fn account(&self, timing: &Timing, report: &MediaReport) -> Option<Account> {
    let accounts = self.accounts(timing, report, None);
    accounts
      .into_iter()
      .min_by_key(|account| self.reason_count(timing, *account, report))
  }

  fn reason_count(&self, timing: &Timing, account: Account, report: &MediaReport) -> u64 {
    let stated = Stated {
      reasons: self.untold_by(account, report),
      lacking: self.lacks(timing, account, report),
      ..Stated::default()
    };
    omitted_at_least(report.completeness(), &stated)
  }
}
