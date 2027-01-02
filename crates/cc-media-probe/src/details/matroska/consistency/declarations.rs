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

//! What a report that is read says of a `TrackEntry` that the probe did not read whole (consistency check; API
//! section 11.4). The header of its stream has the cause, since nothing of a codec is told by an entry cut short, and
//! discovery has it for the stream. What the probe did not read can declare a protection, so nothing says that there is
//! none (RFC 9559 section 5.1.4.1.31). The review of plan revision 310 read reports whose streams had none proven all
//! the same. That holds while no encoding is read: plan Phase 5, task 8, narrows it to what the cut left open.
//!
//! In this version every such state of a header tells of the entry, since no header of a codec is read yet. So a reason
//! of discovery that says that an entry was cut short is that of its header too. The review of plan revision 311 read
//! one beside a header that named an unknown codec, which a whole entry alone gives.

use std::collections::{HashMap, HashSet};

use super::discovery::{names_the_storage, open_reasons, reasons_of_discovery, takes_a_part, tells_of_damage};
use super::entries::{Entries, Pending};
use super::note_form::Occurrences;
use crate::completeness::{DiscoveryStatus, HeaderState, PartReason, Reason, ReasonKind};
use crate::details::{MatroskaDetails, MatroskaTrackDetails};
use crate::model::{Protection, ProtectionScope};
use crate::{MediaReport, Stream};

/// Whether only an entry that was not read whole has the reason: neither damage, which an entry can store, nor a limit
/// of the storage, which can have refused one field.
fn cuts_an_entry(reason: &Reason) -> bool {
  match reason.kind() {
    ReasonKind::TruncatedInput | ReasonKind::RangeUnavailable | ReasonKind::SourceFailed => true,
    ReasonKind::LimitExhausted => !names_the_storage(reason),
    _ => false,
  }
}

/// The reasons of discovery that tell of an entry cut short, each with its stream.
fn cut_entries(report: &MediaReport) -> impl Iterator<Item = (usize, &Reason)> {
  let reasons = reasons_of_discovery(report).filter(|reason| cuts_an_entry(reason.reason()));
  reasons.filter_map(|reason| Some((reason.stream()?, reason.reason())))
}

/// The streams whose entry has a structure that this version does not read, by what discovery gives, or one that only a
/// newer version knows.
fn unread_entries(report: &MediaReport) -> HashSet<usize> {
  let is_meant = |own: &Reason| own.kind() == &ReasonKind::UnsupportedStructure || own.is_of_a_newer_kind();
  let reasons = reasons_of_discovery(report).filter(|reason| is_meant(reason.reason()));
  reasons.filter_map(PartReason::stream).collect()
}

/// What the header of a stream says of its entry.
pub(super) struct Told<'report> {
  /// The stream.
  pub(super) index: usize,
  /// What the entry lacks its codec for, or what cut it short.
  pub(super) cause: &'report Reason,
  /// Whether it was cut short, by that cause.
  is_cut: bool,
}

