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
//! the others counted with their warnings (the maintainer's choice at plan Phase 4, task 8; the review of revision 215),
//! and the chroma formats of the sequence parameter sets read, which a picture parameter set's scaling lists depend on
//! (section 7.3.2.2).

use super::picture::Picture;
use super::sequence::Sequence;
use super::warnings::Warnings;
use crate::details::h264::constants::FOUR_FOUR_FOUR;
use crate::details::h264::constants::{MOST_KEPT_SETS, SEQUENCE_IDENTIFIERS};

/// Whether the sequence parameter set of each identifier of 0 to 31 read last is 4:4:4, one bit for each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Chroma {
  /// The identifiers of the sets read.
  known: u32,
  /// The identifiers of the sets read that are 4:4:4.
  four_four_four: u32,
}

impl Chroma {
  /// No set read: the chroma format of a record that a sample's walk does not know.
  pub(crate) const fn unknown() -> Self {
    Self {
      known: 0,
      four_four_four: 0,
    }
  }

  /// Whether the set of `identifier` read last is 4:4:4, where one was read.
  pub(crate) fn of(self, identifier: u32) -> Option<bool> {
    let bit = 1_u32.checked_shl(identifier)?;
    (self.known & bit != 0).then_some(self.four_four_four & bit != 0)
  }

  /// Notes the chroma format of `set`, read whole, by its identifier; one beyond 31 names no set.
  pub(crate) fn note(&mut self, set: &Sequence) {
    let Some(identifier) = set.sequence_parameter_set_identifier.map(|identifier| identifier.0) else {
      return;
    };
    if identifier >= SEQUENCE_IDENTIFIERS {
      return;
    }
    let bit = 1_u32.wrapping_shl(identifier);
    self.known |= bit;
    if set.chroma_format_indication == Some(FOUR_FOUR_FOUR) {
      self.four_four_four |= bit;
    } else {
      self.four_four_four &= !bit;
    }
  }
}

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
  /// The warnings of the sets read and not kept.
  pub(crate) warnings: Warnings,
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

  /// Keeps `set`, or counts it with its warnings where the storage is full.
  pub(crate) fn keep_sequence(&mut self, set: &Sequence) {
    self.chroma.note(set);
    if let Some(slot) = self.sequences.get_mut(usize::from(self.sequence_count)) {
      *slot = *set;
      self.sequence_count = self.sequence_count.saturating_add(1);
    } else {
      self.omitted_sequences = self.omitted_sequences.saturating_add(1);
      self.warnings.sequence(set);
    }
  }

  /// Keeps `set`, or counts it with its warnings where the storage is full.
  pub(crate) fn keep_picture(&mut self, set: Picture) {
    if let Some(slot) = self.pictures.get_mut(usize::from(self.picture_count)) {
      *slot = set;
      self.picture_count = self.picture_count.saturating_add(1);
    } else {
      self.omitted_pictures = self.omitted_pictures.saturating_add(1);
      self.warnings.picture(&set);
    }
  }
}
