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

//! A run of consecutive units of a weak signature (`docs/design/detection.md` sections 5.3 and 6), the level that it
//! reaches, and the least length of the input that decides it where the bytes read cut it short, as the maintainer
//! chose before the proposal: the full run is `High`;
//! a run that the input's end cut short is `Medium` after two whole units or more and `Low` after one; a run that a
//! limit or the pinned prefix cut short waits for more bytes, as does a run that anything cut short before its first
//! whole unit. A unit counts once its header is valid and the input holds it whole, except the run's last, which counts
//! with its header alone. A unit is whole where the input holds it, which the input's length shows where detection
//! knows it, though detection read no byte of its body, as on a seekable source, and otherwise the unit's last byte,
//! which detection reads: the review of the second part's fixes read a PGS segment that declares 65,536 bytes, in an
//! input of 25 through a source that states no length, wait for a limit where no limit refused a read, as the bytes
//! held from the input's start ended at the 25th, and so did a whole segment read in short reads.
//!
//! The length that decides is the least that the bytes read allow, as the toy format's detection gives it: each unit
//! not yet read at the least length that a unit of the run can have. Where the input's end cut the run, an input that
//! ends where its first whole unit does decides; where a limit or the pinned prefix did, the run decides only whole, so
//! that a run of fixed-size units, such as transport packets, asks for exactly the length at which it is identified
//! (the review of the G3.5 proposal, which read 192 asked of a 188-byte packet whose run decides at 756).
//!
//! A unit cut short waits for the reason of the first byte that its header lacked, as the third review of the
//! proposal asked, which read a 192-byte source packet's next header past the input's end wait for a limit in
//! memory, where detection had not read the timestamp before it; and a run that must hold a unit of some kind is ruled
//! out once its last unit is known to be of another and none before it was.
//!
//! Where the input's end ended a unit that the bytes which end a unit, such as the next start code, would otherwise
//! end, a later unit needs those bytes before its own, as the fourth review of the proposal asked, which read one
//! video parameter set of H.265 at the input's end ask for its next unit's header alone. And a rule narrows the bytes
//! that count the run's last unit, as it narrows its least unit, once the units read fix them, as TrueHD's substream
//! count does.
//!
//! A run is judged again from its first unit at each pass, as the maintainer chose on 2026-12-06, before the second
//! part of plan Phase 3, task 18: its units are few, six at most, and a unit's header is read where the unit before it
//! ends, so a pass reads a bounded number of headers. What has no bound, the search of a NAL unit for its end and the zero bytes
//! before a start code, keeps its place between passes instead (`rules::annex_b`), so that a pass judges only the
//! bytes that the last one added (section 5.1).

use std::cell::Cell;

use super::evaluation::Evaluation;
use super::held::Cut;
use super::level::Level;
use super::view::{View, sum};

/// What one unit of a run is, read at its offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
  /// A valid unit of this many bytes, the next one starting after them.
  Valid(usize),
  /// The bytes rule the unit out.
  Invalid,
  /// The unit needs `header` bytes from its offset before its header can be judged, and is at least `least` bytes
  /// long, which the fields read allow, their bytes lacked taken as zeros; `least` is never below `header`.
  Short {
    /// The bytes that its header needs.
    header: usize,
    /// The least length of the unit.
    least: usize,
  },
}

impl Unit {
  /// A unit whose header needs `header` bytes, which fix nothing of its length yet.
  #[must_use]
  pub(crate) fn short(header: usize) -> Unit {
    Unit::Short { header, least: header }
  }

  /// A unit whose header needs `header` bytes and that is at least `least` bytes long.
  #[must_use]
  pub(crate) fn short_of(header: usize, least: usize) -> Unit {
    Unit::Short {
      header,
      least: least.max(header),
    }
  }

  /// The unit of either of two syntaxes that the bytes at one offset may have: a valid one first, then one that waits,
  /// and invalid only where both are.
  #[must_use]
  pub(crate) fn either(first: Unit, second: Unit) -> Unit {
    match (first, second) {
      (Unit::Valid(length), _) | (_, Unit::Valid(length)) => Unit::Valid(length),
      (
        Unit::Short {
          header: first,
          least: first_least,
        },
        Unit::Short {
          header: second,
          least: second_least,
        },
      ) => Unit::Short {
        header: first.min(second),
        least: first_least.min(second_least),
      },
      (short @ Unit::Short { .. }, Unit::Invalid) | (Unit::Invalid, short @ Unit::Short { .. }) => short,
      (Unit::Invalid, Unit::Invalid) => Unit::Invalid,
    }
  }
}