impl MatroskaDetails {
  /// What the headers say of the entries, those that fall short for a reason of the entry.
  pub(super) fn told_by_headers<'report>(&self, report: &'report MediaReport) -> impl Iterator<Item = Told<'report>> {
    // Encodings alone leave the protection of a whole entry open, for which every reason that was not omitted stands.
    let has_every_reason = report.completeness().record().omitted_reasons() == 0;
    let unread = unread_entries(report);
    let told_by = move |(track, stream): (&MatroskaTrackDetails, &'report Stream)| {
      let status = stream.header_status();
      let falls_short = matches!(
        status.state(),
        HeaderState::Malformed | HeaderState::NotFoundWithinBudget | HeaderState::NotAttempted
      );
      let cause = status.reason().filter(|_| falls_short)?;
      let is_damage = cause.kind() == &ReasonKind::DamagedStructure;
      let is_of_an_entry = is_damage || names_the_storage(cause) || cuts_an_entry(cause);
      let index = stream.index();
      let is_left_open = is_open(stream) && has_every_reason && !unread.contains(&index);
      let is_cut = cuts_an_entry(cause) || track.codec_identifier.is_some() || is_left_open;
      is_of_an_entry.then_some(Told { index, cause, is_cut })
    };
    self.tracks().iter().zip(report.streams()).filter_map(told_by)
  }

  /// What cut entries short by what discovery or a header says, each with its stream.
  fn cut_short<'report>(&self, report: &'report MediaReport) -> impl Iterator<Item = (usize, &'report Reason)> {
    let headers = self.told_by_headers(report).filter(|told| told.is_cut);
    headers.map(|told| (told.index, told.cause)).chain(cut_entries(report))
  }

  /// Whether each stream whose entry was cut short has a protection that was not examined in full, and a header with
  /// what discovery says that cut it, and whether the entry in which the walk ended is the last one.
  pub(super) fn has_its_cut_entries(&self, report: &MediaReport) -> bool {
    let cut: HashSet<usize> = self.cut_short(report).map(|(index, _)| index).collect();
    let mut streams = report.streams().iter();
    let mut entries = cut_entries(report);
    let last = report.streams().last().map(Stream::index);
    streams.all(|stream| !cut.contains(&stream.index()) || is_open(stream))
      && self.last_entries(report).all(|(index, _)| Some(index) == last)
      && entries.all(|(index, cause)| {
        report
          .stream(index)
          .is_none_or(|stream| is_header_cut_by(stream, cause))
      })
  }

  /// What ended the walk inside an entry, with the stream of that entry. Damage ends the entry alone.
  fn last_entries<'report>(&self, report: &'report MediaReport) -> impl Iterator<Item = (usize, &'report Reason)> {
    let entries = self.cut_short(report);
    entries.filter(|(_, cause)| cause.kind() != &ReasonKind::DamagedStructure)
  }

  /// The causes of that, of each of which discovery has a reason without a stream beside that of the stream.
  pub(super) fn ends_in_an_entry<'report>(
    &self,
    report: &'report MediaReport,
  ) -> impl Iterator<Item = &'report Reason> {
    self.last_entries(report).map(|(_, cause)| cause)
  }

  /// The entries that lack an identity for damage if read whole. A warning tells of each:
  /// that of the entry, which misses an element, or that of the identity,
  /// whose length no number has. A `CodecID` can have any length, so it is always missing, and the header of its stream
  /// has the damage. Where a reason was omitted, the storage can have refused another identity.
  pub(super) fn entries_to_warn_of(
    &self,
    report: &MediaReport,
    storage_cut: Option<usize>,
    failed_at: Option<u64>,
  ) -> impl Iterator<Item = Entries> {
    let reasons = EntryReasons::of(self, report, storage_cut);
    let known = !matches!(report.completeness().discovery(), DiscoveryStatus::Unrecognized(_));
    let has_every_reason = report.completeness().record().omitted_reasons() == 0;
    let could_omit = !has_every_reason && super::discovery::has_a_full_storage(report.completeness().record());
    let cut: HashSet<usize> = self.cut_short(report).map(|(index, _)| index).collect();
    let mut entries = Entries::default();
    entries.warnings.could_omit = could_omit;
    let mut alternatives = Vec::new();
    let occurrences = Occurrences::of(report);
    let version = self.document_type_version().map(|version| *version.value());
    for (track, stream) in self.tracks().iter().zip(report.streams()) {
      let index = stream.index();
      let deferred = track.has_deferred_note();
      let has_a_bad_identity = track.has_a_forbidden_identity() || reasons.shared.contains_key(&index);
      let last = index.checked_add(1) == Some(self.tracks().len());
      let truncated = stream
        .header_status()
        .reason()
        .is_some_and(|own| own.kind() == &ReasonKind::TruncatedInput);
      let end = if truncated {
        self.input_length(report)
      } else {
        failed_at
      };
      let interrupted = storage_cut == Some(index) || can_interrupt_flag(stream);
      let unfinished = (last && interrupted)
        .then(|| occurrences.unfinished(track, end, storage_cut == Some(index)))
        .flatten();
      let pending = unfinished.map(|own| own.identifier);
      let warned = unfinished.is_some_and(|own| own.invalid);
      let gap = !reasons.refused.contains(&index) && occurrences.has_gap(track);
      entries.warnings.impossible |= gap && !could_omit;
      let state = if cut.contains(&index) || storage_cut == Some(index) {
        EntryState::Cut
      } else if has_whole_entry(stream) {
        EntryState::Whole
      } else {
        // A whole entry with a missing mandatory flag needs damage even when its
        // codec was refused. A forbidden field already asks for that same reason.
        let needs_damage = known
          && !reasons.damage_given.contains(&index)
          && track.has_bad_flag(true, None)
          && !warned
          && !track.has_bad_flag(false, pending)
          && !has_a_bad_identity
          && (!track.lacks_an_identity() || reasons.otherwise.contains(&index));
        // A cut explains open protection. If the warning evidence requires a
        // whole entry, a refused or missing codec cannot also explain it.
        let needs_unread = known && !deferred && !reasons.unread.contains(&index) && reasons.damaged.contains(&index);
        let count = usize::from(needs_damage).saturating_add(usize::from(needs_unread));
        if count > 0 && has_every_reason {
          EntryState::Cut
        } else {
          EntryState::Uncertain { reasons: count }
        }
      };
      let finish = |entries: &mut Entries, state: EntryState, invalid: bool| {
        let (state, missing_note) =
          entries
            .warnings
            .require_notes(track, version, state, reasons.refused.contains(&index), could_omit);
        let pending = unfinished.filter(|_| state != EntryState::Whole);
        // One stream refusal can explain several lost fields and a first
        // storage stop. Neither damage nor a deferral can explain that stop.
        let damage = !reasons.damage_given.contains(&index)
          && (has_a_bad_identity
            || invalid
            || track.has_bad_flag(state == EntryState::Whole, pending.map(|own| own.identifier)));
        let missing_identity = track.lacks_an_identity() && !reasons.taken.contains(&index);
        let missing_encoding = has_an_unknown_encoding(stream) && !reasons.interrupted.contains(&index);
        let needs_stream = gap || missing_note || (!damage && (missing_identity || missing_encoding));
        let open = is_open(stream)
          && (state == EntryState::Whole || !reasons.explained.contains(&index))
          && !is_of_a_newer_state(stream);
        let unsupported = !reasons.unread.contains(&index) && (deferred || open);
        let warnings = &mut entries.warnings;
        warnings.missing_streams = warnings.missing_streams.saturating_add(usize::from(needs_stream));
        warnings.missing_reasons = warnings
          .missing_reasons
          .saturating_add(usize::from(damage))
          .saturating_add(usize::from(unsupported));
        let missing_codec = track.codec_identifier.is_none() && reasons.damaged.contains(&index);
        let refusal = needs_stream || reasons.refused.contains(&index);
        entries.repeat_a_number(track, reasons.shared.get(&index));
        let bytes = entries.track_fields(
          track,
          version,
          state,
          missing_codec,
          pending.map(|own| Pending { invalid, ..own }),
          refusal,
        );
        if state == EntryState::Whole
          && !missing_codec
          && track.lacks_an_identity()
          && has_every_reason
          && !reasons.otherwise.contains(&index)
          && !is_of_a_newer_state(stream)
        {
          entries.lack_another(track, bytes);
        }
      };
      let omitted = report.completeness().record().omitted_diagnostics() > 0;
      entries.endings(&mut alternatives, state, unfinished, omitted, finish);
    }
    std::iter::once(entries).chain(alternatives)
  }

  /// Only the last entry can have ended the walk. Try that explanation separately
  /// so its global reason participates in the same omission count as the others.
  pub(super) fn possible_storage_cut(&self, report: &MediaReport) -> Option<usize> {
    if !self.has_ended(report)
      && let Some(last) = report.streams().last()
      && is_open(last)
      && let Some(cause) = last.header_status().reason().filter(|cause| names_the_storage(cause))
      && (report.completeness().record().omitted_reasons() > 0
        || open_reasons(report).any(|own| own.is_newer() || own.same_apart_from_detail(cause)))
    {
      Some(last.index())
    } else {
      None
    }
  }
}

