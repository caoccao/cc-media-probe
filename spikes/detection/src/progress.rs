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

//! What the rules keep between the passes of detection, as the maintainer chose at the third review of the proposal:
//! each rule resumes where its last pass stopped, a small fixed state, so that a pass judges only the bytes that the
//! last one added (section 5.1). The spike keeps the ISO walk's, the review's case, which read 1,000 leading boxes in
//! memory walked again from the first box at each of 1,004 passes, and the walk of the EBML header's children, which
//! the seventh review's sibling read walked again from the first child at each pass, 8,000 children from a
//! forward-only source taking 1.1 seconds and four times as long for each doubling. It counts the boxes and elements
//! that the walks visit, and the boxes, chunks and elements that the validation checks of section 10 visit, which
//! resume where they stopped, as the seventh review asked.
//!
//! A rule that the bytes read ruled out stays ruled out, as the maintainer chose at the fourth review of the proposal,
//! which counted 24,261,738 bytes that the text rules converted over 1,000 leading boxes of eight bytes, and four
//! times as many over 2,000, every one of them for a rule that the first box had ruled out: a pass judges it no more.
//! The bytes that the text rules convert are counted beside the boxes, so that the work of every pass shows.

use std::cell::{Cell, RefCell};

/// A rule of detection: an entry's or a family's, by its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleKey {
  /// The rule of the entry at this index of the inventory.
  Entry(usize),
  /// The rule of the family at this index.
  Family(usize),
}

/// A walk that resumes where its last pass stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walker {
  /// The ISO walk of the top-level boxes, which the rules of the family share.
  Boxes,
  /// The walk of the EBML header's children up to the `DocType` that a rule wants, which needs room for it.
  Header(&'static [u8]),
}

/// The progress of the rules.
#[derive(Debug, Default)]
pub struct Progress {
  /// For each walk and its start, the offset from that start of the first box or element that the walk has not
  /// passed yet.
  resumes: RefCell<Vec<(Walker, usize, usize)>>,
  /// The rules that the bytes read ruled out.
  ruled_out: RefCell<Vec<RuleKey>>,
  /// The boxes, chunks and elements that the walks and the checks visited.
  visits: Cell<usize>,
  /// The bytes that the text rules converted.
  converted: Cell<usize>,
}

impl Progress {
  /// The offset, from `start`, at which `walker` from `start` resumes: the first box or element that it has not
  /// passed.
  #[must_use]
  pub fn resume(&self, walker: Walker, start: usize) -> usize {
    self
      .resumes
      .borrow()
      .iter()
      .find(|(kept, from, _)| *kept == walker && *from == start)
      .map_or(0, |(_, _, at)| *at)
  }

  /// Keeps that `walker` from `start` passed every box or element before the offset `at` from it.
  pub fn keep(&self, walker: Walker, start: usize, at: usize) {
    let mut resumes = self.resumes.borrow_mut();
    match resumes
      .iter_mut()
      .find(|(kept, from, _)| *kept == walker && *from == start)
    {
      Some(kept) => kept.2 = kept.2.max(at),
      None => resumes.push((walker, start, at)),
    }
  }

  /// Keeps that the bytes read ruled `rule` out.
  pub fn rule_out(&self, rule: RuleKey) {
    let mut ruled_out = self.ruled_out.borrow_mut();
    if !ruled_out.contains(&rule) {
      ruled_out.push(rule);
    }
  }

  /// Whether the bytes read ruled `rule` out in an earlier judgment.
  #[must_use]
  pub fn is_ruled_out(&self, rule: RuleKey) -> bool {
    self.ruled_out.borrow().contains(&rule)
  }

  /// The rules that the bytes read ruled out, in the order that they were.
  #[must_use]
  pub fn ruled_out(&self) -> Vec<RuleKey> {
    self.ruled_out.borrow().clone()
  }

  /// Counts a box, a chunk or an element that a walk or a check visited.
  pub fn visit(&self) {
    self.visits.set(self.visits.get().saturating_add(1));
  }

  /// The boxes, chunks and elements that the walks and the checks visited.
  #[must_use]
  pub fn visits(&self) -> usize {
    self.visits.get()
  }

  /// Counts `count` bytes that a text rule converted.
  pub fn convert(&self, count: usize) {
    self.converted.set(self.converted.get().saturating_add(count));
  }

  /// The bytes that the text rules converted.
  #[must_use]
  pub fn converted(&self) -> usize {
    self.converted.get()
  }
}
