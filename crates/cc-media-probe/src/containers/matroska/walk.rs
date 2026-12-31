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

//! Top-level enumeration, first-segment boundaries and recurring masters (RFC 9559 sections 5.1 and 23.2,
//! RFC 8794 sections 6.2, 9 and 11.1.17).

use super::constants::{
  CODEC_PRIVATE, IDENTITIES, NEXT_FILENAME, PARTS, PREVIOUS_FILENAME, SEGMENT_FAMILY, SEGMENT_FILENAME,
  SEGMENT_IDENTIFIER,
};
use super::ebml::{Closed, Element, Ignored, IgnoredCause, Navigator, Verdict};
use super::notices::Notice;
use super::schema::constants::{
  ATTACHMENTS, CHAPTER_TRANSLATE, CHAPTERS, CLUSTER, CONTENT_ENCODINGS, DOCUMENT_TYPE_EXTENSION, EBML_HEADER,
  INFORMATION, NEXT_SEGMENT, PREVIOUS_SEGMENT, SEEK, SEEK_HEAD, SEGMENT, TAGS, TRACK_ENTRY, TRACKS,
};
use super::schema::{ElementType, Standing, find};
use super::seek::Index;
use super::staging::{Deferred, Group};
use crate::completeness::{Part, Reason, ReasonKind, Shortfalls};
use crate::details::{FurtherSegment, MatroskaDetails, StoredValue};
use crate::diagnostics::Findings;
use crate::input::{Budget, Failure, NoOptionalMemory, POSITION_CHARGE, Room, Rooms};
use crate::prober::Requests;
use crate::source::{SourceIdentifier, SourceOffset};
use crate::utilities::widen;
use crate::{Limit, Prober};

#[derive(PartialEq, Eq)]
pub(super) enum Action {
  Enter,
  Pass,
  Read,
}

#[derive(Default)]
pub(super) struct Seen {
  pub(super) information: bool,
  pub(super) attachments: bool,
  pub(super) chapters: bool,
}

/// What the walk found behind the first segment.
#[derive(Default)]
pub(super) struct Following {
  /// Another segment, or damage that can hide one.
  pub(super) segment: bool,
  /// Bytes that start no document, which count as the input's end (plan Phase 5, task 4).
  pub(super) trailing: bool,
}

#[derive(Default)]
pub(super) struct Header {
  pub(super) bad_version: bool,
  pub(super) bad_read_version: bool,
  /// Whether the walk left it, at its end or by damage, ahead of what ended the probe.
  left: bool,
}

pub(crate) struct Walk {
  pub(crate) shortfalls: Shortfalls,
  /// A failure survived by detection. Only bytes held before it may be read (R19).
  pub(super) pending: Option<Failure>,
  pub(super) navigator: Navigator,
  pub(super) findings: Findings<Notice>,
  pub(super) position: u64,
  pub(super) length: Option<u64>,
  pub(super) segment_data: Option<u64>,
  pub(super) segment_end: Option<u64>,
  pub(super) next_header: Option<u64>,
  /// Whether the walk left the first segment at its end, and goes on behind it.
  pub(super) enumerated: bool,
  /// Whether damage right in the first segment hid a part of it.
  pub(super) damaged: bool,
  pub(super) following: Following,
  pub(super) index: Index,
  pub(super) details: MatroskaDetails,
  pub(super) information: Group,
  pub(super) tracks: Group,
  pub(super) current: Group,
  pub(super) seen: Seen,
  pub(super) header: Header,
  pub(super) web: bool,
}

impl Walk {
  pub(crate) fn new(prober: &Prober) -> Self {
    Self {
      shortfalls: Shortfalls::new(PARTS, Requests::of(prober)),
      pending: None,
      navigator: Navigator::new(0),
      findings: Findings::new(SourceIdentifier::primary()),
      position: 0,
      length: None,
      segment_data: None,
      segment_end: None,
      next_header: None,
      enumerated: false,
      damaged: false,
      following: Following::default(),
      index: Index::default(),
      details: MatroskaDetails::new(),
      information: Group::default(),
      tracks: Group::default(),
      current: Group::default(),
      seen: Seen::default(),
      header: Header::default(),
      web: false,
    }
  }

  pub(super) fn short(&mut self, budget: &mut Budget, parts: &[Part], reason: &Reason) {
    self.shortfalls.fall_short(budget, &mut NoOptionalMemory, parts, reason);
  }

