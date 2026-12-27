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

//! The parameter sets that the walk of a stream's own data keeps, the first 32 of each kind in storage of a fixed
//! size, the sequence parameter sets with their RBSP while it fits the pool of `contents`, the others counted with
//! their warnings and identifiers (the maintainer's choices at plan Phase 4, task 8, and part 8b; the review of
//! revision 215), and the chroma formats of the sequence parameter sets read, which a picture parameter set's scaling
//! lists depend on (section 7.3.2.2). The sets kept lie outside the reader's state, in one room for each stream, which
//! the working memory holds before the stream's first byte, reserved whole and fallibly then, so that the reader, a
//! pure function that charges nothing, never allocates (plan section 7.5; the review of revision 242 of plan Phase 4,
//! task 8). One state of the stream holds the room at a time, and a copy of a state holds none: a state keeps a set
//! after those that its counts name, so that a call that leaves the copy that it saved leaves what that copy names
//! too, and no call copies the sets, nor holds them on its thread's stack, which they overflowed (the review of
//! revision 241).

use super::constants::CONTENT_POOL_BYTES;
use super::contents::{Contents, StandIn, Standing};
use super::picture::Picture;
use super::sequence::Sequence;
use super::warnings::Warnings;
use crate::Limit;
use crate::codecs::video::parameter_sets::identifiers::Identifiers;
use crate::codecs::video::parameter_sets::rbsp::Ending;
use crate::codecs::video::parameter_sets::room::room;
use crate::details::h264::Chroma;
use crate::details::h264::constants::MOST_KEPT_SETS;
use crate::input::Budget;

/// The room for the parameter sets kept, with the RBSPs that the comparisons with an activated set need: each list of
/// its fixed length once reserved, and empty before, so that a state without it keeps no set.
#[derive(Debug, Default)]
struct Kept {
  /// The sequence parameter sets kept, in the order read.
  sequences: Vec<Sequence>,
  /// The picture parameter sets kept, in the order read.
  pictures: Vec<Picture>,
  /// The pool of the RBSPs of the sequence parameter sets kept (`Contents`).
  bytes: Vec<u8>,
  /// The end of the RBSP of each sequence parameter set kept in the pool.
  ends: Vec<usize>,
  /// The first bytes of the RBSP of the set that stands for an activated set (`StandIn`).
  stand_in: Vec<u8>,
}

/// A copy of a state holds no room, which one state of a stream holds at a time.
impl Clone for Kept {
  fn clone(&self) -> Self {
    Self::default()
  }
}

impl Kept {
  /// Reserves every list, each charged to the working memory before it is reserved.
  fn fill(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    self.sequences = room(budget, MOST_KEPT_SETS)?;
    self.pictures = room(budget, MOST_KEPT_SETS)?;
    self.bytes = room(budget, CONTENT_POOL_BYTES)?;
    self.ends = room(budget, MOST_KEPT_SETS)?;
    self.stand_in = room(budget, CONTENT_POOL_BYTES)?;
    Ok(())
  }

  /// Frees every list reserved, with its charge.
  fn free(self, budget: &mut Budget) {
    budget.free(self.sequences);
    budget.free(self.pictures);
    budget.free(self.bytes);
    budget.free(self.ends);
    budget.free(self.stand_in);
  }
}

/// The parameter sets that the walk keeps and counts.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sets {
  /// The room of the sets kept, whose first items the counts name; a copy holds none (`Sets::hand_over`).
  kept: Kept,
  /// The sequence parameter sets kept.
  pub(crate) sequence_count: u8,
  /// The picture parameter sets kept.
  pub(crate) picture_count: u8,
  /// Whether a sequence parameter set's RBSP did not fit the pool, after which none is kept.
  full: bool,
  /// Whether the pool holds only the start of the RBSP of the last sequence parameter set kept.
  partial: bool,
  /// What stands for an activated set that the walk holds no bytes of, where one does: the first sequence parameter
  /// set of the buffering-period message's identifier read after it (`Activation::compare`; the maintainer's choice at
  /// the review of revision 239 of plan Phase 4, task 8).
  standing: Option<Standing>,
  /// The sequence parameter sets read and not kept.
  pub(crate) omitted_sequences: u32,
  /// The picture parameter sets read and not kept.
  pub(crate) omitted_pictures: u32,
  /// The chroma formats of the sequence parameter sets read.
  pub(crate) chroma: Chroma,
  /// The warnings of the sets read and not kept, and of the walk's other units read, its first SEI NAL unit and its
  /// first slice (the review of revision 224 of plan Phase 4, task 8).
  pub(crate) warnings: Warnings,
  /// The identifiers of the sequence parameter sets read and not kept.
  pub(crate) omitted_sequence_identifiers: Identifiers,
  /// The identifiers of the picture parameter sets read and not kept.
  pub(crate) omitted_picture_identifiers: Identifiers,
}

