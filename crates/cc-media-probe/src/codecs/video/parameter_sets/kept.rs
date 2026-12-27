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

//! The parameter sets that the walk of a stream's own data keeps, the first of each kind, as many as the details list,
//! in rooms outside the reader's state (`room`), the others counted with their identifiers, which a link must not take
//! for a set that no unit gave (the maintainer's choices at plan Phase 4, task 9), and with their findings, as H.265's
//! and H.266's walks keep them (R36).

use std::fmt::Debug;

use super::finding_set::FindingSet;
use super::identifiers::Identifiers;
use super::room::Room;
use crate::Limit;
use crate::codecs::CodecFinding;
use crate::input::Budget;

/// A parameter set as the reader keeps it, with the identifier that a link names and the findings of its fields.
pub(crate) trait KeptSet: Copy + Debug + Default + PartialEq {
  /// The identifier, once it was read.
  fn identifier(&self) -> Option<u32>;
  /// Gives each finding of the fields to `warn`.
  fn findings(&self, warn: &mut dyn FnMut(CodecFinding));
}

/// The kinds of a codec's parameter sets, the most of each that the walk keeps, and the findings that it notes.
pub(crate) trait SetKinds: Clone + Debug + Default + PartialEq {
  /// A video parameter set.
  type Video: KeptSet;
  /// A sequence parameter set.
  type Sequence: KeptSet;
  /// A picture parameter set.
  type Picture: KeptSet;
  /// The most video parameter sets kept.
  const MOST_VIDEO: usize;
  /// The most sequence parameter sets kept.
  const MOST_SEQUENCE: usize;
  /// The most picture parameter sets kept.
  const MOST_PICTURE: usize;
  /// The findings of the walk's units, of its messages and of the sets that it counts without keeping them.
  const FINDINGS: &'static [CodecFinding];
}

/// The sets of one kind that the walk keeps and counts.
#[derive(Clone, Debug, Default)]
pub(crate) struct Kept<Set> {
  room: Room<Set>,
  /// The sets kept, the first items of the room.
  count: usize,
  /// The sets read and not kept.
  pub(crate) omitted: u32,
  /// Their identifiers.
  pub(crate) omitted_identifiers: Identifiers,
}

impl<Set: KeptSet> Kept<Set> {
  /// The sets kept, in the order read.
  pub(crate) fn sets(&self) -> &[Set] {
    self.room.first(self.count)
  }

  /// Whether the walk read any set of the kind.
  pub(crate) fn any(&self) -> bool {
    self.count > 0 || self.omitted > 0
  }

  /// Keeps `set`, whose findings the mapping gives, or counts it where the room is full, its findings, of `list`, noted
  /// in `findings`.
  fn keep(&mut self, set: Set, list: &[CodecFinding], findings: &mut FindingSet) {
    if self.room.put(self.count, set) {
      self.count = self.count.saturating_add(1);
    } else {
      self.omitted = self.omitted.saturating_add(1);
      self.omitted_identifiers.insert(set.identifier());
      set.findings(&mut |finding| findings.add(list, finding));
    }
  }

  /// Forgets the sets read, the findings of those kept, of `list`, noted in `findings`.
  fn forget(&mut self, list: &[CodecFinding], findings: &mut FindingSet) {
    for set in self.sets() {
      set.findings(&mut |finding| findings.add(list, finding));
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

/// The parameter sets that the walk keeps and counts, with the findings of its units and of the sets that it counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sets<Kinds: SetKinds> {
  /// The video parameter sets.
  pub(crate) videos: Kept<Kinds::Video>,
  /// The sequence parameter sets.
  pub(crate) sequences: Kept<Kinds::Sequence>,
  /// The picture parameter sets.
  pub(crate) pictures: Kept<Kinds::Picture>,
  /// The findings, of `SetKinds::FINDINGS`.
  findings: FindingSet,
}

impl<Kinds: SetKinds> Eq for Sets<Kinds> {}

impl<Kinds: SetKinds> Sets<Kinds> {
  /// Keeps `set`, a video parameter set, while its room has a place, and counts it otherwise.
  pub(crate) fn keep_video(&mut self, set: Kinds::Video) {
    self.videos.keep(set, Kinds::FINDINGS, &mut self.findings);
  }

  /// Keeps `set`, a sequence parameter set, as `keep_video` keeps a video one.
  pub(crate) fn keep_sequence(&mut self, set: Kinds::Sequence) {
    self.sequences.keep(set, Kinds::FINDINGS, &mut self.findings);
  }

  /// Keeps `set`, a picture parameter set, as `keep_video` keeps a video one.
  pub(crate) fn keep_picture(&mut self, set: Kinds::Picture) {
    self.pictures.keep(set, Kinds::FINDINGS, &mut self.findings);
  }

  /// Whether the walk read any set.
  pub(crate) fn any(&self) -> bool {
    self.videos.any() || self.sequences.any() || self.pictures.any()
  }

  /// Reserves the rooms of the sets kept, charged to the working memory of `budget` first, or names the working memory
  /// where it cannot hold them all, holding none then.
  pub(crate) fn reserve(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    let reserved = self.reserve_each(budget);
    if reserved.is_err() {
      self.release(budget);
    }
    reserved
  }

  /// Reserves each room.
  fn reserve_each(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    self.videos.room.reserve(budget, Kinds::MOST_VIDEO)?;
    self.sequences.room.reserve(budget, Kinds::MOST_SEQUENCE)?;
    self.pictures.room.reserve(budget, Kinds::MOST_PICTURE)
  }

  /// Frees the rooms, with their charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    self.videos.room.release(budget);
    self.sequences.room.release(budget);
    self.pictures.room.release(budget);
  }

  /// Hands the rooms over to `to`, another state of the stream, whose counts name the sets of them that `to` keeps.
  pub(crate) fn hand_over(&mut self, to: &mut Self) {
    to.videos.room = std::mem::take(&mut self.videos.room);
    to.sequences.room = std::mem::take(&mut self.sequences.room);
    to.pictures.room = std::mem::take(&mut self.pictures.room);
  }

  /// Forgets the sets read, which no picture of another bitstream activates; their findings stand, as those of the
  /// walk's other units do (the review of revision 262 of plan Phase 4, task 9).
  pub(crate) fn forget(&mut self) {
    self.videos.forget(Kinds::FINDINGS, &mut self.findings);
    self.sequences.forget(Kinds::FINDINGS, &mut self.findings);
    self.pictures.forget(Kinds::FINDINGS, &mut self.findings);
  }

  /// Notes `finding`, one of `SetKinds::FINDINGS`.
  pub(crate) fn warn(&mut self, finding: CodecFinding) {
    self.findings.add(Kinds::FINDINGS, finding);
  }

  /// Notes `finding` where it is `shown`.
  pub(crate) fn warn_where(&mut self, shown: bool, finding: CodecFinding) {
    if shown {
      self.warn(finding);
    }
  }

  /// The findings noted.
  pub(crate) fn findings(&self) -> impl Iterator<Item = CodecFinding> {
    self.findings.findings(Kinds::FINDINGS)
  }
}