impl Entries {
  /// Only one flag can still be awaiting its payload. Each ending
  /// has its own defaults, reasons and pinned warning requirements.
  fn endings(
    &mut self,
    alternatives: &mut Vec<Self>,
    mut state: EntryState,
    pending: Option<Pending>,
    omitted: bool,
    finish: impl Fn(&mut Self, EntryState, bool),
  ) {
    let warned = pending.is_some_and(|own| own.invalid);
    if pending.is_some() && matches!(state, EntryState::Uncertain { .. }) {
      let mut whole = self.clone();
      finish(&mut whole, EntryState::Whole, warned);
      alternatives.push(whole);
      state = EntryState::Cut;
    }
    // A passed invalid length can precede a retained field even if
    // its value warning was omitted. Charge the warning and damage
    // on that alternative alone.
    if pending.is_some() && !warned && state == EntryState::Cut && omitted {
      let mut passed = self.clone();
      finish(&mut passed, state, true);
      alternatives.push(passed);
    }
    finish(self, state, warned);
  }
}

/// Stream indices grouped by the evidence that discovery, the header
/// statuses and the numbers of the tracks supply before choosing any
/// uncertain entry endings.
struct EntryReasons {
  /// Damage by a number that several entries have (`shared_numbers`).
  shared: HashMap<usize, bool>,
  /// Only the header itself can establish a missing codec through damage.
  damaged: HashSet<usize>,
  /// Either discovery or the header can already account for a damaged field.
  damage_given: HashSet<usize>,
  taken: HashSet<usize>,
  interrupted: HashSet<usize>,
  otherwise: HashSet<usize>,
  refused: HashSet<usize>,
  unread: HashSet<usize>,
  explained: HashSet<usize>,
}

