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

//! The state of a candidate in a probe (`api.md` section 5.1) and where a validation check stopped, with the bytes that
//! the checks read from detection's store (`docs/design/detection.md` section 10): each byte held is compared as soon
//! as it is, so that a contradiction rejects the candidate before the bytes after it are asked for, as the sixth review
//! of the proposal asked, which read a box's size field of 3 wait for its type; a range that detection lacks leaves the
//! candidate not checkable for the reason of its first byte lacked, the input's end, a limit or the pinned prefix; and
//! a range past the largest offset is lacked whole, for the input's end, as the sixth review asked, which read a box
//! header asked past it read as empty and the box taken as one that extends to the end. A check asks the source for no
//! byte past the first that can decide it: the bytes that it lacks a byte at a time, and a field whole only where no
//! part of it decides anything, so that a read that fails past a byte that decides cannot replace what that byte
//! decides, as the review of plan Phase 3, task 18's fourth part asked, which read a box's size field of 3, and a
//! chunk's ID whose first byte is neither `JUNK`'s nor `LIST`'s, end a probe with the failure of the read after them.
//! Where several IDs remain, the shortest bounds the bytes asked for, as its fourth review asked, which read a `Void`
//! element's ID 3 bytes before the largest offset left not checkable, since the `Segment`'s, of 4 bytes, passed it.
//!
//! A check resumes at the structure where it stopped, and inside an enclosing structure that it walks, the EBML header,
//! with what it found of that one, its end and whether its `DocType` came before, as the seventh review asked, which
//! read each child that a forward-only source delivered parse the header again from its first child.

use crate::detect::held::{Cut, Held};

/// The state of a candidate (`api.md` section 5.1), as far as its check ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
  /// The check found the candidate's primary structure, or a probe uses the candidate without a check.
  Validated,
  /// The check found a contradiction.
  Rejected,
  /// The check could not finish, for the reason named; none for a candidate without a check.
  NotCheckable(Option<Cut>),
  /// A candidate ranked ahead validated, so this one's check never ran.
  Outranked,
}

impl State {
  /// What stopped the check, where it could not finish for a reason; none in every other state.
  pub(crate) fn cause(self) -> Option<Cut> {
    match self {
      Self::NotCheckable(cause) => cause,
      Self::Validated | Self::Rejected | Self::Outranked => None,
    }
  }
}

/// An enclosing structure that a check walks, the EBML header: its end, whether the check found the child that it
/// requires, the `DocType`, before the structure at which it stopped, and which of the other children that it holds
/// at most once the check found there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Enclosing {
  /// The offset at which it ends.
  pub(crate) end: usize,
  /// Whether the check found its required child.
  pub(crate) found: bool,
  /// The other children that it holds at most once that the check found, a bit each, in the order of their table.
  pub(crate) once: u8,
}

/// Where a check resumes: the structure at `at`, its start where `at` is 0, and the enclosing structure that holds it,
/// where the check walks one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Position {
  /// The offset of the structure.
  pub(crate) at: usize,
  /// The enclosing structure, where the structure at `at` lies inside one that the check walks.
  pub(crate) enclosing: Option<Enclosing>,
}

/// Where a check stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Checked {
  /// Its state.
  pub(crate) state: State,
  /// The offset of the structure at which it stopped, from which it resumes once detection holds more bytes.
  pub(crate) at: usize,
  /// The enclosing structure that holds that one, where the check walks one.
  pub(crate) enclosing: Option<Enclosing>,
  /// The bytes that it lacked there, which a source can be asked for; none where it finished, or where no input can
  /// hold them.
  pub(crate) lacked: Option<(usize, usize)>,
}

impl Position {
  /// The check stopped at this structure with `state`, lacking the bytes `lacked` where it lacked some.
  fn stopped(self, state: State, lacked: Option<(usize, usize)>) -> Checked {
    let Position { at, enclosing } = self;
    Checked {
      state,
      at,
      enclosing,
      lacked,
    }
  }
}