/// The shape of a format's run: how many units it needs, the least length of a unit, and the bytes that count its last.
pub(crate) struct Shape {
  required: usize,
  smallest: Cell<usize>,
  ending: Option<usize>,
  last: Cell<usize>,
  requires: bool,
  possible_from: usize,
  held: Cell<Option<usize>>,
  other: Cell<Option<usize>>,
  unterminated: Cell<Option<(usize, usize)>>,
}

impl Shape {
  /// A run of `required` units, each of at least `smallest` bytes, whose last counts once `last` bytes of it are read.
  #[must_use]
  pub(crate) fn new(required: usize, smallest: usize, last: usize) -> Self {
    Self {
      required,
      smallest: Cell::new(smallest),
      ending: None,
      last: Cell::new(last),
      requires: false,
      possible_from: 0,
      held: Cell::new(None),
      other: Cell::new(None),
      unterminated: Cell::new(None),
    }
  }

  /// The same run, which must hold a unit of some kind, such as a sequence parameter set.
  #[must_use]
  pub(crate) fn requiring(mut self) -> Self {
    self.requires = true;
    self
  }

  /// The same run, whose unit of that kind can stand no earlier than at `index`, as AV1's sequence header follows its
  /// temporal delimiter.
  #[must_use]
  pub(crate) fn requiring_from(mut self, index: usize) -> Self {
    self.requires = true;
    self.possible_from = index;
    self
  }

  /// The same run, whose unit the input's end can end after `ending` bytes, as it ends a NAL unit.
  #[must_use]
  pub(crate) fn ended_by_the_input(mut self, ending: usize) -> Self {
    self.ending = Some(ending);
    self
  }

  /// Records that the unit at `index` is of the kind that the run must hold.
  pub(crate) fn hold(&self, index: usize) {
    if self.held.get().is_none() {
      self.held.set(Some(index));
    }
  }

  /// Records that the unit at `index` is known to be of another kind than the one that the run must hold, though it
  /// may be cut short, as an OBU whose type is read before its size.
  pub(crate) fn other(&self, index: usize) {
    self.other.set(Some(index));
  }

  /// Whether the unit at `index` is known to be of another kind.
  fn is_other(&self, index: usize) -> bool {
    self.other.get() == Some(index)
  }

  /// Records that the input's end ended the unit at `index` where the bytes that end a unit would otherwise, so that
  /// the next unit needs `lead` bytes of them first, those that the unit's last bytes do not begin.
  pub(crate) fn unterminated(&self, index: usize, lead: usize) {
    self.unterminated.set(Some((index, lead)));
  }

  /// The bytes that the unit at `index` needs before its own, where the input's end ended the one before it.
  fn lead(&self, index: usize) -> usize {
    match (self.unterminated.get(), index.checked_sub(1)) {
      (Some((unit, lead)), Some(before)) if unit == before => lead,
      _ => 0,
    }
  }

  /// The bytes that end a unit which the input's end can replace, such as a NAL unit's next start code prefix.
  fn trailer(&self) -> usize {
    self
      .ending
      .map_or(0, |ending| self.smallest.get().saturating_sub(ending))
  }

  /// Sets the least length of a later unit, once the units read fix it, such as the sample rate of MPEG audio.
  pub(crate) fn narrow(&self, smallest: usize) {
    self.smallest.set(smallest);
  }

  /// Sets the bytes that count the run's last unit, once the units read fix them, such as TrueHD's substream count.
  pub(crate) fn narrow_last(&self, last: usize) {
    self.last.set(last);
  }

  /// Whether the first `units` units hold the unit that the run must hold, if any.
  fn held_within(&self, units: usize) -> bool {
    !self.requires || self.held.get().is_some_and(|index| index < units)
  }
}

/// The first unit that a cut run does not count.
struct Uncounted {
  /// Its index in the run, which is the number of whole units before it.
  index: usize,
  /// Its offset.
  start: usize,
  /// Its end, where its header was read and gave its length.
  end: Option<usize>,
  /// The bytes from its offset that it needs, where its header was cut: its header's, or the least length that its
  /// fields read allow, except for the run's last unit.
  needs: usize,
  /// Why detection lacks the first byte that it needs.
  reason: Cut,
}

