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

//! A master element that the walk is inside, and which of its children it has met.

use super::checksum::{Checksum, Verdict};
use super::element::{Closed, Element};
use crate::containers::matroska::schema::{Definition, Entry, GLOBAL, ROOT};

/// How often each child of a master element was met, by its place in its group: not at all, once, or twice or more, and
/// of which one the checksum matched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
  /// The children met.
  once: u64,
  /// Those met again.
  again: u64,
  /// Those of which one had a checksum that matched.
  intact: u64,
}

impl Seen {
  /// The bit of the child at `place`.
  fn bit(place: usize) -> u64 {
    u32::try_from(place)
      .ok()
      .and_then(|place| 1_u64.checked_shl(place))
      .unwrap_or_default()
  }

  /// How often the child at `place` was met, 2 for more than twice too.
  pub(super) fn count(&self, place: usize) -> u8 {
    let bit = Seen::bit(place);
    u8::from(self.once & bit != 0).saturating_add(u8::from(self.again & bit != 0))
  }

  /// Counts the child at `place`.
  pub(super) fn add(&mut self, place: usize) {
    let bit = Seen::bit(place);
    self.again |= self.once & bit;
    self.once |= bit;
  }

  /// Whether the checksum of one of the children at `place` matched.
  pub(super) fn is_intact(&self, place: usize) -> bool {
    self.intact & Seen::bit(place) != 0
  }

  /// Takes that the checksum of the child at `place` matched.
  pub(super) fn set_intact(&mut self, place: usize) {
    self.intact |= Seen::bit(place);
  }
}

/// A master element that the walk is inside.
#[derive(Clone, Debug)]
pub(super) struct Open {
  /// Its row of the schema.
  pub(super) definition: &'static Definition,
  /// The place of that row in its group.
  pub(super) place: usize,
  /// Where its header starts.
  pub(super) position: u64,
  /// Where its data end, absent where its size is unknown.
  pub(super) end: Option<u64>,
  /// Whether an element of it was read, after which no `CRC-32` covers it.
  pub(super) has_begun: bool,
  /// Whether damage, a cut or a limit kept the walk from its end.
  pub(super) is_cut: bool,
  /// Its children that were met.
  pub(super) seen: Seen,
  /// Its checksum, where it has one.
  pub(super) checksum: Option<Checksum>,
}

impl Open {
  /// The master element `element`, of which nothing was read yet.
  pub(super) fn new(element: &Element) -> Open {
    Open {
      definition: element.entry.definition,
      place: element.entry.place,
      position: element.position,
      end: element.end,
      has_begun: false,
      is_cut: false,
      seen: Seen::default(),
      checksum: None,
    }
  }

  /// Whether the element met is the first in this one.
  pub(super) fn begin(&mut self) -> bool {
    !std::mem::replace(&mut self.has_begun, true)
  }

  /// Whether the element can stand in this one by its row: as a child, or in another of its own.
  pub(super) fn holds(&self, definition: &Definition) -> bool {
    let own = self.definition.identifier;
    definition.parent == own || (definition.nests_in_itself && definition.identifier == own)
  }

  /// Whether the element ends this one, whose size is unknown (RFC 8794, section 6.2): it is the parent of this one, or
  /// stands beside it, or at the root. One that the schema does not have, a global one and one that can stand in no
  /// parent around here end nothing.
  pub(super) fn ends_at(&self, entry: Option<&Entry>) -> bool {
    self.end.is_none()
      && entry.map(|entry| entry.definition).is_some_and(|next| {
        let around = self.definition.parent;
        next.parent != GLOBAL && (next.parent == ROOT || next.parent == around || next.identifier == around)
      })
  }

  /// What the walk leaves at `end`. A checksum says of the bytes whether they are those that were written, so it asks
  /// for all of them and not for elements in them: damage can be what was written (the review of plan revision 309). It
  /// says nothing of an element that the walk left ahead of its end.
  pub(super) fn close(self, end: u64) -> Closed {
    let is_whole = !self.is_cut;
    let is_at_its_end = is_whole || self.end == Some(end);
    let verdict = |checksum: Checksum| {
      if is_at_its_end {
        checksum.verdict(end)
      } else {
        Verdict::Unread
      }
    };
    Closed {
      identifier: self.definition.identifier,
      position: self.position,
      is_whole,
      verdict: self.checksum.map(verdict),
      seen: self.seen,
    }
  }
}