/// Two states' sets are the same where they name the same sets, whatever the rest of their rooms holds.
impl PartialEq for Sets {
  fn eq(&self, other: &Self) -> bool {
    let Self {
      kept: _,
      sequence_count,
      picture_count,
      full,
      partial,
      standing,
      omitted_sequences,
      omitted_pictures,
      chroma,
      warnings,
      omitted_sequence_identifiers,
      omitted_picture_identifiers,
    } = self;
    (sequence_count, picture_count, full, partial, standing)
      == (
        &other.sequence_count,
        &other.picture_count,
        &other.full,
        &other.partial,
        &other.standing,
      )
      && (omitted_sequences, omitted_pictures, chroma, warnings)
        == (
          &other.omitted_sequences,
          &other.omitted_pictures,
          &other.chroma,
          &other.warnings,
        )
      && (omitted_sequence_identifiers, omitted_picture_identifiers)
        == (&other.omitted_sequence_identifiers, &other.omitted_picture_identifiers)
      && (self.sequences(), self.pictures()) == (other.sequences(), other.pictures())
      && (self.contents(), self.stand_in()) == (other.contents(), other.stand_in())
  }
}

impl Eq for Sets {}

impl Sets {
  /// Reserves the room of the sets kept, charged to the working memory of `budget` list by list before each is
  /// reserved, at its real capacity, or names the working memory where it cannot hold them all or the allocator refuses
  /// one, holding none then (plan section 7.5, "Charge before reserving").
  pub(super) fn reserve(&mut self, budget: &mut Budget) -> Result<(), Limit> {
    let mut kept = Kept::default();
    match kept.fill(budget) {
      Ok(()) => self.kept = kept,
      Err(limit) => {
        kept.free(budget);
        return Err(limit);
      }
    }
    Ok(())
  }

  /// Frees the room of the sets kept, with its charge.
  pub(super) fn release(&mut self, budget: &mut Budget) {
    std::mem::take(&mut self.kept).free(budget);
  }

  /// Hands the room of the sets kept over to `to`, another state of the stream, whose counts name the sets of it that
  /// `to` keeps.
  pub(super) fn hand_over(&mut self, to: &mut Self) {
    to.kept = std::mem::take(&mut self.kept);
  }

  /// Forgets the sets read, which no picture of another bitstream activates; the warnings of their fields stand, as
  /// those of the walk's other units do (the review of revision 262 of plan Phase 4, task 9).
  pub(super) fn forget(&mut self) {
    let mut warnings = self.warnings;
    self.sequences().iter().for_each(|set| warnings.sequence(set));
    self.pictures().iter().for_each(|set| warnings.picture(set));
    let kept = std::mem::take(&mut self.kept);
    *self = Self {
      kept,
      warnings,
      ..Self::default()
    };
  }

  /// The sequence parameter sets kept.
  pub(crate) fn sequences(&self) -> &[Sequence] {
    let count = usize::from(self.sequence_count);
    self.kept.sequences.get(..count).unwrap_or_default()
  }

  /// The picture parameter sets kept.
  pub(crate) fn pictures(&self) -> &[Picture] {
    let count = usize::from(self.picture_count);
    self.kept.pictures.get(..count).unwrap_or_default()
  }

