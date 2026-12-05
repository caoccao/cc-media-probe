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

//! The state of a candidate in a probe (`api.md` section 5.1) and where a validation check stopped, with the bytes that
//! the checks read: each byte held is compared as soon as it is, so that a contradiction rejects the candidate before
//! the bytes after it are asked for, as the sixth review of the proposal asked, which read a box's size field of 3 wait
//! for its type; a range that the input lacks leaves the candidate not checkable for the reason that the input gives
//! for its first byte lacked, the input's end `TruncatedInput`, a limit by its counter and the pinned prefix
//! `RangeUnavailable`; and a range past the largest offset is lacked whole, as the sixth review asked, which read a box
//! header asked past it read as empty and the box taken as one that extends to the end.
//!
//! A check resumes at the structure where it stopped, and inside an enclosing structure that it walks, the EBML header,
//! with what it found of that one, its end and whether its `DocType` came before, as the seventh review asked, which
//! read each child that a forward-only source delivered parse the header again from its first child.

use crate::input::{Cut, Input};

/// The state of a candidate (`api.md` section 5.1), as far as its check ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
  /// The check found the candidate's primary structure.
  Validated,
  /// The check found a contradiction.
  Rejected,
  /// The check could not finish, for the reason named; none for a candidate without a check.
  NotCheckable(Option<Cut>),
  /// A candidate ranked ahead validated, so this one's check never ran.
  Outranked,
}

/// An enclosing structure that a check walks, the EBML header: its end, and whether the check found the child that it
/// requires, the `DocType`, before the structure at which it stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enclosing {
  /// The offset at which it ends.
  pub end: usize,
  /// Whether the check found its required child.
  pub found: bool,
}

/// Where a check resumes: the structure at `at`, its start where `at` is 0, and the enclosing structure that holds it,
/// where the check walks one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
  /// The offset of the structure.
  pub at: usize,
  /// The enclosing structure, where the structure at `at` lies inside one that the check walks.
  pub enclosing: Option<Enclosing>,
}

/// Where a check stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
  /// Its state.
  pub state: State,
  /// The offset of the structure at which it stopped, from which it resumes once it holds more bytes.
  pub at: usize,
  /// The enclosing structure that holds that one, where the check walks one.
  pub enclosing: Option<Enclosing>,
  /// The bytes that it lacked there, which a source can be asked for; none where it finished, or where no input can
  /// hold them.
  pub lacked: Option<(usize, usize)>,
}

impl Checked {
  /// The check stopped at the structure at `at` with `state`, lacking nothing.
  #[must_use]
  pub fn finished(state: State, at: usize) -> Self {
    Self {
      state,
      at,
      enclosing: None,
      lacked: None,
    }
  }

  /// The same stop, inside `enclosing`.
  #[must_use]
  pub fn within(self, enclosing: Enclosing) -> Self {
    Self {
      enclosing: Some(enclosing),
      ..self
    }
  }

  /// Where the check resumes.
  #[must_use]
  pub fn position(&self) -> Position {
    Position {
      at: self.at,
      enclosing: self.enclosing,
    }
  }
}

/// A step of a check: what it read, or where it stopped.
pub type Step<Value> = Result<Value, Checked>;

/// The check ends at the structure at `at` with `state`.
pub fn stop<Value>(state: State, at: usize) -> Step<Value> {
  Err(Checked::finished(state, at))
}

/// The check over a step's result: where it stopped, either way.
pub fn ended(step: Step<Checked>) -> Checked {
  match step {
    Ok(checked) | Err(checked) => checked,
  }
}

/// The `length` bytes from `from`, or where the input lacks some, the check not checkable at the structure at `at`,
/// for the reason that the input gives for its first byte lacked; where they pass the largest offset, which no input
/// holds, for the input's end.
pub fn bytes<'bytes>(input: &Input<'bytes>, at: usize, from: usize, length: usize) -> Step<&'bytes [u8]> {
  let Some(to) = from.checked_add(length) else {
    return stop(State::NotCheckable(Some(Cut::InputEnd)), at);
  };
  input.range(from, to).ok_or_else(|| {
    let first = from.saturating_add(input.run(from).len());
    Checked {
      state: State::NotCheckable(Some(input.reason(first))),
      at,
      enclosing: None,
      lacked: Some((first, to)),
    }
  })
}

/// Which of `wanted`, none the start of another, the bytes from `from` are: a rejection of the candidate at the
/// structure at `at` as soon as the bytes held contradict each of them, and otherwise the bytes that tell them apart.
pub fn one_of(input: &Input, at: usize, from: usize, wanted: &[&'static [u8]]) -> Step<&'static [u8]> {
  let held = input.run(from);
  let agrees = |candidate: &&[u8]| {
    let compared = candidate.len().min(held.len());
    candidate.get(..compared) == held.get(..compared)
  };
  let mut possible = wanted.iter().copied().filter(agrees);
  let Some(first) = possible.next() else {
    return stop(State::Rejected, at);
  };
  let longest = wanted.iter().map(|candidate| candidate.len()).max().unwrap_or_default();
  let length = if possible.next().is_some() {
    longest
  } else {
    first.len()
  };
  bytes(input, at, from, length)?;
  Ok(first)
}
