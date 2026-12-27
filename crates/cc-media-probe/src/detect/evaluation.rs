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

//! What one rule concluded from the bytes read.

use super::entry::Family;
use super::level::Level;

/// What one rule concluded from the bytes read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Evaluation {
  /// The bytes are of the rule's format, at a level.
  Match(Level),
  /// The bytes are of a family, whose specific type no entry lists.
  Family(Family),
  /// The bytes rule the format out.
  NoMatch,
  /// The bytes read are consistent with the format and too few to decide: the least length of the input, from its
  /// start, with which the rule could decide.
  Pending(u64),
}

impl Evaluation {
  /// The evaluation that waits for an input of `length` bytes.
  #[must_use]
  pub(crate) fn pending(length: usize) -> Self {
    Evaluation::Pending(crate::utilities::widen(length))
  }

  /// The evaluation of a rule that reads one of several representations: the highest level that one matched at, else
  /// the least length that one waits for, else no match.
  #[must_use]
  pub(crate) fn best(evaluations: impl IntoIterator<Item = Evaluation>) -> Self {
    let mut level = None;
    let mut needed = None;
    for evaluation in evaluations {
      match evaluation {
        Evaluation::Match(found) => level = level.max(Some(found)),
        Evaluation::Pending(length) => needed = Some(needed.map_or(length, |least: u64| least.min(length))),
        Evaluation::Family(_) | Evaluation::NoMatch => {}
      }
    }
    level.map_or_else(
      || needed.map_or(Evaluation::NoMatch, Evaluation::Pending),
      Evaluation::Match,
    )
  }
}
