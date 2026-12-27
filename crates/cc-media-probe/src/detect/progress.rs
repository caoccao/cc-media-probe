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

//! What the rules keep between the passes of detection (`docs/design/detection.md` section 5.1), a small fixed state
//! that needs no buffer: each walk resumes where its last pass stopped, so that a pass judges only the bytes that the
//! last one added, as the maintainer chose at the third review of the proposal, which read 1,000 leading boxes in
//! memory walked again from the first box at each of 1,004 passes; and a rule that the bytes read ruled out stays
//! ruled out, as the maintainer chose at the fourth review, since more bytes cannot undo what they contradict. The
//! walks are the ISO walk of the top-level boxes, which the rules of the family share, the scan of a brand box's
//! brands, which they share too, and the walk of the EBML header's children up to the `DocType` that a rule wants.
//! The review of the task's first part read the brands scanned from the major brand at each pass, so that an `ftyp`
//! box of 4,000 unknown brands, which bytes in memory deliver one brand a pass, took about 14 times as long as one
//! of 1,000.
//!
//! The runs of the weak signatures are judged again from their first unit at each pass, a few headers, as the
//! maintainer chose before the task's second part, and what has no bound keeps its place: the search of a NAL unit for
//! its end and the zero bytes before a start code, which the three NAL-unit rules share. The spike searched a unit
//! from its first byte at each pass, so that a sequence parameter set before 16,000 bytes without a start code took
//! 1,995 reads, one each eight bytes, and three times as long for each doubling.
//!
//! The text rules of the task's third part keep the place of every scan that has no bound, as the maintainer chose
//! for them before the second part: a run of characters of a class, the search of a processing instruction, a comment
//! or a markup declaration for its end, a SubRip cue's lines of text, and the productions of an XML prolog and of its
//! internal subset. The spike read each text from its first character at each pass.
//!
//! The walks keep their places in a fixed number of slots; a walk that finds none free takes the one used least
//! recently, so that the places of the scans that the text rules passed give way to those that they still use, and
//! a walk whose place was given up walks again from its start, which costs time alone.

use std::cell::Cell;

use super::constants::common::{RESUME_SLOTS, RULE_BITS};
use super::rules::text::scans::Scan;

/// A rule of detection: an entry's or a family's, by its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RuleKey {
  /// The rule of the entry at this index of the inventory.
  Entry(usize),
  /// The rule of the family at this index.
  Family(usize),
}

impl RuleKey {
  /// The bit of the rule in the set of the rules ruled out: the entries' first, then the families'.
  fn bit(self) -> Option<u64> {
    let position = match self {
      RuleKey::Entry(index) => index,
      RuleKey::Family(index) => super::inventory::INVENTORY.len().checked_add(index)?,
    };
    u32::try_from(position)
      .ok()
      .filter(|position| *position < RULE_BITS)
      .and_then(|position| 1_u64.checked_shl(position))
  }
}

/// A walk that resumes where its last pass stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Walker {
  /// The ISO walk of the top-level boxes, which the rules of the family share.
  Boxes,
  /// The scan of a brand box's brands, past those that name no format, which the rules of the family share.
  Brands,
  /// The walk of the EBML header's children up to the `DocType` that a rule wants, which needs room for it.
  Header(&'static [u8]),
  /// The search of a NAL unit's bytes for its end, from the unit's first byte, which the NAL-unit rules share.
  Search,
  /// The zero bytes from a start, which a NAL-unit stream's leading zero bytes and those after a unit are.
  Zeros,
  /// The characters of a class from a start.
  Characters(Scan),
  /// The search of a processing instruction's characters for its end, these characters.
  Until(&'static [u8]),
  /// The search of a comment's characters for its end.
  Comment,
  /// The search of a markup declaration's characters after its keyword for the `>` that no literal holds.
  Declaration,
  /// The lines of a SubRip cue's text, from its first.
  Cue,
  /// The productions of an XML prolog, before the root's start tag, and whether a document type declaration was
  /// among those passed.
  Prolog(bool),
  /// The declarations of a document type declaration's internal subset.
  Subset,
}

/// Where a walk from a start resumes: the walk, its start, and the offset from that start of the first box or element
/// that it has not passed yet.
type Resume = (Walker, usize, usize);

/// The progress of the rules.
#[derive(Debug, Default)]
pub(crate) struct Progress {
  /// The walks that resume, a slot each, with when each was last used; a walk that finds no free slot takes the one
  /// used least recently.
  resumes: [Cell<Option<(Resume, u64)>>; RESUME_SLOTS],
  /// The uses of the slots so far, which date each use.
  uses: Cell<u64>,
  /// The rules that the bytes read ruled out, a bit each.
  ruled_out: Cell<u64>,
  /// The boxes and elements that the walks visited, and the bytes that the scans examined.
  visits: Cell<u64>,
}

impl Progress {
  /// The offset, from `start`, at which `walker` from `start` resumes: the first box or element that it has not
  /// passed.
  pub(crate) fn resume(&self, walker: Walker, start: usize) -> usize {
    let found = self.resumes.iter().find_map(|slot| {
      let ((kept, from, at), _) = slot.get()?;
      (kept == walker && from == start).then_some((slot, at))
    });
    found.map_or(0, |(slot, at)| {
      slot.set(Some(((walker, start, at), self.used())));
      at
    })
  }

  /// Keeps that `walker` from `start` passed every box or element before the offset `at` from it.
  pub(crate) fn keep(&self, walker: Walker, start: usize, at: usize) {
    let own = |((kept, from, _), _): (Resume, u64)| kept == walker && from == start;
    // The walk's own slot first, then a free one, then the one used least recently.
    let chosen = self.resumes.iter().min_by_key(|slot| {
      let held = slot.get();
      (!held.is_some_and(own), held.map(|(_, used)| used))
    });
    let passed = chosen
      .and_then(Cell::get)
      .filter(|held| own(*held))
      .map_or(at, |((_, _, passed), _)| passed.max(at));
    let used = self.used();
    let Some(slot) = chosen else { return };
    slot.set(Some(((walker, start, passed), used)));
  }

  /// The date of a use of a slot, later than every use before it.
  fn used(&self) -> u64 {
    let now = self.uses.get().saturating_add(1);
    self.uses.set(now);
    now
  }

  /// Keeps that the bytes read ruled `rule` out.
  pub(crate) fn rule_out(&self, rule: RuleKey) {
    if let Some(bit) = rule.bit() {
      self.ruled_out.set(self.ruled_out.get() | bit);
    }
  }

  /// Whether the bytes read ruled `rule` out in an earlier judgment.
  pub(crate) fn is_ruled_out(&self, rule: RuleKey) -> bool {
    rule.bit().is_some_and(|bit| self.ruled_out.get() & bit != 0)
  }

  /// Counts a box or an element that a walk visited.
  pub(crate) fn visit(&self) {
    self.visits.set(self.visits.get().saturating_add(1));
  }

  /// Counts `count` bytes that a scan examined.
  pub(crate) fn scan(&self, count: usize) {
    self
      .visits
      .set(self.visits.get().saturating_add(crate::utilities::widen(count)));
  }

  /// The boxes and elements that the walks visited, and the bytes that the scans examined.
  #[cfg(test)]
  pub(crate) fn visits(&self) -> u64 {
    self.visits.get()
  }
}
