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

//! From Info and `TrackEntry` to the common model (RFC 9559 sections 5.1.2, 5.1.4 and 11.1.2).

use super::Walk;
use super::constants::{TRACK_NUMBER, WEB_PROFILE};
use super::notices::Notice;
use super::schema::find;
use super::staging::{Deferred, Track};
use crate::completeness::{HeaderState, HeaderStatus, Identification, Part, Reason, ReasonKind};
use crate::constants::{MATROSKA_AUDIO, MATROSKA_VIDEO, WEB_AUDIO, WEB_VIDEO};
use crate::details::{FormatDetails, LinkedSegment, kind_of_codec};
use crate::input::{Budget, NoOptionalMemory, REFERENCE_CHARGE};
use crate::model::{
  CodecInformation, CodecNamespace, ExternalReference, Identifier, MediaType, RawCodecIdentifier, ReferenceRole,
  VideoInformation,
};
use crate::registry::{Code, Found, LONGEST_MATROSKA_CODE, Support, identify};
use crate::source::SourceIdentifier;
use crate::utilities::widen;
use crate::{Codec, Limit, Stream, StreamKind};

/// Whether no codec of the WebM profile can have `track`, by its `CodecID` and its `TrackType`, or by the one of the
/// two that is known: a type that the profile gives none of its codecs says so by itself (the review of plan revision
/// 311), and so does 0, which no track can have (that of revision 313).
fn is_outside_the_profile(track: &Track) -> bool {
  !WEB_PROFILE.iter().any(|(codec, own)| {
    let identifier = track.details.codec_identifier();
    let stored_type = track.details.track_type();
    identifier.is_none_or(|identifier| identifier == *codec) && stored_type.is_none_or(|stored| stored == *own)
  })
}

/// The reference to the segment that `link` names, with texts of its own. An identifier that names none is not one of
/// its fields (plan Phase 5, task 1).
fn linked(budget: &mut Budget, role: ReferenceRole, link: &LinkedSegment) -> Result<ExternalReference, Limit> {
  budget.try_charge_retained(REFERENCE_CHARGE)?;
  let unique = link.permitted_identifier().map(Identifier::as_str);
  let unique = unique.map(|unique| budget.try_retain_copy(unique)).transpose()?;
  let name = link.filename().map(|name| budget.try_retain_copy(name)).transpose()?;
  Ok(ExternalReference::linked(role, unique.map(Identifier::new), name))
}

/// What the `CodecID` `text` names in a track of `kind`. The lookup copies the code that it looks for, so one longer
/// than each that the registry has, which names nothing, is not looked for: nothing pays for a copy of its length.
fn find_codec(text: &str, kind: Option<&StreamKind>) -> Found {
  if text.len() > LONGEST_MATROSKA_CODE {
    return Found::Unknown;
  }
  let code = Code::Matroska(text.as_bytes());
  identify(&code, kind.unwrap_or(&StreamKind::Unknown), Support::Parsed).found
}

impl Walk {
  pub(super) fn media_type(&self, streams: &[Stream], whole_input: bool) -> Option<MediaType> {
    let has = |kind| streams.iter().any(|stream| stream.kind() == &kind);
    if has(StreamKind::Video) {
      Some(MediaType::derived(if self.web { WEB_VIDEO } else { MATROSKA_VIDEO }))
    } else if has(StreamKind::Audio) && whole_input && self.tracks.copy.whole && !has(StreamKind::Unknown) {
      Some(MediaType::derived(if self.web { WEB_AUDIO } else { MATROSKA_AUDIO }))
    } else {
      None
    }
  }

  fn stream_reason(&mut self, budget: &mut Budget, part: Part, index: usize, reason: &Reason) {
    let source = (reason.kind() == &ReasonKind::SourceFailed).then(SourceIdentifier::primary);
    self
      .shortfalls
      .fall_short_in_stream(budget, &mut NoOptionalMemory, part, index, reason, source);
  }

  /// A missing `CodecID` gives no identification, even if its `TrackEntry` was read to the end.
  fn header_status(&mut self, budget: &mut Budget, track: &Track, support: Option<Support>) -> HeaderStatus {
    let index = track.details.stream_index();
    if track.details.codec_identifier().is_none() || track.interruption.is_some() {
      let reason = track
        .interruption
        .clone()
        .or_else(|| track.missing_codec.clone().map(Reason::exhausted))
        .unwrap_or_else(|| Reason::of_kind(ReasonKind::DamagedStructure));
      self.stream_reason(budget, Part::Headers, index, &reason);
      let state = match reason.kind() {
        ReasonKind::DamagedStructure => HeaderState::Malformed,
        ReasonKind::SourceFailed => HeaderState::NotAttempted,
        _ => HeaderState::NotFoundWithinBudget,
      };
      return HeaderStatus::assembled(state, Some(reason));
    }
    if !track.private {
      match support {
        Some(Support::IdentificationOnly) => return HeaderStatus::identified(Identification::IdentificationOnly),
        Some(Support::PendingParser) => return HeaderStatus::identified(Identification::PendingParser),
        None => return HeaderStatus::identified(Identification::UnknownCodec),
        Some(Support::Parsed) => {}
      }
    }
    let reason = Reason::of_kind(ReasonKind::UnsupportedStructure);
    self.stream_reason(budget, Part::Headers, index, &reason);
    HeaderStatus::not_attempted()
  }

