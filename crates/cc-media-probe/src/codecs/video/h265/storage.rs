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

//! The parameter sets that the walk of an H.265 stream's own data keeps, the first 16 video, 16 sequence and 64 picture
//! parameter sets, as many as the details list, in rooms outside the reader's state (`parameter_sets::room`), the
//! others counted with their identifiers, which the slice's link must not take for a set that no unit gave (the
//! maintainer's choices at plan Phase 4, task 9), and with their findings; and the reading of a set by its kind, once
//! for the configuration record, for the details that read the record again and for the walk (R36).

use super::constants::WALK_FINDINGS;
use super::normalized::{picture_findings, set_fields, video_findings};
use super::picture::{Picture, picture};
use super::sequence::{Sequence, sequence};
use super::unit::{Kind, UnitHeader};
use super::video::{Video, video};
use crate::Limit;
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::finding_set::FindingSet;
use crate::codecs::video::parameter_sets::identifiers::Identifiers;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
use crate::codecs::video::parameter_sets::room::Room;
use crate::details::h265::constants::{MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS};
use crate::input::Budget;

/// A parameter set as the reader keeps it, with the identifier that a link names and the findings of its fields.
pub(super) trait KeptSet: Copy + Default + PartialEq {
  /// The identifier, once it was read.
  fn identifier(&self) -> Option<u32>;
  /// Gives each finding of the fields to `warn`.
  fn findings(&self, warn: &mut dyn FnMut(CodecFinding));
}

impl KeptSet for Video {
  fn identifier(&self) -> Option<u32> {
    self.video_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    video_findings(self, warn);
  }
}

impl KeptSet for Sequence {
  fn identifier(&self) -> Option<u32> {
    self.sequence_parameter_set_identifier.map(|identifier| identifier.0)
  }

  /// The findings alone of the set's normalized fields: the mapping derives them again, one set at a time, so that no
  /// list of them takes memory that the budget does not see (the review of revision 247 of plan Phase 4, task 9).
  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    set_fields(self, warn);
  }
}

impl KeptSet for Picture {
  fn identifier(&self) -> Option<u32> {
    self.picture_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    picture_findings(self, warn);
  }
}

impl KeptSet for KeptPicture {
  fn identifier(&self) -> Option<u32> {
    self.set.identifier()
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    self.set.findings(warn);
  }
}

/// What takes a parameter set as its reading gave it, whole or as far as its bytes or its fault let it.
pub(super) trait TakeSets {
  /// Takes a video parameter set.
  fn video(&mut self, set: &Video);
  /// Takes a sequence parameter set.
  fn sequence(&mut self, set: &Sequence);
  /// Takes a picture parameter set of a unit of `TemporalId` `temporal`.
  fn picture(&mut self, set: &Picture, temporal: u8);
}

/// Reads the unit of `header` whose payload is `payload`, whose bytes end as `ending` says, and gives the set that it
/// holds to `taker`; nothing where it holds none.
pub(super) fn read_set(
  header: UnitHeader,
  payload: &[u8],
  ending: Ending,
  taker: &mut impl TakeSets,
) -> Result<(), Halt> {
  let mut rbsp = Rbsp::new(payload, ending);
  match header.kind() {
    Kind::Video => {
      let mut fields = Video::default();
      let result = video(&mut rbsp, &mut fields);
      taker.video(&fields);
      result
    }
    Kind::Sequence => {
      let mut fields = Sequence::default();
      let result = sequence(&mut rbsp, &mut fields);
      taker.sequence(&fields);
      result
    }
    Kind::Picture => {
      let mut fields = Picture::default();
      let result = picture(&mut rbsp, &mut fields);
      taker.picture(&fields, header.temporal);
      result
    }
    Kind::Slice | Kind::Supplemental | Kind::Other => Ok(()),
  }
}

/// The sets of one kind that the walk keeps and counts.
#[derive(Clone, Debug, Default)]
pub(super) struct Kept<Set> {
  room: Room<Set>,
  /// The sets kept, the first items of the room.
  count: usize,
  /// The sets read and not kept.
  pub(super) omitted: u32,
  /// Their identifiers.
  pub(super) omitted_identifiers: Identifiers,
}

impl<Set: KeptSet> Kept<Set> {
  /// The sets kept, in the order read.
  pub(super) fn sets(&self) -> &[Set] {
    self.room.first(self.count)
  }

  /// Whether the walk read any set of the kind.
  pub(super) fn any(&self) -> bool {
    self.count > 0 || self.omitted > 0
  }