  /// The RBSP of each sequence parameter set kept, or the start of it.
  pub(crate) fn contents(&self) -> Contents<'_> {
    let count = usize::from(self.sequence_count);
    let ends = self.kept.ends.get(..count).unwrap_or_default();
    Contents::new(&self.kept.bytes, ends, self.partial)
  }

  /// The set that stands for an activated set that the walk holds no bytes of, where one does.
  pub(crate) fn stand_in(&self) -> Option<StandIn<'_>> {
    self
      .standing
      .map(|standing| StandIn::new(&self.kept.stand_in, standing))
  }

  /// Keeps the set whose RBSP is `content`, all of it or its start alone, as the flag beside it says, as the one that
  /// stands for the activated set.
  pub(super) fn stand(&mut self, content: (impl Iterator<Item = u8>, bool)) {
    self.standing = Some(Standing::of(&mut self.kept.stand_in, content));
  }

  /// Keeps `set` with `content`, its RBSP, all of it where its bytes end as a whole unit, as `ending` says, and its
  /// start otherwise, or counts it with its warnings and its identifier where the storage or the pool of contents is
  /// full, and says whether it kept it.
  pub(super) fn keep_sequence(&mut self, set: &Sequence, content: impl Iterator<Item = u8>, ending: Ending) -> bool {
    self.chroma.note(set);
    if self.put_sequence(set, content) {
      self.partial = ending != Ending::Whole;
      self.sequence_count = self.sequence_count.saturating_add(1);
      return true;
    }
    self.omitted_sequences = self.omitted_sequences.saturating_add(1);
    self.warnings.sequence(set);
    self
      .omitted_sequence_identifiers
      .insert(set.sequence_parameter_set_identifier.map(|identifier| identifier.0));
    false
  }

  /// Puts `set` and `content`, its RBSP, after the sets that the counts name, and says whether they had room: once an
  /// RBSP has none in the pool, or the sets kept are 32, none is kept any more.
  fn put_sequence(&mut self, set: &Sequence, content: impl Iterator<Item = u8>) -> bool {
    let index = usize::from(self.sequence_count);
    let mut end = self.contents().taken();
    let kept = &mut self.kept;
    let (false, Some(slot), Some(place)) = (self.full, kept.sequences.get_mut(index), kept.ends.get_mut(index)) else {
      return false;
    };
    for byte in content {
      let Some(room) = kept.bytes.get_mut(end) else {
        self.full = true;
        return false;
      };
      *room = byte;
      end = end.saturating_add(1);
    }
    (*slot, *place) = (*set, end);
    true
  }

  /// Keeps `set`, or counts it with its warnings and its identifier where the storage is full.
  pub(crate) fn keep_picture(&mut self, set: Picture) {
    let index = usize::from(self.picture_count);
    if let Some(slot) = self.kept.pictures.get_mut(index) {
      *slot = set;
      self.picture_count = self.picture_count.saturating_add(1);
    } else {
      self.omitted_pictures = self.omitted_pictures.saturating_add(1);
      self.warnings.picture(&set);
      self
        .omitted_picture_identifiers
        .insert(set.picture_parameter_set_identifier.map(|identifier| identifier.0));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::super::H264Header;
  use super::super::constants::CONTENT_POOL_BYTES;
  use super::{Ending, Picture, Sequence, Sets, StandIn, Standing};
  use crate::codecs::reading::Fields;
  use crate::input::Budget;
  use crate::{Limit, Limits};

  /// The sets of a stream with their room reserved, under a budget that holds it.
  fn reserved() -> (Sets, Budget) {
    let mut budget = Budget::new(&Limits::new());
    let mut sets = Sets::default();
    sets.reserve(&mut budget).unwrap();
    (sets, budget)
  }

  /// A sequence parameter set of `identifier`.
  fn sequence(identifier: u32) -> Sequence {
    Sequence {
      sequence_parameter_set_identifier: Some(crate::details::parameter_sets::Decimal(identifier)),
      ..Sequence::default()
    }
  }

  #[test]
  fn a_copy_names_what_its_state_kept_and_holds_none_of_it() {
    // A state saved after set 1, then sets 2 and 3 in the room: the copy, handed the room, names set 1 alone, and what
    // it keeps then takes the place of set 2, as a call that starts again from the state saved before it does.
    let (mut sets, mut budget) = reserved();
    assert!(sets.keep_sequence(&sequence(1), [1, 1].into_iter(), Ending::Whole));
    let mut saved = sets.clone();
    assert!(sets.keep_sequence(&sequence(2), [2, 2].into_iter(), Ending::Whole));
    assert!(sets.keep_sequence(&sequence(3), [3].into_iter(), Ending::Cut));
    sets.stand(([9, 9].into_iter(), false));
    assert_eq!((saved.sequences(), saved.contents().taken()), (&[][..], 0));
    assert_ne!(saved, sets);
    let whole = sets.clone();
    sets.hand_over(&mut saved);
    assert_eq!((sets.sequences(), &sets), (&[][..], &whole));
    assert_eq!((saved.sequences(), saved.stand_in()), (&[sequence(1)][..], None));
    assert!(saved.keep_sequence(&sequence(4), [4].into_iter(), Ending::Whole));
    assert_eq!(saved.sequences(), [sequence(1), sequence(4)]);
    let contents = saved.contents();
    assert_eq!((contents.content(0), contents.content(1)), (&[1, 1][..], &[4][..]));
    assert!(!contents.partial(1));
    // A state of the same sets in a room of its own is the same, whatever the rest of the rooms holds.
    let (mut other, _) = reserved();
    assert!(other.keep_sequence(&sequence(1), [1, 1].into_iter(), Ending::Whole));
    assert!(other.keep_sequence(&sequence(4), [4].into_iter(), Ending::Whole));
    assert_eq!(saved, other);
    other.keep_picture(Picture::default());
    assert_ne!(saved, other);
    saved.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }

  #[test]
  fn the_room_is_charged_at_its_real_size_and_holds_32_sets_of_each_kind() {
    // 32 sets of each kind whose RBSPs fill the pool to its last byte, and a set that stands for another, longer than
    // what is kept of it: the working memory holds the room from the reservation on, whatever the state keeps, and a
    // state with its room takes no more than its charge, and little itself.
    let mut header = H264Header::default();
    assert_eq!(header.sets.kept.sequences.capacity(), 0);
    let mut budget = Budget::new(&Limits::new());
    header.reserve(&mut budget).unwrap();
    let charged = budget.working_memory();
    let each = CONTENT_POOL_BYTES.checked_div(32).unwrap();
    for _ in 0..32 {
      assert!(
        header
          .sets
          .keep_sequence(&Sequence::default(), std::iter::repeat_n(7, each), Ending::Whole)
      );
      header.sets.keep_picture(Picture::default());
    }
    header.sets.stand((std::iter::repeat_n(7, 10_000), false));
    let mut long = vec![0; CONTENT_POOL_BYTES];
    let standing = Standing::of(&mut long, (std::iter::repeat_n(7, 10_000), false));
    assert_eq!(header.sets.stand_in(), Some(StandIn::new(&long, standing)));
    assert!(
      !header
        .sets
        .keep_sequence(&Sequence::default(), [7].into_iter(), Ending::Whole)
    );
    header.sets.keep_picture(Picture::default());
    let counts = (header.sets.omitted_sequences, header.sets.omitted_pictures);
    assert_eq!(
      (header.sets.sequence_count, header.sets.picture_count, counts),
      (32, 32, (1, 1))
    );
    assert_eq!(budget.working_memory(), charged);
    let state = size_of::<H264Header>()
      .checked_add(usize::try_from(charged).unwrap())
      .unwrap();
    assert!(state <= H264Header::CHARGE, "{state}");
    assert!(size_of::<H264Header>() <= 1_536, "{}", size_of::<H264Header>());
    header.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }

  #[test]
  fn a_set_beyond_the_pool_ends_the_keeping_with_the_sets_before_it() {
    let (mut sets, _) = reserved();
    let most = CONTENT_POOL_BYTES;
    assert!(sets.keep_sequence(&sequence(1), [1].into_iter(), Ending::Whole));
    assert!(!sets.keep_sequence(&sequence(2), std::iter::repeat_n(2, most), Ending::Whole));
    assert!(!sets.keep_sequence(&sequence(3), [3].into_iter(), Ending::Whole));
    assert_eq!((sets.sequences(), sets.omitted_sequences), (&[sequence(1)][..], 2));
    assert_eq!(sets.contents().content(0), [1]);
  }

  #[test]
  fn a_room_that_the_working_memory_or_the_allocator_refuses_leaves_no_charge() {
    let whole = reserved().1.working_memory();
    for limit in [0, 1, whole.checked_div(2).unwrap(), whole.checked_sub(1).unwrap()] {
      let mut budget = Budget::new(&Limits::new().with_working_memory(limit));
      let mut sets = Sets::default();
      assert_eq!(sets.reserve(&mut budget), Err(Limit::WorkingMemory), "{limit}");
      assert_eq!(budget.working_memory(), 0, "{limit}");
      assert!(!sets.keep_sequence(&sequence(1), [1].into_iter(), Ending::Whole));
    }
    let mut budget = Budget::new(&Limits::new().with_working_memory(whole));
    budget.refuse_next_working_reservation();
    assert_eq!(Sets::default().reserve(&mut budget), Err(Limit::WorkingMemory));
    assert_eq!(budget.working_memory(), 0);
    Sets::default().reserve(&mut budget).unwrap();
    assert_eq!(budget.working_memory(), whole);
  }
}
