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

//! `Shortfalls`, what a walk records of the parts that it finds as it goes (plan section 8.3; `api.md` section
//! 5.3): each reason that a part fell short, in the order recorded, with whether the report's list keeps it; the
//! limits that stopped a part, each with the first part that it stopped; whether the walk reached its format's stream
//! inventory; and the declarations and references that it counted and did not keep (plan section 7.5).
//!
//! A cause is recorded against a part once, when it first strikes that part, whatever detail its reason carries, so the
//! reasons are at most each part's causes, whatever the input. Each stream's reason is a cause of its own, so the
//! reasons of streams beyond the first of each cause are stored apart, charged to the working memory
//! (`StreamReasons`), as the review of plan Phase 3, task 14, asked, before the stream inventory as past it, as the
//! maintainer's approval of plan revision 114 asked; the record of a walk that stops before the inventory names no
//! stream, as the maintainer chose at the third review of that task. A reason after the stream inventory is charged to
//! the retained data for the report's list, at its entry and its detail, or counted as omitted where the list cannot
//! hold it. One before the inventory waits uncharged until the
//! walk reaches the inventory, which charges it so; a walk that ends before the inventory ends the probe with an error
//! whose record keeps each part's first reason alone, a fixed size without the detail (`docs/design/limits.md` section
//! 3), so its reasons are never charged. The cause that ended the walk is kept apart from the reasons, since a reason
//! that the walk went on after can come before it. The review of plan Phase 3, task 13, asked for each of these. A
//! reason that the list cannot keep marks the limit that refused it exhausted as the omission becomes final, the
//! retained data or the working memory, so that every record of the walk counts it beside that limit, as the third
//! review of that task asked.
//!
//! What the recorder compares and keeps of a reason, its cause, holds no detail, and a detail's text is held only
//! where a counter pays for it, as the second review of that task asked, which read a text of 256 KiB recorded against
//! three parts and held three times beside no charge: the retained data pays for the text of a reason that the
//! report's list keeps, and the working memory for one that waits for the inventory, which hands it over then, as the
//! walk's own storage hands over what the report keeps (plan section 7.5, "Changing owner"). A reason that the list
//! cannot keep holds no text, and neither does one of a walk that ended before the inventory, whose end frees each
//! text that waits, since its error keeps no list, as the third review of that task asked, which read the texts of a
//! stop leave a diagnostic of its error out of the working memory.
//!
//! A reason strikes a part that the walk finds, that the caller asked for, and that a limit that the reason names
//! can stop (`Limit::can_stop`), never the diagnostics limit's. One that strikes none of its parts records nothing
//! and ends nothing, so the cause that ended a walk always stands against a part, as the third review asked too.
//!
//! The text of a reason that waits is optional memory (plan section 7.5, "Optional memory gives way"), as the fourth
//! review of that task asked: one that does not fit takes back the sources' optional blocks first, which cost only
//! reads, as a buffer that the walk requires does, so that a larger cache never keeps less; and a buffer that the
//! walk requires and that does not fit once the sources gave back theirs takes back the texts that wait, the one
//! recorded last first (the recorder's `Room`). A text left out so marks the working memory exhausted, without a
//! part that it stopped, as a path that the retained data cannot hold marks the retained data.

use super::charging::{free_waiting, held, listed, settle, unlist};
use super::stream_reasons::StreamReasons;
use crate::Limit;
use crate::completeness::constants::PART_ORDER;
use crate::completeness::{Part, PartReason, Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory, Room};
use crate::prober::Requests;
use crate::source::SourceIdentifier;
use crate::utilities::widen;