  /// Keeps `set`, whose findings the mapping gives, or counts it where the room is full, its findings noted in
  /// `findings`.
  fn keep(&mut self, set: Set, findings: &mut FindingSet) {
    if self.room.put(self.count, set) {
      self.count = self.count.saturating_add(1);
    } else {
      self.omitted = self.omitted.saturating_add(1);
      self.omitted_identifiers.insert(set.identifier());
      set.findings(&mut |finding| findings.add(&WALK_FINDINGS, finding));
    }
  }

  /// Forgets the sets read, the findings of those kept noted in `findings`.
  fn forget(&mut self, findings: &mut FindingSet) {
    for set in self.sets() {
      set.findings(&mut |finding| findings.add(&WALK_FINDINGS, finding));
    }
    *self = Self {
      room: std::mem::take(&mut self.room),
      ..Self::default()
    };
  }
}

/// Two states' sets are the same where they name the same sets, whatever the rest of their rooms holds.
impl<Set: KeptSet> PartialEq for Kept<Set> {
  fn eq(&self, other: &Self) -> bool {
    (self.count, self.omitted, self.omitted_identifiers) == (other.count, other.omitted, other.omitted_identifiers)
      && self.sets() == other.sets()
  }
}

/// A picture parameter set as the walk keeps it, with the `TemporalId` of its unit, which the first picture's must not
/// lie below (section 7.4.7.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct KeptPicture {
  pub(super) set: Picture,
  pub(super) temporal: u8,
}

/// The parameter sets that the walk keeps and counts, with the findings of its units and of the sets that it counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sets {
  /// The video parameter sets.
  pub(super) videos: Kept<Video>,
  /// The sequence parameter sets.
  pub(super) sequences: Kept<Sequence>,
  /// The picture parameter sets.
  pub(super) pictures: Kept<KeptPicture>,
  /// The findings, of `WALK_FINDINGS`.
  findings: FindingSet,
}

impl Eq for Sets {}

impl Sets {
  /// Reserves the rooms of the sets kept, charged to the working memory of `budget` first, or names the working memory
  /// where it cannot hold them all, holding none then.
  pub(super) fn reserve(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    let reserved = self.reserve_each(budget);
    if reserved.is_err() {
      self.release(budget);
    }
    reserved
  }

  /// Reserves each room.
  fn reserve_each(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    self.videos.room.reserve(budget, MOST_VIDEO_SETS)?;
    self.sequences.room.reserve(budget, MOST_SEQUENCE_SETS)?;
    self.pictures.room.reserve(budget, MOST_PICTURE_SETS)
  }

  /// Frees the rooms, with their charge.
  pub(super) fn release(&mut self, budget: &mut Budget) {
    self.videos.room.release(budget);
    self.sequences.room.release(budget);
    self.pictures.room.release(budget);
  }

  /// Hands the rooms over to `to`, another state of the stream, whose counts name the sets of them that `to` keeps.
  pub(super) fn hand_over(&mut self, to: &mut Self) {
    to.videos.room = std::mem::take(&mut self.videos.room);
    to.sequences.room = std::mem::take(&mut self.sequences.room);
    to.pictures.room = std::mem::take(&mut self.pictures.room);
  }

  /// Forgets the sets read, which no picture of another bitstream activates; their findings stand, as those of the
  /// walk's other units do (the review of revision 262 of plan Phase 4, task 9).
  pub(super) fn forget(&mut self) {
    self.videos.forget(&mut self.findings);
    self.sequences.forget(&mut self.findings);
    self.pictures.forget(&mut self.findings);
  }

  /// Notes `finding`, one of `WALK_FINDINGS`.
  pub(super) fn warn(&mut self, finding: CodecFinding) {
    self.findings.add(&WALK_FINDINGS, finding);
  }

  /// The findings noted.
  pub(super) fn findings(&self) -> impl Iterator<Item = CodecFinding> {
    self.findings.findings(&WALK_FINDINGS)
  }
}

/// The walk keeps each set while its kind's room has a place, whose findings the mapping gives, and counts it with its
/// findings otherwise.
impl TakeSets for Sets {
  fn video(&mut self, set: &Video) {
    self.videos.keep(*set, &mut self.findings);
  }

  fn sequence(&mut self, set: &Sequence) {
    self.sequences.keep(*set, &mut self.findings);
  }

  fn picture(&mut self, set: &Picture, temporal: u8) {
    let kept = KeptPicture { set: *set, temporal };
    self.pictures.keep(kept, &mut self.findings);
  }
}

/// The record's walk reads each set for its syntax alone, since the details read it again.
impl TakeSets for () {
  fn video(&mut self, _set: &Video) {}
  fn sequence(&mut self, _set: &Sequence) {}
  fn picture(&mut self, _set: &Picture, _temporal: u8) {}
}