  fn stream(&mut self, budget: &mut Budget, track: &mut Track) -> Stream {
    let index = track.details.stream_index();
    let found = track.details.codec_identifier();
    let stored_kind = track.details.kind();
    let (codec, support) = match found.map(|text| find_codec(text, stored_kind.as_ref())) {
      Some(Found::Codec(codec, support)) => (Some(codec), Some(support)),
      Some(_) => (Some(Codec::Unknown), None),
      None => (None, None),
    };
    if self.web && is_outside_the_profile(track) {
      self.final_warning(budget, Part::Discovery, track.position, Notice::Profile);
    }
    if let Some(number) = track.number.take().filter(|number| number.is_repeated) {
      let name = find(TRACK_NUMBER).map_or_default(|entry| entry.definition.name);
      self.final_warning(budget, Part::Discovery, number.position, Notice::Shared(name));
    }
    // Each cause is told once, since the recorder keeps every reason of a stream that it is given.
    let interruption = track.interruption.as_ref();
    let damaged = track.damaged.then(|| Reason::of_kind(ReasonKind::DamagedStructure));
    let deferred = (track.deferred != Deferred::None).then(|| Reason::of_kind(ReasonKind::UnsupportedStructure));
    let causes = damaged
      .into_iter()
      .chain(std::mem::take(&mut track.refused).reasons())
      .chain(deferred)
      .filter(|cause| Some(cause) != interruption);
    for cause in interruption.cloned().into_iter().chain(causes) {
      self.stream_reason(budget, Part::Discovery, index, &cause);
    }
    let status = self.header_status(budget, track, support);
    let kind = stored_kind.unwrap_or_else(|| kind_of_codec(codec.as_ref()));
    let twin = std::mem::take(&mut track.twin);
    let raw = twin
      .codec
      .map(|text| RawCodecIdentifier::new(CodecNamespace::MatroskaCodecIdentifier, text));
    let information = CodecInformation::declaration(codec, raw);
    let video = (kind == StreamKind::Video).then(VideoInformation::unstated);
    let disposition = track.details.disposition(&kind, self.web);
    Stream::declared(index, twin.number, kind, information, status, video).with_track(
      twin.unique,
      disposition,
      track.deferred == Deferred::ContentEncodings || track.interruption.is_some(),
    )
  }

  pub(super) fn streams(&mut self, budget: &mut Budget) -> Vec<Stream> {
    self.tracks.compare_numbers();
    let mut tracks = std::mem::take(&mut self.tracks.entries);
    let length = tracks.len();
    let lists = budget.keep_whole(|budget| Ok((budget.try_list(length)?, budget.try_list(length)?)));
    let (mut streams, mut details) = match lists {
      Ok(lists) => lists,
      Err(limit) => {
        self.shortfalls.omit_declarations(widen(length));
        self.short(budget, &[Part::Discovery], &Reason::exhausted(limit));
        budget.free(tracks);
        self.tracks.discard(budget, None);
        return Vec::new();
      }
    };
    for mut track in tracks.drain(..) {
      streams.push(self.stream(budget, &mut track));
      details.push(track.details);
    }
    budget.free(tracks);
    self.tracks.hand_over(budget);
    self.details.tracks = Some(details);
    streams
  }

  pub(super) fn links(&mut self, budget: &mut Budget) -> Vec<ExternalReference> {
    let mut references = Vec::new();
    for (role, link) in [
      (ReferenceRole::PreviousSegment, self.details.previous_segment()),
      (ReferenceRole::NextSegment, self.details.next_segment()),
    ] {
      let Some(link) = link.filter(|link| link.names_a_segment()) else {
        continue;
      };
      let kept = budget.keep_whole(|budget| {
        let reference = linked(budget, role, link)?;
        budget.try_lengthen(&mut references)?;
        references.push(reference);
        Ok(())
      });
      if let Err(limit) = kept {
        self.shortfalls.omit_references(1);
        let reason = Reason::exhausted(limit);
        self
          .shortfalls
          .fall_short(budget, &mut NoOptionalMemory, &[Part::Discovery], &reason);
      }
    }
    references
  }

  pub(super) fn format_details(self) -> FormatDetails {
    if self.web {
      FormatDetails::WebM(self.details)
    } else {
      FormatDetails::Matroska(self.details)
    }
  }
}