/// A reason that a part fell short, with its detail's text where a counter pays for it, and whether the report's
/// list of reasons keeps it, which the retained data decides; the record keeps each part's first reason whatever the
/// list keeps (plan section 7.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordedReason {
  /// The part that fell short, why, without the detail, and the source that failed where a source failure is why.
  pub(crate) reason: PartReason,
  /// The text of the reason's detail: charged to the retained data where the list keeps the reason, or to the
  /// working memory while it waits for the inventory, and none where the list does not keep it or a limit could not
  /// hold the text.
  pub(crate) detail: Option<String>,
  /// Whether the report's list of reasons keeps it.
  pub(crate) listing: Listing,
}

/// Whether the report's list of reasons keeps a reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Listing {
  /// The list keeps it, charged to the retained data.
  Kept,
  /// The list cannot hold it, so the record counts it among the omitted reasons.
  Omitted,
  /// No list exists yet: the reason came before the stream inventory. A walk that reaches the inventory charges it
  /// then, as the review of plan Phase 3, task 13, asked, which read a reason recorded before the inventory left out
  /// of the report that the walk went on to build, beside its first reason and no reason counted. A walk that ends
  /// before the inventory ends the probe with an error whose record keeps only each part's first reason, a fixed
  /// size, so the reason is neither charged nor counted, as the review of task 7 asked, and charged at no point, as
  /// the second review of task 9 found a reason charged for a report that the probe never returns, which left the
  /// error's diagnostic out under a larger retained data. Its detail's text waits in the working memory until the
  /// walk reaches the inventory or ends.
  Pending,
}

/// What a walk records of the parts that it finds.
#[derive(Debug)]
pub(crate) struct Shortfalls {
  /// The parts that the walk finds, in the order of the parts: a walk that leaves bytes unread falls short in each.
  parts: &'static [Part],
  /// The sections that the caller asked for: a section that was not requested lacks nothing.
  requests: Requests,
  /// Each reason that a part fell short, in the order recorded, but for the reasons of streams beyond the first of
  /// each cause.
  reasons: Vec<RecordedReason>,
  /// The reasons of streams beyond the first of each cause, before the stream inventory and past it, each with its
  /// place among `reasons`.
  in_streams: StreamReasons,
  /// Each limit that stopped a part, with the first part that it stopped.
  stopped: Vec<(Limit, Part)>,
  /// Whether the walk reached its format's stream inventory (plan section 8.3).
  reached_inventory: bool,
  /// The cause that ended the walk, where one did, without its detail: the first that `stop` or `fail_source`
  /// recorded against a part, which an error keeps at a fixed size (plan section 7.5).
  ended_by: Option<Reason>,
  /// The declarations beyond the stream limit, the retained data or the working memory, counted and not kept.
  omitted_declarations: u64,
  /// The external references beyond the retained data or the working memory, counted and not kept.
  omitted_references: u64,
}

impl Shortfalls {
  /// The record of a walk that finds `parts`, in the order of the parts, under the sections of `requests`, with
  /// nothing recorded yet.
  pub(crate) fn new(parts: &'static [Part], requests: Requests) -> Shortfalls {
    Shortfalls {
      parts,
      requests,
      reasons: Vec::new(),
      in_streams: StreamReasons::default(),
      stopped: Vec::new(),
      reached_inventory: false,
      ended_by: None,
      omitted_declarations: 0,
      omitted_references: 0,
    }
  }

  /// The sections that the caller asked for.
  pub(crate) fn requests(&self) -> Requests {
    self.requests
  }

  /// Whether the walk reached its format's stream inventory.
  pub(crate) fn reached_inventory(&self) -> bool {
    self.reached_inventory
  }

  /// Records that the walk reached its format's stream inventory: a reason from now on belongs to a report, and so
  /// does each recorded before, those of streams stored apart among them, which the report's list keeps within the
  /// retained data, in the order recorded, as `settle` says; one of a stream that the working memory could not store
  /// is counted, and the segments that the reasons of streams that the list omits leave empty are released, as the
  /// review of plan revision 115 asked. Only the first call finds a reason waiting, so a walk that says so at every
  /// element scans the reasons once, as the second review of plan Phase 3, task 13, asked.
  pub(crate) fn reach_inventory(&mut self, budget: &mut Budget) {
    if self.reached_inventory {
      return;
    }
    self.reached_inventory = true;
    self.in_order(|recorded| settle(budget, recorded));
    self.in_streams.reach_inventory(budget);
  }

