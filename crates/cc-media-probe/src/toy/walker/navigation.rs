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

//! How the walk moves through the file (`docs/design/toy-format.md` section 2.4): to the next element's header,
//! out of the lists that end there, past an element, and where a header read ends the walk, at the input's end, at
//! a damaged structure or where a limit refused the read. Plain code; the traversal makes the reads.
//!
//! Where the walk finds why a part falls short and a diagnostic of it, it records the reason first, so that a
//! diagnostic that the walk's storage cannot hold, which ends the walk with the working memory named, never takes
//! the place of the cause that the walk observed, as the review of plan Phase 3, task 7, found.

use super::constants::{ELEMENT_WORK, WALKED_PARTS};
use super::cursor::{Cursor, Ending, Header};
use super::findings::FindingKind;
use super::state::Walk;
use crate::completeness::{Part, Reason, ReasonKind};
use crate::input::{Filled, Room, Rooms};
use crate::toy::constants::ELEMENT_HEADER_LENGTH;
use crate::toy::element::Element;
use crate::utilities::widen;

impl Walk {
  /// Records that a range that `parts` need, read for the element at `offset`, has left a forward-only input's
  /// window (D9).
  pub(crate) fn unavailable(&mut self, room: &mut dyn Room, offset: u64, parts: &[Part]) {
    self.fall_short(room, parts, &Reason::of_kind(ReasonKind::RangeUnavailable));
    self.diagnose(room, offset, FindingKind::RangeUnavailable, None);
  }

  /// Records that a read for the element at `element` gave less than the whole range, as `filled` says, which ends
  /// the walk: the input ended inside the element, the range has left a forward-only input's window, which no read
  /// of the walk ahead of the window meets, or a limit refused the rest, so every part that the walk finds lacks what
  /// follows. A limit leaves the element unread, not damaged, so it gives no diagnostic.
  pub(crate) fn cut_short(&mut self, room: &mut dyn Room, element: u64, filled: Filled) {
    match filled {
      Filled::Unavailable(_) => {
        self.stop(&WALKED_PARTS, &Reason::of_kind(ReasonKind::RangeUnavailable));
        self.diagnose(room, element, FindingKind::RangeUnavailable, None);
      }
      Filled::Limited(_, refused) => self.stop(&WALKED_PARTS, &Reason::exhausted(refused.refusal.limit())),
      Filled::Complete | Filled::End(_) => self.input_ended(room, Some(element)),
    }
  }

  /// Records that the walk's structure was damaged where `offset` starts, so that every part that it finds may lack
  /// what the skipped bytes held.
  pub(crate) fn damaged(&mut self, room: &mut dyn Room, offset: u64, kind: FindingKind) {
    self.fall_short(room, &WALKED_PARTS, &Reason::of_kind(ReasonKind::DamagedStructure));
    self.diagnose(room, offset, kind, None);
  }

  /// The position of the next element header, after leaving every list that ends there and every list whose rest
  /// is too short for a header, which is damaged: no header read reaches past its list. The cursor keeps each rest
  /// that it skipped, which the input may end inside. A list is entered only where it ends within the list around
  /// it, so the lists that end at the position are the innermost ones.
  pub(crate) fn next_header(&mut self, room: &mut dyn Room, cursor: &mut Cursor) -> u64 {
    loop {
      let position = cursor.position();
      let still_open = self.lists.partition_point(|list| list.end > position);
      self.lists.truncate(still_open);
      let header_length = widen(ELEMENT_HEADER_LENGTH);
      match self.lists.last() {
        Some(list) if list.end.saturating_sub(position) < header_length => {
          self.damaged(room, position, FindingKind::ElementOverrunsParent);
          self.leave(room, cursor);
        }
        _ => return position,
      }
    }
  }

