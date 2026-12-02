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

//! What a target's entry point reached (`docs/design/test-kit.md` section 6.3): the parser that the seed check asks
//! for, its outcome by name, and for a container each stream's header state.

use super::constants::REJECTED;
use crate::completeness::HeaderState;

/// A parser that an entry point can reach. Plan Phase 3, task 20, adds detection and the full public probe, so the
/// enum is non-exhaustive, as every public enum is, which the second review of plan Phase 3, task 6, found it was not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Parser {
  /// The toy container's walker.
  ToyContainer,
  /// The toy codec's parser.
  ToyCodec,
  /// The readers and the CRC-32 checksums that parsers share.
  Readers,
  /// The conversions of the shared types: languages, media types, exact fractions, instants, channel masks, color
  /// code points, GUIDs and four-character codes.
  Values,
  /// The skip over a leading ID3v2 tag.
  Id3v2Skip,
}

/// The parser that an input reached, if any, and what it gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
  parser: Option<Parser>,
  outcome: &'static str,
  streams: Vec<HeaderState>,
}

impl Reached {
  /// An input rejected before any parser, with the outcome that rejected it.
  pub(crate) fn rejected(outcome: &'static str) -> Reached {
    Reached {
      parser: None,
      outcome,
      streams: Vec::new(),
    }
  }

  /// An input that its target's encoding rejects.
  pub(crate) fn malformed_input() -> Reached {
    Reached::rejected(REJECTED)
  }

  /// An input that reached `parser` with `outcome`, and for a container these streams' header states.
  pub(crate) fn at(parser: Parser, outcome: &'static str, streams: Vec<HeaderState>) -> Reached {
    Reached {
      parser: Some(parser),
      outcome,
      streams,
    }
  }

  /// The parser, or `None` for an input rejected before any parser.
  #[must_use]
  pub fn parser(&self) -> Option<Parser> {
    self.parser
  }

  /// The outcome, as fixtures record it: `rejected` for an input that its encoding rejects, and detection's outcome
  /// for one that a container target's detection rejects.
  #[must_use]
  pub fn outcome(&self) -> &'static str {
    self.outcome
  }

  /// For a container, each declared stream's header state, in the order of the report's streams.
  #[must_use]
  pub fn streams(&self) -> &[HeaderState] {
    &self.streams
  }
}