  /// Records that `parts` fell short for `reason`, which names no source, as `record_reason` says: before the stream
  /// inventory, its detail's text waits in the working memory, where `room`, the walk's sources, gives back its
  /// optional blocks before a text that does not fit is left out.
  pub(crate) fn fall_short(&mut self, budget: &mut Budget, room: &mut dyn Room, parts: &[Part], reason: &Reason) {
    self.record_reason(budget, room, parts, reason, (None, None));
  }

  /// Records that `part` of the report's stream at `stream` fell short for `reason`, of `source` where a source
  /// failed, as `record_reason` says: a stream's headers, whose header state keeps its own reason, which the report's
  /// list keeps with the stream (`api.md` sections 5.3 and 5.4). Each stream's reason is a cause of its own. The toy
  /// walk records the end of each stream's header search so, and, without the `zlib` feature, a header that its
  /// compressed packets leave unread (plan Phase 3, tasks 14 and 16). A caller records a stream's reason once, as its
  /// header state takes it, as the maintainer chose at the second review of task 14, since one that was not stored is
  /// no longer known.
  pub(crate) fn fall_short_in_stream(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    part: Part,
    stream: usize,
    reason: &Reason,
    source: Option<SourceIdentifier>,
  ) {
    self.record_reason(budget, room, &[part], reason, (Some(stream), source));
  }

  /// The cause that ended the walk, where one did, without its detail: the first that `stop` or `fail_source`
  /// recorded against a part.
  pub(crate) fn ended_by(&self) -> Option<&Reason> {
    self.ended_by.as_ref()
  }

  /// Records that `parts` fell short for `reason`, which names no source and ended the walk, as `end` says.
  pub(crate) fn stop(&mut self, budget: &mut Budget, parts: &[Part], reason: &Reason) {
    self.end(budget, parts, reason, None);
  }

  /// Records that `source` failed with an I/O error, which ends the probe: `parts`, those that the failure cut short,
  /// fall short with the reason `SourceFailed`, which names the source (R19; `api.md` section 5.5), and the failure
  /// ends the walk, as `end` says. A part that the walk completed before keeps its status, as the review of plan
  /// Phase 3, task 13, asked, which read every part of a walk fall short for a failure.
  pub(crate) fn fail_source(&mut self, budget: &mut Budget, parts: &[Part], source: SourceIdentifier) {
    let failed = Reason::of_kind(ReasonKind::SourceFailed);
    self.end(budget, parts, &failed, Some(source));
  }

  /// Records that `parts` fell short for `reason`, of `source` where it names one, which ended the walk, where it
  /// strikes one of them (`affected`), as `record_reason` does: its cause, without its detail, is the cause that
  /// ended the walk, unless an earlier one was, and a walk that ends before the stream inventory frees each text that
  /// waits for it and holds none of this reason's, since its error keeps no list. A reason that strikes none of
  /// `parts` records nothing and ends nothing, so the cause that ended a walk stands against a part. The third review
  /// of plan Phase 3, task 13, read a stop that held a text of 900 bytes for each of three parts leave the diagnostic
  /// of its error out of a working memory of 3,000 bytes, and a stop of the stream limit against the companions end a
  /// walk with a cause that its record paired with no part, which reading refuses.
  fn end(&mut self, budget: &mut Budget, parts: &[Part], reason: &Reason, source: Option<SourceIdentifier>) {
    if self.affected(parts, reason).next().is_none() {
      return;
    }
    if self.ended_by.is_none() {
      self.ended_by = Some(reason.without_detail());
    }
    if !self.reached_inventory {
      self.release(budget);
    }
    self.record_reason(budget, &mut NoOptionalMemory, parts, reason, (None, source));
  }