  pub(super) fn further(&mut self, budget: &mut Budget) {
    self.following.segment = true;
    self.short(
      budget,
      &[Part::Discovery],
      &Reason::of_kind(ReasonKind::FurtherSegmentsNotExamined),
    );
  }

  pub(super) fn unsupported(&mut self, budget: &mut Budget, part: Part) {
    self.short(budget, &[part], &Reason::of_kind(ReasonKind::UnsupportedStructure));
  }

  fn later(&mut self, budget: &mut Budget, room: &mut dyn Room, element: &Element) -> Result<Action, Limit> {
    let identifier = element.entry.definition.identifier;
    if identifier == EBML_HEADER {
      self.next_header = Some(element.position);
    } else if identifier == SEGMENT {
      self.further(budget);
      if let Some(position) = self.next_header.take() {
        let later = self.details.further_segments.get_or_insert_default();
        budget.require(Some(room), |budget| budget.try_reserve_one(later))?;
        budget.charge_retained(POSITION_CHARGE)?;
        later.push(FurtherSegment {
          position: SourceOffset::of_primary(position),
        });
      }
    }
    Ok(Action::Pass)
  }

  fn track_action(&mut self, budget: &mut Budget, room: &mut dyn Room, position: u64) -> Result<Action, Limit> {
    let ordinal = self.current.copy.declarations;
    if ordinal >= budget.limits().streams() {
      self.shortfalls.omit_declarations(1);
      return Err(Limit::Streams);
    }
    self.current.copy.declarations = ordinal.saturating_add(1);
    // An unchecked recurrence cannot replace the first copy. Count its
    // declarations for the stream limit without retaining duplicate bodies.
    if self.tracks.copy.chosen && !self.navigator.checking_master() {
      return Ok(Action::Pass);
    }
    if let Err(limit) = self.current.begin_track(budget, room, position) {
      if ordinal >= widen(self.tracks.entries.len()) {
        self.shortfalls.omit_declarations(1);
      }
      return Err(limit);
    }
    Ok(Action::Enter)
  }

  pub(super) fn open(&mut self, budget: &mut Budget, room: &mut dyn Room, element: &Element) -> Result<Action, Limit> {
    let definition = element.entry.definition;
    let identifier = definition.identifier;
    if self.enumerated {
      return self.later(budget, room, element);
    }
    if identifier == TRACKS {
      // The decoded, placed header is sufficient, even if entering it now hits a limit.
      self.shortfalls.reach_inventory(budget);
    }
    if self.enumerates_here() {
      self.index.observe(
        budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        (element.position, element.end.unwrap_or(element.data)),
        identifier,
      )?;
    }
    // The header establishes the deferral even when the version warning
    // itself ends the walk before we can pass the element's data.
    let deferred = definition.defers_track_field(self.current.track_flag(identifier).is_some());
    if deferred && let Some(track) = self.current.entries.last_mut() {
      if identifier == CONTENT_ENCODINGS {
        track.deferred = Deferred::ContentEncodings;
      } else if track.deferred == Deferred::None {
        track.deferred = Deferred::Fields;
      }
    }
    if element.standing == Standing::Newer {
      self.version_warning(budget, room, identifier, element.position, element.standing)?;
    }
    let action = match identifier {
      SEGMENT => {
        self.segment_data = Some(element.data);
        self.segment_end = element.end;
        Action::Enter
      }
      EBML_HEADER | DOCUMENT_TYPE_EXTENSION | SEEK_HEAD | SEEK => Action::Enter,
      INFORMATION | TRACKS => {
        self.seen.information |= identifier == INFORMATION;
        self.current = Group::beside(if identifier == INFORMATION {
          &self.information
        } else {
          &self.tracks
        });
        Action::Enter
      }
      TRACK_ENTRY => return self.track_action(budget, room, element.position),
      CLUSTER if element.end.is_none() => Action::Enter,
      TAGS | ATTACHMENTS | CHAPTERS => {
        self.seen.attachments |= identifier == ATTACHMENTS;
        self.seen.chapters |= identifier == CHAPTERS;
        let part = match identifier {
          TAGS => Part::Tags,
          ATTACHMENTS => Part::Attachments,
          _ => Part::Chapters,
        };
        self.unsupported(budget, part);
        Action::Pass
      }
      // A copy without a checksum, which would be its first child, replaces nothing.
      _ if definition.parent == INFORMATION && self.information.copy.chosen && !self.navigator.checking_master() => {
        Action::Pass
      }
      _ if self.web
        && matches!(
          identifier,
          SEGMENT_IDENTIFIER
            | SEGMENT_FILENAME
            | PREVIOUS_SEGMENT
            | NEXT_SEGMENT
            | SEGMENT_FAMILY
            | PREVIOUS_FILENAME
            | NEXT_FILENAME
            | CHAPTER_TRANSLATE
        ) =>
      {
        self.warn(budget, room, element.position, Notice::Profile)?;
        Action::Pass
      }
      SEGMENT_FILENAME | CHAPTER_TRANSLATE => {
        self.current.unsupported = true;
        Action::Pass
      }
      _ if deferred => Action::Pass,
      CODEC_PRIVATE => {
        if let Some(track) = self.current.entries.last_mut() {
          track.private = true;
        }
        Action::Pass
      }
      _ if definition.parent == TRACK_ENTRY => Action::Read,
      _ if definition.element_type != ElementType::Master
        && matches!(
          definition.parent,
          EBML_HEADER | DOCUMENT_TYPE_EXTENSION | INFORMATION | SEEK
        ) =>
      {
        Action::Read
      }
      _ => Action::Pass,
    };
    Ok(action)
  }