impl EntryReasons {
  fn of(details: &MatroskaDetails, report: &MediaReport, storage_cut: Option<usize>) -> Self {
    let is_damage = |cause: &Reason| cause.kind() == &ReasonKind::DamagedStructure;
    let is_another = |cause: &Reason| !is_damage(cause) && cause.kind() != &ReasonKind::UnsupportedStructure;
    let told: Vec<_> = details.told_by_headers(report).collect();
    let headers = told.iter().map(|told| (told.index, told.cause));
    let damaged: HashSet<_> = headers
      .clone()
      .filter(|(_, cause)| is_damage(cause))
      .map(|(index, _)| index)
      .collect();
    let discovery = reasons_of_discovery(report).filter_map(|reason| Some((reason.stream()?, reason.reason())));
    let given: Vec<_> = discovery.chain(headers).collect();
    let with = |is_meant: &dyn Fn(&Reason) -> bool| -> HashSet<usize> {
      given
        .iter()
        .filter(|(_, reason)| is_meant(reason))
        .map(|(index, _)| *index)
        .collect()
    };
    let damage_given = with(&tells_of_damage);
    let taken = with(&takes_a_part);
    let interrupted = with(&|own| cuts_an_entry(own) || tells_of_damage(own) || names_the_storage(own));
    let otherwise = with(&is_another);
    let refused = with(&|cause| names_the_storage(cause) || cause.is_newer());
    let unread = unread_entries(report);
    // A refused CodecID in a completed entry still leaves the encodings to explain.
    let explained: HashSet<_> = told
      .iter()
      .filter(|own| own.is_cut || !names_the_storage(own.cause) || storage_cut == Some(own.index))
      .map(|own| own.index)
      .collect();
    Self {
      shared: details.shared_numbers(),
      damaged,
      damage_given,
      taken,
      interrupted,
      otherwise,
      refused,
      unread,
      explained,
    }
  }
}

/// Damage closes an entry at a structural boundary. Only an
/// interrupted walk can leave a valid integer awaiting its body.
/// The storage interruption is tried separately for the final entry.
fn can_interrupt_flag(stream: &Stream) -> bool {
  is_of_a_newer_state(stream)
    || stream
      .header_status()
      .reason()
      .is_some_and(|cause| cuts_an_entry(cause) || cause.is_newer())
}

/// Evidence for a whole entry after accounting for any interruption by storage.
fn has_whole_entry(stream: &Stream) -> bool {
  let header = stream.header_status();
  !is_open(stream)
    || header.is_final()
    || (header.state() == &HeaderState::NotAttempted && header.reason().is_none())
    || header.reason().is_some_and(names_the_storage)
}

/// What the check knows about the end of one entry. All its flags share one interpretation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EntryState {
  Whole,
  Cut,
  Uncertain { reasons: usize },
}

/// Whether the state of the stream's header is one of a newer version, which only that version knows.
fn is_of_a_newer_state(stream: &Stream) -> bool {
  matches!(stream.header_status().state(), HeaderState::Unrecognized(_))
}

/// Whether the header of the stream fell short for `cause`, or for what only a newer version knows.
fn is_header_cut_by(stream: &Stream, cause: &Reason) -> bool {
  let own = stream.header_status().reason();
  is_of_a_newer_state(stream) || own.is_some_and(|own| own.is_newer() || own.same_apart_from_detail(cause))
}

/// Whether an encryption of the stream protects the settings of a next encoding of which nothing says whether it is
/// there (the review of plan revision 317).
fn has_an_unknown_encoding(stream: &Stream) -> bool {
  let declarations = stream.protection().map_or_default(Protection::declarations);
  let mut unknown = declarations.iter().filter(|own| own.has_next_encoding().is_none());
  unknown.any(|own| own.scope() == &ProtectionScope::EncodingSettings)
}

/// Whether a part of what can declare the stream's protection was not examined.
fn is_open(stream: &Stream) -> bool {
  let protection = stream.protection();
  protection.is_some_and(|protection| !protection.is_fully_examined())
}