  /// The parts among `parts` that `reason` strikes, in the order of the parts: each that the walk finds, that the
  /// caller asked for, and that a limit that `reason` names can stop (`Limit::can_stop`).
  fn affected<'call>(
    &self,
    parts: &'call [Part],
    reason: &'call Reason,
  ) -> impl Iterator<Item = &'static Part> + use<'call> {
    let (walked, requests) = (self.parts, self.requests);
    walked
      .iter()
      .filter(move |part| parts.contains(part) && requests.asks_for(part) && reason.can_stop(part))
  }

  /// Records that `parts` fell short for `reason`, of the stream and the source that `place` names where it names
  /// them, in the order of the parts, against each that it strikes (`affected`) and that the same cause has not struck
  /// before, whatever the details. A stream's reason whose cause already struck the part for another stream is stored
  /// apart (`StreamReasons`), within the working memory that `room` makes, and never compared with those stored,
  /// since its caller records it once, as the third review of plan Phase 3, task 14, asked, so the recorder's own list
  /// stays at each part's causes; before the stream inventory as past it, as the maintainer's approval of plan
  /// revision 114 asked, but once a walk ended before the inventory, whose error keeps no list. A limit that
  /// `reason` names is paired with the first of those parts in the order of the parts, where it has stopped no part
  /// before, and marked exhausted, so a limit that interrupted detection names detection, which comes first. The
  /// report's list keeps a reason within the retained data, at its entry and its detail; one that it cannot hold is
  /// counted, with the limit that refused it marked exhausted, and the record keeps each part's first reason all the
  /// same. A reason before the stream inventory waits uncharged, as `Listing::Pending` says, with its text in the
  /// working memory until the walk ends, where it fits once `room` gave back what it can (`held`). The review of
  /// plan Phase 3, task 13, read a limit paired with a part that the walk never examined, which reading refuses, and
  /// one cause recorded twice for two details; its second review read a limit paired with discovery where an event
  /// named it before detection, and the stream limit recorded against the companions, which reading refuses too
  /// (`Limit::can_stop`); its third read the diagnostics limit recorded against discovery, which reading refuses as
  /// well.
  fn record_reason(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    parts: &[Part],
    reason: &Reason,
    place: (Option<usize>, Option<SourceIdentifier>),
  ) {
    let cause = reason.without_detail();
    let waiting = reason.detail().filter(|_| self.ended_by.is_none());
    let (stream, source) = place;
    for part in self.affected(parts, reason) {
      let recorded = PartReason::at_source(part.clone(), cause.clone(), source).in_stream(stream);
      let another_stream =
        |known: &RecordedReason| known.reason.stream().is_some() && known.reason.clone().in_stream(stream) == recorded;
      if self.reasons.iter().any(|known| known.reason == recorded) {
        continue;
      }
      if stream.is_some() && self.reasons.iter().any(another_stream) {
        if self.reached_inventory || self.ended_by.is_none() {
          let (place, reached) = (self.reasons.len(), self.reached_inventory);
          self
            .in_streams
            .record(budget, room, place, recorded, reason.detail(), reached);
        }
        continue;
      }
      let (listing, detail) = if self.reached_inventory {
        listed(budget, reason.detail())
      } else {
        held(budget, room, waiting)
      };
      self.reasons.push(RecordedReason {
        reason: recorded,
        detail,
        listing,
      });
    }
    if let (Some(limit), Some(first)) = (reason.named_limit(), self.affected(parts, reason).next())
      && !self.stopped.iter().any(|(stopped, _)| stopped == limit)
    {
      budget.exhaust(limit);
      self.stopped.push((limit.clone(), first.clone()));
    }
  }

  /// The first reason recorded against `part`, without its detail.
  pub(crate) fn first_reason(&self, part: &Part) -> Option<&PartReason> {
    self
      .reasons
      .iter()
      .map(|recorded| &recorded.reason)
      .find(|reason| reason.part() == part)
  }

  /// The first reason of each part that fell short, in the order of the parts.
  pub(crate) fn first_reasons(&self) -> impl Iterator<Item = &PartReason> {
    PART_ORDER.iter().filter_map(|part| self.first_reason(part))
  }

  /// Each reason in the order recorded, with whether the report's list keeps it, but for the reasons of streams
  /// stored apart, which the tests read.
  #[cfg(test)]
  pub(crate) fn reasons(&self) -> &[RecordedReason] {
    &self.reasons
  }

  /// The reasons that the report's list keeps, those of streams stored apart among them.
  pub(crate) fn kept(&self) -> usize {
    let kept = self.reasons.iter().filter(|recorded| recorded.listing == Listing::Kept);
    kept.count().saturating_add(self.in_streams.kept())
  }

  /// Moves each reason that the report's list keeps into `list`, in the order recorded, with its text, whose
  /// allocation and charge the list takes over rather than a copy, as the second review of plan Phase 3, task 13,
  /// asked, which read a list that copied each text that the recorder still held (plan section 7.5, "Changing
  /// owner"). A report's list is built once, at the end of the walk.
  pub(crate) fn hand_over(&mut self, list: &mut Vec<PartReason>) {
    self.in_order(|recorded| keep(list, recorded));
  }

  /// Visits each reason in the order recorded, those of streams stored apart at their places.
  fn in_order(&mut self, mut visit: impl FnMut(&mut RecordedReason)) {
    let mut in_streams = self.in_streams.iter_mut().peekable();
    for (index, recorded) in self.reasons.iter_mut().enumerate() {
      while let Some(placed) = in_streams.next_if(|placed| placed.place == index) {
        visit(&mut placed.recorded);
      }
      visit(recorded);
    }
    for placed in in_streams {
      visit(&mut placed.recorded);
    }
  }

  /// Each limit that stopped a part, with the first part that it stopped, in the order in which each first stopped
  /// one.
  pub(crate) fn stopped(&self) -> &[(Limit, Part)] {
    &self.stopped
  }

  /// The reasons that the report's list does not keep, those of streams that were not stored or were forgotten
  /// among them.
  pub(crate) fn omitted_reasons(&self) -> u64 {
    let omitted = self
      .reasons
      .iter()
      .filter(|recorded| recorded.listing == Listing::Omitted)
      .count();
    widen(omitted).saturating_add(self.in_streams.omitted())
  }

  /// Gives up the report's list of reasons, which `limit` kept from being reserved: each reason that it kept is
  /// counted among the omitted ones, which the record then counts, and its charge returned with its text, and the
  /// limit is marked exhausted.
  pub(crate) fn omit_reasons(&mut self, budget: &mut Budget, limit: &Limit) {
    for recorded in &mut self.reasons {
      unlist(budget, recorded.listing, &mut recorded.detail);
      if recorded.listing == Listing::Kept {
        recorded.listing = Listing::Omitted;
      }
    }
    self.in_streams.omit(budget);
    budget.exhaust(limit);
  }

  /// Forgets every reason that names a stream, as a report whose list of streams the retained data or the working
  /// memory could not keep does, so that no reason names a stream that the report lacks (`api.md` section 6.2, "What
  /// a report names exists in it"): each one's place in the report's list is given up, its charge returned with its
  /// text, and each is counted among the omitted reasons, beside the limit that refused the list, as the maintainer
  /// chose at the review of plan Phase 3, task 14, which read a report that the strict reader refused for a reason of
  /// the stream 0 of a report of no streams. A limit that one of them paired with a part stands, after them, against
  /// the part of the first reason that names it, or against none, as a limit that stopped no part does. A report is
  /// built past the inventory, where no reason waits with a text.
  pub(crate) fn forget_streams(&mut self, budget: &mut Budget) {
    self.in_streams.forget(budget);
    let mut forgotten = 0_u64;
    self.reasons.retain_mut(|recorded| {
      if recorded.reason.stream().is_none() {
        return true;
      }
      unlist(budget, recorded.listing, &mut recorded.detail);
      forgotten = forgotten.saturating_add(1);
      false
    });
    self.in_streams.count_forgotten(forgotten);
    let reasons = &self.reasons;
    self.stopped.retain_mut(|(limit, part)| {
      let first = reasons
        .iter()
        .find(|recorded| recorded.reason.reason().named_limit() == Some(&*limit));
      first.map(|first| *part = first.reason.part().clone()).is_some()
    });
  }

  /// Frees the text of each reason that waits for the stream inventory, with its working memory, as a walk that ends
  /// before the inventory does with its storage: its error keeps no list (plan section 7.5). The reasons of streams
  /// stored apart are released too, once a report's list took what it keeps, and those omitted stay counted.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    for recorded in &mut self.reasons {
      free_waiting(budget, recorded);
    }
    self.in_streams.release(budget);
  }

  /// Why the walk stopped before the stream inventory, if it did: the cause that ended it, which `stop` or
  /// `fail_source` recorded against a part, rather than the first reason recorded, as the review of plan Phase 3,
  /// task 13, found that a reason that the walk went on after would take the place of the stop. It holds no detail,
  /// as the reason of
  /// an error is fixed-size (plan section 7.5), where the second review of that task read an error of a walk stopped
  /// before the inventory carry a text of 256 KiB beside no charge.
  pub(crate) fn stopped_before_inventory(&self) -> Option<&Reason> {
    self.ended_by.as_ref().filter(|_| !self.reached_inventory)
  }

  /// Counts `count` declarations that the walk saw and did not keep.
  pub(crate) fn omit_declarations(&mut self, count: u64) {
    self.omitted_declarations = self.omitted_declarations.saturating_add(count);
  }

  /// Counts `count` external references that the walk found and did not keep.
  pub(crate) fn omit_references(&mut self, count: u64) {
    self.omitted_references = self.omitted_references.saturating_add(count);
  }

  /// The declarations counted and not kept.
  pub(crate) fn omitted_declarations(&self) -> u64 {
    self.omitted_declarations
  }

  /// The external references counted and not kept.
  pub(crate) fn omitted_references(&self) -> u64 {
    self.omitted_references
  }
}

