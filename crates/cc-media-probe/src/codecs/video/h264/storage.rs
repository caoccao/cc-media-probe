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

//! The parameter sets that the walk of a stream's own data keeps, the first 32 of each kind in storage of a fixed size,
//! the sequence parameter sets with their RBSP while it fits the pool of `contents`, the others counted with their
//! warnings and identifiers (the maintainer's choices at plan Phase 4, task 8, and part 8b; the review of revision
//! 215), and the chroma formats of the sequence parameter sets read, which a picture parameter set's scaling lists
//! depend on (section 7.3.2.2).

use super::contents::{Contents, StandIn};
use super::identifiers::Identifiers;
use super::picture::Picture;
use super::rbsp::Ending;
use super::sequence::Sequence;
use super::warnings::Warnings;
use crate::details::h264::Chroma;
use crate::details::h264::constants::MOST_KEPT_SETS;

/// The parameter sets that the walk keeps and counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sets {
  /// The sequence parameter sets kept, in the order read.
  pub(crate) sequences: [Sequence; MOST_KEPT_SETS],
  /// The sequence parameter sets kept.
  pub(crate) sequence_count: u8,
  /// The picture parameter sets kept, in the order read.
  pub(crate) pictures: [Picture; MOST_KEPT_SETS],
  /// The picture parameter sets kept.
  pub(crate) picture_count: u8,
  /// The sequence parameter sets read and not kept.
  pub(crate) omitted_sequences: u32,
  /// The picture parameter sets read and not kept.
  pub(crate) omitted_pictures: u32,
  /// The chroma formats of the sequence parameter sets read.
  pub(crate) chroma: Chroma,
  /// The warnings of the sets read and not kept, and of the walk's other units read, its first SEI NAL unit and its
  /// first slice (the review of revision 224 of plan Phase 4, task 8).
  pub(crate) warnings: Warnings,
  /// The RBSP of each sequence parameter set kept, or the start of it.
  pub(crate) contents: Contents,
  /// The RBSP of the first sequence parameter set of the buffering-period message's identifier read after it that
  /// stands for an activated set that the walk holds no bytes of (`Activation::compare`; the maintainer's choice at the
  /// review of revision 239 of plan Phase 4, task 8).
  pub(crate) stand_in: Option<StandIn>,
  /// The identifiers of the sequence parameter sets read and not kept.
  pub(crate) omitted_sequence_identifiers: Identifiers,
  /// The identifiers of the picture parameter sets read and not kept.
  pub(crate) omitted_picture_identifiers: Identifiers,
}

impl Sets {
  /// The sequence parameter sets kept.
  pub(crate) fn sequences(&self) -> &[Sequence] {
    self
      .sequences
      .get(..usize::from(self.sequence_count))
      .unwrap_or_default()
  }

  /// The picture parameter sets kept.
  pub(crate) fn pictures(&self) -> &[Picture] {
    self.pictures.get(..usize::from(self.picture_count)).unwrap_or_default()
  }

  /// Keeps `set` with `content`, its RBSP, all of it where its bytes end as a whole unit, as `ending` says, and its
  /// start otherwise, or counts it with its warnings and its identifier where the storage or the pool of contents is
  /// full, and says whether it kept it.
  pub(super) fn keep_sequence(&mut self, set: &Sequence, content: impl Iterator<Item = u8>, ending: Ending) -> bool {
    self.chroma.note(set);
    let index = usize::from(self.sequence_count);
    match self.sequences.get_mut(index) {
      Some(slot) if self.contents.keep(content, ending != Ending::Whole) => {
        *slot = *set;
        self.sequence_count = self.sequence_count.saturating_add(1);
        true
      }
      _ => {
        self.omitted_sequences = self.omitted_sequences.saturating_add(1);
        self.warnings.sequence(set);
        self
          .omitted_sequence_identifiers
          .insert(set.sequence_parameter_set_identifier.map(|identifier| identifier.0));
        false
      }
    }
  }

  /// Keeps `set`, or counts it with its warnings and its identifier where the storage is full.
  pub(crate) fn keep_picture(&mut self, set: Picture) {
    if let Some(slot) = self.pictures.get_mut(usize::from(self.picture_count)) {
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