  /// Whether the walk goes through the first segment in its order, ahead of any recovery.
  pub(super) fn is_enumerating(&self) -> bool {
    self.segment_data.is_some() && !self.enumerated && self.index.recovered_end.is_none()
  }

  /// Whether what starts here is a top-level element of the first segment, as far as the enumeration goes.
  pub(super) fn enumerates_here(&self) -> bool {
    self.is_enumerating() && self.navigator.is_directly_in(SEGMENT)
  }

  /// Takes an element that says nothing where it stands.
  pub(super) fn ignore(&mut self, budget: &mut Budget, room: &mut dyn Room, ignored: &Ignored) -> Result<(), Limit> {
    let position = ignored.position;
    let extent = (position, ignored.end.unwrap_or(ignored.data));
    let is_enumerated = self.enumerates_here();
    if is_enumerated && ignored.cause != IgnoredCause::Recurring {
      self.index.observe_unneeded(
        budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        extent,
        ignored.identifier,
      );
    }
    match ignored.cause {
      IgnoredCause::Repeated if ignored.identifier == SEGMENT => {
        // The warning can end the walk, which takes nothing of what discovery lacks (the review of plan revision 311).
        self.further(budget);
        self.warn(budget, room, position, Notice::Repeated)
      }
      IgnoredCause::Recurring if is_enumerated => self.index.observe(
        budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        extent,
        ignored.identifier,
      ),
      IgnoredCause::Void | IgnoredCause::Recurring | IgnoredCause::Unknown => Ok(()),
      IgnoredCause::Obsolete => self.version_warning(budget, room, ignored.identifier, position, Standing::Obsolete),
      _ => self.warn(budget, room, position, Notice::Damage),
    }
  }

  pub(super) fn close(&mut self, budget: &mut Budget, room: &mut dyn Room, closed: &Closed) -> Result<(), Limit> {
    let version = self.navigator.version();
    self.header.left |= closed.identifier == EBML_HEADER;
    // Commit the evidence of a closed master even when its warning stops the walk.
    match closed.identifier {
      EBML_HEADER if closed.is_whole => {
        if !self.header.bad_version {
          self
            .details
            .document_type_version
            .get_or_insert(StoredValue::new(1, false));
        }
        if !self.header.bad_read_version {
          self
            .details
            .document_type_read_version
            .get_or_insert(StoredValue::new(1, false));
        }
      }
      SEEK if closed.is_whole => self.index.store(
        budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        self.segment_data.unwrap_or_default(),
      )?,
      SEEK | SEEK_HEAD if !closed.is_whole => self.index.lose(),
      INFORMATION | TRACKS => {
        let information = closed.identifier == INFORMATION;
        if information && closed.is_whole && !self.current.invalid.scale {
          self
            .current
            .scale
            .get_or_insert(StoredValue::new(crate::constants::DEFAULT_TIMESTAMP_SCALE, false));
        }
        let selected = if information {
          &mut self.information
        } else {
          &mut self.tracks
        };
        self.current.copy.complete = closed.is_whole && matches!(closed.verdict, None | Some(Verdict::Matches));
        self.current.copy.whole = closed.is_whole;
        // The checksum says that the bytes are those that were written, damage among them where a writer left it.
        if !selected.copy.chosen || closed.verdict == Some(Verdict::Matches) {
          std::mem::swap(selected, &mut self.current);
          selected.copy.chosen = true;
        }
        self.current.discard(budget, Some(selected));
      }
      TRACK_ENTRY => {
        for (identifier, value) in closed.unsigned_defaults() {
          if let Some(flag) = self.current.track_flag(identifier) {
            *flag = Some(StoredValue::new(value, false));
          }
        }
        let lacks_an_identity = closed
          .missing(version)
          .any(|missing| IDENTITIES.contains(&missing.identifier));
        self.current.end_track(closed.is_whole, lacks_an_identity);
      }
      SEGMENT => {
        self.settle(budget);
        if self.damaged {
          let hidden = self.sections();
          self.short(budget, &hidden, &Reason::of_kind(ReasonKind::DamagedStructure));
        }
        // A walk that goes on behind the segment read all of it but what damage hid.
        self.enumerated = !self.navigator.is_cut();
        if self.enumerated {
          self.segment_end.get_or_insert(self.position);
        }
      }
      _ => {}
    }
    if closed.verdict == Some(Verdict::Differs) {
      let name = find(closed.identifier).map_or_default(|entry| entry.definition.name);
      self.warn(budget, room, closed.position, Notice::Checksum(name))?;
    }
    if closed.is_whole {
      if closed.missing(version).next().is_some() {
        self.warn(budget, room, closed.position, Notice::Missing)?;
      }
      if closed.forbidden(version).next().is_some() {
        self.warn(budget, room, closed.position, Notice::Damage)?;
      }
    }
    Ok(())
  }

