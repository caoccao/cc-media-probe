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

//! `Cursor`, the walker's position and the ranges that it moved past without reading them since the last header
//! read, each a `Skipped`; `OpenList`, one list that the walk is inside, which the walk's explicit stack holds (plan
//! section 7.6: no input-driven recursion); `Header`, what the read of an element's header gives; `Ending`, where
//! the input ended past the skipped ranges; and `Action`, what an element asks of the walker. The skipped ranges are
//! a contiguous buffer of working memory, which grows with the lists that the walk leaves at once (plan section
//! 7.5).

use crate::Limit;
use crate::input::{Budget, Refusal, Room};
use crate::toy::element::Element;

/// What the read of an element's header gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Header {
  /// The element.
  Element(Element),
  /// The cursor has moved out of a list that the element overran: read the element where it now stands.
  Moved,
  /// The walk is over.
  Ended,
  /// The input gave nothing at the header's position, which the cursor reached past ranges that it did not read:
  /// find the range that the input ends inside, if any, to tell a clean end from a jump past the end.
  Confirm,
}

/// Where the input ended, past the ranges that the cursor skipped, once a read at the cursor gave nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
  /// Exactly at the cursor: every skipped range is there.
  Exactly,
  /// Inside this range, the first whose last byte is not there.
  Inside(Skipped),
  /// The walk cannot tell: a limit refused the read of a range's last byte.
  Limited(Refusal),
}

/// What an element asks of the walker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
  /// Nothing: go to the next element.
  Skip,
  /// The cursor has moved, into a list or out of one: read the element where it now stands.
  Moved,
  /// Read the element's whole body, which is short.
  Body,
  /// Read the packet's stream number.
  Packet,
  /// Follow the title reference.
  Reference,
  /// Inflate the stream declarations of a compressed element.
  #[cfg(feature = "zlib")]
  Declarations,
}

/// One open list: where its element starts and where its body ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OpenList {
  /// The position of the list's element.
  pub(crate) position: u64,
  /// The end of its body.
  pub(crate) end: u64,
}

/// A range that the cursor moved past, up to `end`, which it may not have read: where the input ends inside it,
/// `element` is truncated where one is given, and `list` too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Skipped {
  /// The end of the range.
  pub(crate) end: u64,
  /// The element whose body the range ends, or none for a list's rest.
  pub(crate) element: Option<u64>,
  /// The innermost list that holds the range: the element's, or the list whose rest the range is.
  pub(crate) list: Option<u64>,
}

/// The position of the next element, and the ranges that the cursor moved past since the last header was read, in
/// file order. They are at most the element just handled and a rest of each open list, and a read that finds
/// nothing where the cursor stands tells by them what the input ends inside. The lists that hold the position are
/// the walk's stack.
#[derive(Debug, Default)]
pub(crate) struct Cursor {
  position: u64,
  skipped: Vec<Skipped>,
}

impl Cursor {
  /// A cursor at `position`, the first element.
  pub(crate) fn new(position: u64) -> Cursor {
    let blank = Cursor::default();
    Cursor { position, ..blank }
  }

  /// The position of the next element.
  pub(crate) fn position(&self) -> u64 {
    self.position
  }

  /// The ranges that the cursor moved past since the last header was read, in file order.
  pub(crate) fn skipped(&self) -> &[Skipped] {
    &self.skipped
  }

  /// Forgets the ranges moved past, once a header after them was read whole.
  pub(crate) fn forget_skipped(&mut self) {
    self.skipped.clear();
  }

  /// Moves into a list whose body starts at `body_start`.
  pub(crate) fn enter(&mut self, body_start: u64) {
    self.position = body_start;
  }

  /// Moves past the rest of `list`, which is skipped, or names the working memory that cannot keep the range.
  pub(crate) fn leave(&mut self, budget: &mut Budget, room: &mut dyn Room, list: OpenList) -> Result<(), Limit> {
    let rest = Skipped {
      end: list.end,
      element: None,
      list: Some(list.position),
    };
    self.move_past(budget, room, rest)
  }

  /// Moves past `element`, the element just handled, to its end, inside the innermost open list at `list`, or
  /// names the working memory that cannot keep the range.
  pub(crate) fn advance(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    element: &Element,
    list: Option<u64>,
  ) -> Result<(), Limit> {
    let body = Skipped {
      end: element.body_end,
      element: Some(element.position),
      list,
    };
    self.move_past(budget, room, body)
  }

  /// Moves to the end of `range`, which is kept, a buffer that the walk requires.
  fn move_past(&mut self, budget: &mut Budget, room: &mut dyn Room, range: Skipped) -> Result<(), Limit> {
    self.position = range.end;
    let skipped = &mut self.skipped;
    budget.require(Some(room), |budget| budget.try_reserve_one(skipped))?;
    self.skipped.push(range);
    Ok(())
  }

  /// Releases the skipped ranges' storage and returns its charge.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    budget.free(std::mem::take(&mut self.skipped));
  }
}