/// The level that the run of `shape` from `first` reaches, each unit read by `unit` with the run's index of the unit,
/// or how the run ended otherwise.
pub(crate) fn run(
  view: &View,
  first: usize,
  shape: &Shape,
  mut unit: impl FnMut(&View, usize, usize) -> Unit,
) -> Evaluation {
  let mut offset = first;
  let mut previous = first;
  let mut previous_mark = view.marked();
  for index in 0..shape.required {
    let mark = view.marked();
    match unit(view, offset, index) {
      Unit::Valid(length) => match sum(offset, length) {
        Ok(next) => (previous, previous_mark, offset) = (offset, mark, next),
        Err(evaluation) => return evaluation,
      },
      Unit::Invalid => return Evaluation::NoMatch,
      Unit::Short { header, least } => {
        // Where the input is not known to hold the last unit's last byte, that unit is not whole, its end is known, and
        // the run waits for that byte, or ends where the input's end comes before it. Otherwise this unit's header
        // decides, and the run's last unit counts by its header alone.
        let last = index.saturating_add(1) == shape.required;
        if last && shape.requires && !shape.held_within(index) && shape.is_other(index) {
          return Evaluation::NoMatch;
        }
        let needs = if last { header } else { least };
        let uncounted = match index.checked_sub(1) {
          Some(before) if !view.input_holds(offset) => Uncounted {
            index: before,
            start: previous,
            end: Some(offset),
            needs: 0,
            reason: Cut::join(view.reason_since(previous_mark), view.cut_at(offset.saturating_sub(1))),
          },
          _ => Uncounted {
            index,
            start: offset,
            end: None,
            needs,
            reason: view
              .reason_since(mark)
              .unwrap_or_else(|| view.cut_at(view.reached(offset))),
          },
        };
        view.wait_for(uncounted.reason);
        return cut_short(view, shape, &uncounted);
      }
    }
  }
  if shape.held_within(shape.required) {
    Evaluation::Match(Level::High)
  } else {
    Evaluation::NoMatch
  }
}

/// How a run ends where the bytes read end before `uncounted` is whole.
fn cut_short(view: &View, shape: &Shape, uncounted: &Uncounted) -> Evaluation {
  let whole = uncounted.index;
  let smallest = shape.smallest.get();
  let ending = shape.ending.unwrap_or(smallest);
  let last_bytes = shape.last.get();
  let last = uncounted.index.saturating_add(1) == shape.required;
  match uncounted.reason {
    Cut::InputEnd => {
      if whole >= 1 && shape.held_within(whole) {
        return Evaluation::Match(if whole == 1 { Level::Low } else { Level::Medium });
      }
      // An input that ends where the uncounted unit can end decides, or with its header where it is the run's last.
      // A unit's least length counts the bytes that end it, such as the next start code, which the input's end can
      // replace; the run's last unit counts by its header alone. Where the input's end ended the unit before, the
      // bytes that end that one come first.
      let (deciding, needs) = if last {
        (last_bytes, uncounted.needs)
      } else {
        (ending, uncounted.needs.saturating_sub(shape.trailer()))
      };
      let mut end = uncounted.end.unwrap_or_else(|| {
        uncounted
          .start
          .saturating_add(shape.lead(uncounted.index))
          .saturating_add(needs.max(deciding))
      });
      // A run that must still hold a unit of some kind, whose uncounted unit is known to be of another, needs the next,
      // after the bytes that end the uncounted one where the input's end ends it.
      let could_hold = match uncounted.end {
        Some(_) => shape.held.get() == Some(uncounted.index),
        None => uncounted.index >= shape.possible_from && !shape.is_other(uncounted.index),
      };
      let other = shape.requires && !could_hold;
      if other {
        let next_is_last = uncounted.index.saturating_add(1).saturating_add(1) == shape.required;
        let trailer = if uncounted.end.is_none() { shape.trailer() } else { 0 };
        end = end
          .saturating_add(trailer)
          .saturating_add(if next_is_last { last_bytes } else { ending });
      }
      Evaluation::pending(view.absolute(end))
    }
    Cut::Limit(_) | Cut::PinnedPrefix => {
      // The run decides only whole: the uncounted unit, every later one at the least length, and the last's header.
      let needed = if last && uncounted.end.is_none() {
        uncounted.start.saturating_add(uncounted.needs.max(last_bytes))
      } else {
        let end = uncounted
          .end
          .unwrap_or_else(|| uncounted.start.saturating_add(uncounted.needs.max(smallest)));
        let between = shape
          .required
          .saturating_sub(uncounted.index.saturating_add(1))
          .saturating_sub(1);
        end
          .saturating_add(between.saturating_mul(smallest))
          .saturating_add(last_bytes)
      };
      Evaluation::pending(view.absolute(needed))
    }
  }
}