  /// Leaves the innermost list, whose rest is skipped; a cursor that cannot keep the rest ends the walk.
  pub(crate) fn leave(&mut self, room: &mut dyn Room, cursor: &mut Cursor) {
    if let Some(list) = self.lists.pop()
      && cursor
        .leave(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), list)
        .is_err()
    {
      self.out_of_memory();
    }
  }

  /// Moves the cursor past `element`, the element just handled, inside the innermost open list; a cursor that cannot
  /// keep the range ends the walk.
  pub(crate) fn advance(&mut self, room: &mut dyn Room, cursor: &mut Cursor, element: &Element) {
    let list = self.innermost_list();
    if cursor
      .advance(
        &mut self.budget,
        &mut Rooms::new(room, &mut self.shortfalls),
        element,
        list,
      )
      .is_err()
    {
      self.out_of_memory();
    }
  }

  /// The position of the innermost open list, if any.
  fn innermost_list(&self) -> Option<u64> {
    self.lists.last().map(|list| list.position)
  }

  /// What a read of an element's header at `position` gives: the element, the end of the walk at a truncated
  /// element, a limit or the work units' limit, or the end of the input there. An element costs a work unit once its
  /// header is read, so an allowance of exactly the elements present completes the walk. A read that gives nothing
  /// ends the input cleanly only where `delivered_before` says that the byte before `position` was delivered;
  /// otherwise the walker reads the ranges that the cursor skipped to tell a clean end from a jump past it.
  pub(crate) fn element(
    &mut self,
    room: &mut dyn Room,
    cursor: &mut Cursor,
    filled: Filled,
    header: [u8; ELEMENT_HEADER_LENGTH],
    delivered_before: bool,
  ) -> Header {
    let position = cursor.position();
    match filled {
      Filled::Complete => {
        cursor.forget_skipped();
        if let Err(limit) = self.budget.charge_work(ELEMENT_WORK) {
          self.header_stop = Some(position);
          self.stop(&WALKED_PARTS, &Reason::exhausted(limit));
          return Header::Ended;
        }
        #[cfg(not(feature = "zlib"))]
        if self.holds_compressed_inventory(position, header) {
          return Header::Ended;
        }
        self.shortfalls.reach_inventory(&mut self.budget);
        if let Some(element) = Element::parse(position, header) {
          return Header::Element(element);
        }
        self.damaged(room, position, FindingKind::ElementOverrunsParent);
        if self.lists.is_empty() {
          return Header::Ended;
        }
        self.leave(room, cursor);
        Header::Moved
      }
      Filled::End(0) if delivered_before => {
        self.header_stop = Some(position);
        self.input_ended(room, None);
        Header::Ended
      }
      Filled::End(0) => Header::Confirm,
      Filled::Limited(_, refused) => {
        self.header_stop = Some(refused.position);
        self.cut_short(room, position, filled);
        Header::Ended
      }
      Filled::End(count) | Filled::Unavailable(count) => {
        self.header_stop = Some(position.saturating_add(widen(count)));
        self.cut_short(room, position, filled);
        Header::Ended
      }
    }
  }

  /// Whether the element whose header `header` was read at `position`, before the stream inventory, holds compressed
  /// declarations, which ends the walk without the `zlib` feature: a file whose first element is a `ZDCL` keeps its
  /// stream inventory there, as a compressed movie box holds every track, so no stream can be enumerated, and the probe
  /// ends with the error of kind `FeatureDisabled`, at the element (`docs/design/toy-format.md` section 5).
  #[cfg(not(feature = "zlib"))]
  fn holds_compressed_inventory(&mut self, position: u64, header: [u8; ELEMENT_HEADER_LENGTH]) -> bool {
    let compressed = header.starts_with(&crate::toy::constants::COMPRESSED_DECLARATIONS_CODE);
    if self.shortfalls.reached_inventory() || !compressed {
      return false;
    }
    self.header_stop = Some(position);
    let disabled = Reason::feature_disabled(crate::completeness::Feature::Zlib);
    self.stop(&WALKED_PARTS, &disabled);
    true
  }

  /// Takes in where the input ended, past the ranges that the cursor skipped, which ends the walk: inside the first
  /// whose last byte is not there, whose element is truncated, with the innermost list that holds it, or else the
  /// list whose rest it is, alone; exactly at the position where every range is there; or nowhere that the walk can
  /// tell, where a limit refused a read of a range's last byte.
  pub(crate) fn confirm_end(&mut self, room: &mut dyn Room, ending: Ending) {
    match ending {
      Ending::Inside(range) => self.truncated(room, range.element, range.list),
      Ending::Exactly => self.input_ended(room, None),
      Ending::Limited(refusal) => self.stop(&WALKED_PARTS, &Reason::exhausted(refusal.limit())),
    }
  }

  /// The input ended: inside the element at `element` where one is given, which is truncated, and inside the
  /// innermost open list, which is truncated too.
  pub(crate) fn input_ended(&mut self, room: &mut dyn Room, element: Option<u64>) {
    let list = self.innermost_list();
    self.truncated(room, element, list);
  }

  /// The input ended inside the element at `element` and the list at `list`, where each is given, which are
  /// truncated, and the walk with it. A walk that ends inside either leaves bytes unread, and so does one that ends
  /// before the stream inventory, whose first element is missing.
  fn truncated(&mut self, room: &mut dyn Room, element: Option<u64>, list: Option<u64>) {
    if element.is_some() || list.is_some() || !self.shortfalls.reached_inventory() {
      self.stop(&WALKED_PARTS, &Reason::of_kind(ReasonKind::TruncatedInput));
    }
    if let Some(position) = element {
      self.diagnose(room, position, FindingKind::TruncatedElement, None);
    }
    if let Some(position) = list.filter(|list| Some(*list) != element) {
      self.diagnose(room, position, FindingKind::TruncatedElement, None);
    }
  }
}
