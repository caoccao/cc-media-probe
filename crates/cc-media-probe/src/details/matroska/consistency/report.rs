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

//! What a report that is read says of its first segment beside the segment's details (consistency check). Each of
//! these stands in two places of a report, which a probe fills from one element, so a report whose places differ is
//! none that a probe wrote (the reviews of plan revisions 307 and 308). `timing` holds the quantities to theirs. A
//! status, a state, a kind or a width of a newer version is not checked.

use super::super::flags::normalized;
use super::accounts::Account;
use super::constants::STEREOSCOPIC_VIDEO;
use super::discovery::{has_a_full_storage, recovered};
use super::timing::Timing;
use crate::completeness::{
  HeaderState, Identification, Lacking, Missing, Part, Reason, ReasonKind, SectionStatus, StatedReason,
};
use crate::constants::{MATROSKA_AUDIO, MATROSKA_VIDEO, WEB_AUDIO, WEB_VIDEO};
use crate::details::kind_of_codec;
use crate::details::{MatroskaDetails, MatroskaTrackDetails};

use crate::format::WEBM_NAME;
use crate::model::{ExternalReference, MediaType, ReferenceKind, ReferenceRole};
use crate::{Codec, Limit, MediaReport, StreamKind};

impl MatroskaDetails {
  /// Whether a probe of this version gives the report's own fields beside these details. It lists the streams of the
  /// entries alone, each at the place of its entry.
  pub(in crate::details) fn matches_report(&self, report: &MediaReport) -> bool {
    let Some(timing) = self.timing(report) else {
      return false;
    };
    let indices = self.tracks().iter().map(MatroskaTrackDetails::stream_index);
    indices.eq(0..report.streams().len())
      && self.has_its_codecs(report)
      && self.has_its_kinds_and_flags(report)
      && self.has_its_cut_entries(report)
      && self.has_its_links(report)
      && self.has_its_size()
      // Only damage right in the segment has the probe ask the index, and it can have hidden tags.
      && !(recovered(report) && report.completeness().tags() == &SectionStatus::Complete)
      && report.creation_time() == self.created()
      && self.account(&timing, report).is_some()
  }

  /// The timing of the report and the account of the input that it gives.
  fn own_account(&self, report: &MediaReport) -> Option<(Timing, Account)> {
    let timing = self.timing(report)?;
    let account = self.account(&timing, report)?;
    Some((timing, account))
  }

