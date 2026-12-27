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

//! The parameter sets of one kind that the details list, as the rules of the details hold them (R36).

use crate::details::Shape;

/// The sets of one kind: the shape of each set kept, the sets omitted, and the most that the details keep.
pub(crate) struct ListedSets {
  /// The shapes of the sets kept, in the order read.
  pub(crate) shapes: Vec<Shape>,
  /// The sets omitted.
  pub(crate) omitted: Option<u32>,
  /// The most sets that the details keep.
  pub(crate) most: usize,
}

impl ListedSets {
  /// Whether the sets stand: as many as the details keep, one omitted, counted only where one was, beside as many, all
  /// of them whole, since it was read after them, and each whole but the last, which can be cut, malformed, or, where
  /// its first bytes already break the syntax of a NAL unit, without any field.
  pub(crate) fn stand(&self) -> bool {
    let whole = |shape: &Shape| *shape == Shape::Complete;
    let last = self.shapes.last().is_none_or(|shape| *shape != Shape::Invalid);
    let full = self.shapes.len() == self.most && self.shapes.last().is_none_or(whole);
    self.shapes.len() <= self.most
      && self.omitted.is_none_or(|omitted| omitted > 0 && full)
      && self.shapes.iter().rev().skip(1).all(whole)
      && last
  }
}
