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

//! What a report that is read says of a `TrackEntry` that the probe did not read whole (API section 11.4; JSON guide
//! section 8). The header of its stream has the cause, since nothing of a codec is told by an entry cut short, and
//! discovery has it for the stream. What the probe did not read can declare a protection, so nothing says that there is
//! none (RFC 9559 section 5.1.4.1.31). The review of plan revision 310 read reports whose streams had none proven all
//! the same. That holds while no encoding is read: plan Phase 5, task 8, narrows it to what the cut left open.
//!
//! In this version every such state of a header tells of the entry, since no header of a codec is read yet. So a reason
//! of discovery that says that an entry was cut short is that of its header too. The review of plan revision 311 read
//! one beside a header that named an unknown codec, which a whole entry alone gives.

use std::collections::HashSet;

use super::accounts::Account;
use super::discovery::{names_the_storage, open_reasons, reasons_of_discovery, takes_a_part, tells_of_damage};
use super::entries::Entries;
use super::{MatroskaDetails, MatroskaTrackDetails};
use crate::completeness::{DiscoveryStatus, HeaderState, Lacking, PartReason, Reason, ReasonKind};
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
  pub(super) fn entries_to_warn_of(&self, report: &MediaReport, storage_cut: Option<usize>) -> Entries {
    let is_damage = |cause: &Reason| cause.kind() == &ReasonKind::DamagedStructure;
    let is_another = |cause: &Reason| !is_damage(cause) && cause.kind() != &ReasonKind::UnsupportedStructure;
    let of_headers = || self.told_by_headers(report).map(|told| (told.index, told.cause));
    let damaged: HashSet<usize> = of_headers()
      .filter(|(_, cause)| is_damage(cause))
      .map(|(index, _)| index)
      .collect();
    let of_discovery = || reasons_of_discovery(report).filter_map(|reason| Some((reason.stream()?, reason.reason())));
    let damage_given: HashSet<_> = of_discovery()
      .chain(of_headers())
      .filter(|(_, cause)| tells_of_damage(cause))
      .map(|(index, _)| index)
      .collect();
    let unread = unread_entries(report);
    let known = !matches!(report.completeness().discovery(), DiscoveryStatus::Unrecognized(_));
    let otherwise: HashSet<usize> = of_discovery()
      .chain(of_headers())
      .filter(|(_, cause)| is_another(cause))
      .map(|(index, _)| index)
      .collect();
    let has_every_reason = report.completeness().record().omitted_reasons() == 0;
    let mut entries = Entries::default();
    let cut: HashSet<usize> = self.cut_short(report).map(|(index, _)| index).collect();
    let version = self.document_type_version().map(|version| *version.value());
    for (track, stream) in self.tracks().iter().zip(report.streams()) {
      let index = stream.index();
      let state = if cut.contains(&index) || storage_cut == Some(index) {
        EntryState::Cut
      } else if has_whole_entry(stream) {
        EntryState::Whole
      } else {
        // A whole entry with a missing mandatory flag needs damage even when its
        // codec was refused. A forbidden field already asks for that same reason.
        let needs_damage = known
          && !damage_given.contains(&index)
          && track.has_bad_flag(true)
          && !track.has_bad_flag(false)
          && !track.has_a_forbidden_identity()
          && (!track.lacks_an_identity() || otherwise.contains(&index));
        // A cut explains open protection. If the warning evidence requires a
        // whole entry, a refused or missing codec cannot also explain it.
        let needs_unread = known && !unread.contains(&index) && damaged.contains(&index);
        let reasons = usize::from(needs_damage).saturating_add(usize::from(needs_unread));
        if reasons > 0 && has_every_reason {
          EntryState::Cut
        } else {
          EntryState::Uncertain { reasons }
        }
      };
      let missing_codec = track.codec_identifier.is_none() && damaged.contains(&index);
      let bytes = entries.track_fields(track, version, state, missing_codec);
      if state == EntryState::Whole
        && !missing_codec
        && track.lacks_an_identity()
        && has_every_reason
        && !otherwise.contains(&index)
        && !is_of_a_newer_state(stream)
      {
        entries.lack_another(track, bytes);
      }
    }
    entries
  }

  /// How many tracks lack something of their entry for a reason which neither discovery nor their header gives. Those
  /// without a `TrackNumber`, a `TrackUID`, a `TrackType` or a `CodecID`, each of which an entry has (RFC 9559 section
  /// 5.1.4.1), need one that took a part of the input. Those that store one with a value that it cannot have need
  /// damage, the reason of what else they lack too. Those whose protection is not settled need a structure that this
  /// version does not read: the encodings (API section 6.3), since only an entry that was cut short leaves it open
  /// otherwise, of which the header tells. So no two of the counts have one reason.
  pub(super) fn unexplained_tracks(&self, report: &MediaReport, account: Account) -> Lacking {
    let told: Vec<Told<'_>> = self.told_by_headers(report).collect();
    let of_headers = || told.iter().map(|told| (told.index, told.cause));
    let of_discovery = reasons_of_discovery(report).filter_map(|reason| Some((reason.stream()?, reason.reason())));
    let given: Vec<(usize, &Reason)> = of_discovery.chain(of_headers()).collect();
    let with = |is_meant: &dyn Fn(&Reason) -> bool| -> HashSet<usize> {
      let meant = given.iter().filter(|(_, reason)| is_meant(reason));
      meant.map(|(index, _)| *index).collect()
    };
    let taken = with(&takes_a_part);
    let cut = with(&|own| cuts_an_entry(own) || tells_of_damage(own) || names_the_storage(own));
    let damaged = with(&tells_of_damage);
    // A refused CodecID in a completed entry leaves the encodings to explain.
    let unread: HashSet<usize> = told
      .iter()
      .filter(|own| own.is_cut || !names_the_storage(own.cause) || account.storage_cut == Some(own.index))
      .map(|own| own.index)
      .chain(unread_entries(report))
      .collect();
    let tracks = || self.tracks().iter().zip(report.streams());
    let is_unexplained = |track: &MatroskaTrackDetails, stream: &Stream| {
      !damaged.contains(&track.stream_index)
        && (track.has_a_forbidden_identity()
          || track.has_bad_flag(has_whole_entry(stream) && account.storage_cut != Some(stream.index())))
    };
    // Encodings that were not read whole leave the next one open (API section 6.3), for the reason that kept them.
    let lacks_a_part = |(track, stream): &(&MatroskaTrackDetails, &Stream)| {
      let index = track.stream_index;
      let lacks_an_identity = track.lacks_an_identity() && !taken.contains(&index);
      !is_unexplained(track, stream)
        && (lacks_an_identity || (has_an_unknown_encoding(stream) && !cut.contains(&index)))
    };
    let left_open = report.streams().iter().filter(|stream| is_open(stream));
    Lacking {
      streams: tracks().filter(lacks_a_part).count(),
      entry_reasons: tracks()
        .filter(|(track, stream)| is_unexplained(track, stream))
        .count()
        .saturating_add(account.entry_reasons)
        .saturating_add(
          left_open
            .filter(|stream| !unread.contains(&stream.index()) && !is_of_a_newer_state(stream))
            .count(),
        ),
      ..Lacking::default()
    }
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

/// Evidence for a whole entry after accounting for any interruption by storage.
fn has_whole_entry(stream: &Stream) -> bool {
  let header = stream.header_status();
  !is_open(stream)
    || header.is_final()
    || (header.state() == &HeaderState::NotAttempted && header.reason().is_none())
    || header.reason().is_some_and(names_the_storage)
}

/// What the reader knows about the end of one entry. All its flags share one interpretation.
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