  /// The reasons that the report states elsewhere and does not give (`untold_by`).
  pub(in crate::details) fn untold<'report>(&self, report: &'report MediaReport) -> Vec<StatedReason<'report>> {
    let own = self.own_account(report);
    own.map_or_default(|(_, account)| self.untold_by(account, report))
  }

  /// What the report lacks for a reason of discovery that it does not give, which the check counts among the reasons
  /// that it omitted (`omitted_at_least`).
  pub(in crate::details) fn lacking(&self, report: &MediaReport) -> Lacking {
    let own = self.own_account(report);
    own.map_or_default(|(timing, account)| self.lacks(&timing, account, report))
  }

  /// Whether a reason of a part can have been omitted where the report lacks something without one: the part fell
  /// short, whose first reason the record always has. One of the storage names a limit that stopped a part, whether or
  /// not it was omitted (the review of plan revision 311).
  pub(super) fn can_lack_what_it_lacks(&self, timing: &Timing, account: Account, report: &MediaReport) -> bool {
    let record = report.completeness().record();
    let lacks = self.lacks(timing, account, report);
    let can_be_omitted = |part: &Part| record.omitted_reasons() > 0 && record.first_reason(part).is_some();
    let has_stopped = || has_a_full_storage(record);
    let of_discovery = Lacking {
      timing: false,
      ..lacks.clone()
    };
    let is_possible = !lacks.beyond.contains(&Missing::ByStorage) || has_stopped();
    self
      .untold_by(account, report)
      .iter()
      .all(|reason| can_be_omitted(reason.part))
      && (!lacks.timing || (can_be_omitted(&Part::Timing) && has_stopped()))
      && (of_discovery == Lacking::default() || (can_be_omitted(&Part::Discovery) && is_possible))
  }

  /// The codec of a stream is what the `CodecID` of its track names, and a header state that follows from the codec
  /// stands beside one alone.
  fn has_its_codecs(&self, report: &MediaReport) -> bool {
    let mut named = self.tracks().iter().zip(report.streams());
    named.all(|(track, stream)| {
      let status = stream.header_status();
      let has_its_state = match (stream.codec().codec(), status.identification()) {
        (None, None) => status.state() != &HeaderState::Parsed,
        (None, Some(Identification::UnknownCodec | Identification::IdentificationOnly)) => false,
        (codec, Some(Identification::UnknownCodec)) => codec == Some(&Codec::Unknown),
        (codec, Some(Identification::PendingParser)) => codec.is_some_and(|codec| codec != &Codec::Unknown),
        _ => true,
      };
      has_its_state && stream.codec().codec().is_some() == track.codec_identifier.is_some()
    })
  }

  /// The kind of a stream is that of its track's `TrackType`, or of its codec where the track has none that it can have
  /// (the review of plan revision 312). A type or a codec that only a newer version knows can have any.
  fn has_its_kinds_and_flags(&self, report: &MediaReport) -> bool {
    let web = self.document_type() == WEBM_NAME;
    let mut streams = self.tracks().iter().zip(report.streams());
    streams.all(|(track, stream)| {
      let codec = stream.codec().codec();
      let is_open = matches!(codec, Some(Codec::Unrecognized(_))) && track.permitted_type().is_none();
      let kind = track.kind().unwrap_or_else(|| kind_of_codec(codec));
      let is_newer = matches!(stream.kind(), StreamKind::Unrecognized(_));
      let unknown_type = track.permitted_type().is_some() && kind == StreamKind::Unknown;
      let mut expected = track.disposition(stream.kind(), web);
      if is_newer {
        // Applicability is open. A selection that is present must still come from a valid flag.
        let stated = stream.disposition();
        expected.default = stated.is_default().and_then(|_| normalized(track.flag_default()));
        expected.forced = stated.is_forced().and_then(|_| normalized(track.flag_forced()));
      }
      (is_newer || is_open || unknown_type || *stream.kind() == kind) && expected == *stream.disposition()
    })
  }

  /// Each link has its external reference or is among those that the report counts as omitted.
  fn has_its_links(&self, report: &MediaReport) -> bool {
    let omitted = report.completeness().record().omitted_references();
    let missing = self.links_without_references(report);
    missing.is_some_and(|missing| missing <= omitted)
  }

  /// How many links that name a segment have no external reference, which nothing owns, or nothing where another
  /// reference stands in its place. The whole file refers to no other segment.
  pub(super) fn links_without_references(&self, report: &MediaReport) -> Option<u64> {
    let is_linked = |reference: &ExternalReference| reference.kind() == &ReferenceKind::LinkedSegment;
    let has_no_role = |reference: &ExternalReference| reference.owner().is_none() && reference.role().is_none();
    let mut references = report.external_references().iter();
    if references.any(|reference| is_linked(reference) && has_no_role(reference)) {
      return None;
    }
    let mut missing = 0_u64;
    for (role, link) in [
      (ReferenceRole::PreviousSegment, self.previous_segment()),
      (ReferenceRole::NextSegment, self.next_segment()),
    ] {
      let is_own = |reference: &&ExternalReference| reference.role() == Some(&role);
      let mut references = report.external_references().iter().filter(is_own);
      let link = link.filter(|link| link.names_a_segment());
      match (link, references.next(), references.next()) {
        (None, None, _) => {}
        (Some(_), None, _) => missing = missing.saturating_add(1),
        (Some(link), Some(reference), None)
          if is_linked(reference)
            && reference.owner().is_none()
            && reference.identifier() == link.permitted_identifier()
            && reference.location() == link.filename() => {}
        _ => return None,
      }
    }
    Some(missing)
  }

  /// The type is one of the document's own, of video where a stream is video and of audio alone where the whole input
  /// has nothing else (RFC 9559 section 27.18), so that no other kind, no other document and no declaration is left
  /// open. What a missing type of audio needs is in `lacks`.
  pub(super) fn has_its_media_type(&self, account: Account, report: &MediaReport) -> bool {
    let has = |kind: &StreamKind| report.streams().iter().any(|stream| stream.kind() == kind);
    let (has_video, is_audio) = (
      has(&StreamKind::Video),
      has(&StreamKind::Audio) && !has(&StreamKind::Unknown),
    );
    let is_web = self.document_type() == WEBM_NAME;
    match report.media_type().map(MediaType::as_str) {
      Some(own) if has_video && is_web => own == WEB_VIDEO,
      Some(own) if has_video => own == MATROSKA_VIDEO || own == STEREOSCOPIC_VIDEO,
      Some(own) => {
        is_audio && own == if is_web { WEB_AUDIO } else { MATROSKA_AUDIO } && !self.can_lack_a_stream(account, report)
      }
      None => !has_video,
    }
  }

  /// Whether the report says that the input can have a stream that it does not list, by a reason of discovery that it
  /// gives or that something else in it states: the documents, the limits that stopped discovery, an entry behind which
  /// the walk went no further, and what was omitted.
  fn can_lack_a_stream(&self, account: Account, report: &MediaReport) -> bool {
    let record = report.completeness().record();
    let mut stops = record.stops().filter(|(_, part)| **part == Part::Discovery);
    record.omitted_declarations() > 0
      || record.exhausted(&Limit::Streams)
      || !self.further_segments().is_empty()
      || stops.any(|(limit, _)| leaves_a_part_unread(limit))
      || self.ends_in_an_entry(report).next().is_some()
      || self.told(account, report).any(keeps_a_part_unread)
  }
}

/// Whether the walk goes no further behind the limit. One of the storage can refuse a field of the segment alone.
pub(super) fn leaves_a_part_unread(limit: &Limit) -> bool {
  !matches!(
    limit,
    Limit::WorkingMemory | Limit::RetainedData | Limit::Unrecognized(_)
  )
}

/// Whether what a reason of discovery names kept the walk from a part of the input. Damage and a structure that this
/// version does not read can each be that of the EBML header or of a field of the segment alone.
pub(super) fn keeps_a_part_unread(reason: &Reason) -> bool {
  match reason.kind() {
    ReasonKind::DamagedStructure | ReasonKind::UnsupportedStructure | ReasonKind::Unrecognized(_) => false,
    ReasonKind::LimitExhausted => reason.limit().is_none_or(leaves_a_part_unread),
    _ => true,
  }
}