/// The texts of the reasons that wait for the stream inventory, those of streams stored apart among them, which a
/// buffer that the walk requires takes back once the sources gave back their optional blocks (`Rooms`), one at each
/// call, the one recorded last first, so that the fewest details are left out and the earliest causes keep theirs, as
/// the fourth review of plan Phase 3, task 13,
/// asked, which read a text of 900 bytes recorded against three parts leave a diagnostic out of a working memory of
/// 3,000 bytes and end the walk with the working memory named, where a reason without a text went on. The reason
/// waits without its text, and the working memory is marked exhausted, without a part that it stopped, as where the
/// text did not fit (`held`).
impl Room for Shortfalls {
  fn make_room(&mut self, budget: &mut Budget) -> bool {
    let own = self
      .reasons
      .iter()
      .rposition(|recorded| recorded.listing == Listing::Pending && recorded.detail.is_some());
    let waiting = self.in_streams.take_text(own).or_else(|| {
      let recorded = own.and_then(|index| self.reasons.get_mut(index));
      recorded.and_then(|recorded| recorded.detail.take())
    });
    let Some(text) = waiting else {
      return false;
    };
    budget.free(text);
    budget.exhaust(&Limit::WorkingMemory);
    true
  }
}

/// Moves `recorded` into `list` where the report's list keeps it, with its text, whose allocation and charge the list
/// takes over rather than a copy.
fn keep(list: &mut Vec<PartReason>, recorded: &mut RecordedReason) {
  if recorded.listing == Listing::Kept {
    list.push(recorded.reason.clone().detailed(recorded.detail.take()));
  }
}