impl Checked {
  /// The check stopped at the structure at `at` with `state`, lacking nothing.
  pub(crate) fn finished(state: State, at: usize) -> Self {
    Position { at, enclosing: None }.stopped(state, None)
  }

  /// The same stop, inside `enclosing`.
  pub(crate) fn within(mut self, enclosing: Enclosing) -> Self {
    self.enclosing = Some(enclosing);
    self
  }

  /// Where the check resumes.
  pub(crate) fn position(&self) -> Position {
    Position {
      at: self.at,
      enclosing: self.enclosing,
    }
  }
}

/// A step of a check: what it read, or where it stopped.
pub(crate) type Step<Value> = Result<Value, Checked>;

/// The check ends at the structure at `at` with `state`.
pub(crate) fn stop<Value>(state: State, at: usize) -> Step<Value> {
  Err(Checked::finished(state, at))
}

/// The check over a step's result: where it stopped, either way.
pub(crate) fn ended(step: Step<Checked>) -> Checked {
  match step {
    Ok(checked) | Err(checked) => checked,
  }
}

/// The end of `length` bytes from `from`, or the check not checkable at the structure at `at` for the input's end,
/// where they pass the largest offset, which no input holds.
pub(crate) fn reachable_end(at: usize, from: usize, length: usize) -> Step<usize> {
  match from.checked_add(length) {
    Some(end) => Ok(end),
    None => stop(State::NotCheckable(Some(Cut::InputEnd)), at),
  }
}

/// The `length` bytes from `from` in `held`, or where detection lacks some, the check not checkable at the structure
/// at `at`, for the reason of its first byte lacked, asking for that byte alone, since each byte held is judged as
/// soon as it is; where they pass the largest offset, which no input holds, for the input's end.
pub(crate) fn bytes(held: &Held, at: usize, from: usize, length: usize) -> Step<&[u8]> {
  asked(held, at, from, length, false)
}

/// The same `length` bytes, asking for all that detection lacks of them at once where it lacks some, for a field that
/// no part of decides anything, judged only whole.
pub(crate) fn whole(held: &Held, at: usize, from: usize, length: usize) -> Step<&[u8]> {
  asked(held, at, from, length, true)
}

/// The `length` bytes from `from` in `held`, or the check not checkable at the structure at `at`, asking for the
/// bytes lacked up to the field's end where `whole` says so, where no part of the field decides anything, and for the
/// first alone otherwise (`bytes` and `whole`).
pub(crate) fn asked(held: &Held, at: usize, from: usize, length: usize, whole: bool) -> Step<&[u8]> {
  let to = reachable_end(at, from, length)?;
  held.range(from, to).ok_or_else(|| {
    let first = held.end_held(from);
    let state = State::NotCheckable(Some(held.reason(first)));
    let asked = if whole { to } else { first.saturating_add(1) };
    Position { at, enclosing: None }.stopped(state, Some((first, asked)))
  })
}

/// Which of `wanted`, none the start of another, the bytes from `from` in `held` are: a rejection of the candidate at
/// the structure at `at` as soon as the bytes held contradict each of them, and otherwise the bytes that tell them
/// apart, each asked for alone, since any of them can contradict every one. Where several remain, each holds the byte
/// after those held, which tells them apart, so the shortest of them bounds the bytes asked for, and a longer one that
/// passes the largest offset cannot keep that byte from being asked for; once one remains, it is asked for whole, and
/// where it passes the largest offset, the candidate holds the input's end.
pub(crate) fn one_of(held: &Held, at: usize, from: usize, wanted: &[&'static [u8]]) -> Step<&'static [u8]> {
  let run = held.run(from);
  let agrees = |candidate: &&[u8]| {
    let compared = candidate.len().min(run.len());
    candidate.get(..compared) == run.get(..compared)
  };
  let mut possible = wanted.iter().copied().filter(agrees);
  let Some(first) = possible.next() else {
    return stop(State::Rejected, at);
  };
  let length = possible.fold(first.len(), |shortest, other| shortest.min(other.len()));
  bytes(held, at, from, length)?;
  Ok(first)
}