  /// The parts beside discovery that can lack what the walk did not reach of the first segment.
  pub(super) fn sections(&self) -> Vec<Part> {
    let mut parts = vec![Part::Tags];
    if !self.seen.chapters {
      parts.push(Part::Chapters);
    }
    if !self.seen.attachments {
      parts.push(Part::Attachments);
    }
    if !self.information.copy.complete {
      parts.push(Part::Timing);
    }
    parts
  }

  /// Drain open masters after an interruption. This keeps partial entries but supplies no assumed defaults.
  pub(super) fn finish(&mut self, budget: &mut Budget, reason: Option<&Reason>) {
    if let Some(reason) = reason {
      self.current.cut_track(reason);
    }
    let mut has_a_cut_header = !self.header.left;
    self.navigator.stop();
    while let super::ebml::Next::Closed(closed) = self.navigator.next() {
      if let Err(limit) = self.close(budget, &mut NoOptionalMemory, &closed) {
        self.short(budget, &[Part::Discovery], &Reason::exhausted(limit));
      }
      has_a_cut_header &= closed.identifier != EBML_HEADER || !closed.is_whole;
    }
    // Damage has a warning of its own, while nothing else tells that a version was not read.
    if has_a_cut_header {
      self.final_warning(budget, Part::Discovery, 0, Notice::Header);
    }
    let breaches = self.navigator.breaches();
    let warnings = [
      breaches.long_size,
      breaches.repeated_extension,
      breaches.late_read_version,
      breaches.empty_document,
    ];
    for (index, position) in warnings.into_iter().enumerate() {
      if let Some(position) = position {
        self.final_warning(
          budget,
          Part::Discovery,
          position,
          if index == 0 { Notice::Oversized } else { Notice::Damage },
        );
      }
    }
    self.navigator.release(budget);
    let whole = self.enumerated && !self.damaged;
    if let Some(position) = self.index.disagreement(budget, whole, self.segment_end) {
      self.final_warning(budget, Part::Discovery, position, Notice::Disagreement);
    }
    let omitted = self.information.fill(budget, &mut self.details);
    self.shortfalls.omit_references(omitted);
    let families = std::mem::take(&mut self.information.families);
    self.details.segment_families = Some(self.list(budget, families, super::information::family_charge));
    let positions = self.details.further_segments.take().unwrap_or_default();
    self.details.further_segments = Some(self.list(budget, positions, |_| POSITION_CHARGE));
  }

  /// Transfer a growing working buffer to a list of exactly the entries kept in the report.
  fn list<Entry: 'static>(
    &mut self,
    budget: &mut Budget,
    mut items: Vec<Entry>,
    charge: impl Fn(&Entry) -> u64,
  ) -> Vec<Entry> {
    let list = budget.listed(items.drain(..), charge, std::convert::identity);
    budget.free(items);
    list.unwrap_or_else(|missing| {
      self.short(budget, &[Part::Discovery], &Reason::exhausted(missing.limit));
      Vec::new()
    })
  }
}
