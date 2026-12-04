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
//! memory walked again from the first box at each of 1,004 passes, and counts the boxes that the walks visit.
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

/// The progress of the rules.
#[derive(Debug, Default)]
pub struct Progress {
  /// For each start of a walk, the offset from it of the first box that the walk has not passed yet.
  resumes: RefCell<Vec<(usize, usize)>>,
  /// The rules that the bytes read ruled out.
  ruled_out: RefCell<Vec<RuleKey>>,
  /// The boxes that the walks visited.
  visits: Cell<usize>,
  /// The bytes that the text rules converted.
  converted: Cell<usize>,
}

impl Progress {
  /// The offset, from `start`, at which the walk from `start` resumes: the first box that it has not passed.
  #[must_use]
  pub fn resume(&self, start: usize) -> usize {
    self
      .resumes
      .borrow()
      .iter()
      .find(|(from, _)| *from == start)
      .map_or(0, |(_, at)| *at)
  }

  /// Keeps that the walk from `start` passed every box before the offset `at` from it.
  pub fn keep(&self, start: usize, at: usize) {
    let mut resumes = self.resumes.borrow_mut();
    match resumes.iter_mut().find(|(from, _)| *from == start) {
      Some(kept) => kept.1 = kept.1.max(at),
      None => resumes.push((start, at)),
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

  /// Counts a box that a walk visited.
  pub fn visit(&self) {
    self.visits.set(self.visits.get().saturating_add(1));
  }

  /// The boxes that the walks visited.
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
