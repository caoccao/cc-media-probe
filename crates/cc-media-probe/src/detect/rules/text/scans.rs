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

//! The scans of the text rules that have no bound, each of which keeps its place between the passes of detection, as
//! the maintainer chose before the second part of plan Phase 3, task 18 (`docs/design/detection.md` section 5.1): a run
//! of characters of a class, such as a counter's digits, a line's characters before its terminator or XML's white
//! space, and the search of a processing instruction or a comment for its end. Each is named by where it starts, so
//! that the rules that read the same characters share it, and keeps only what the bytes read fix: a character past
//! them that a completion gives is never kept (`Text::keep`), and a search keeps the first position at which its end
//! can still begin.

use super::characters::Text;
use super::fit::Fit;
use crate::detect::constants::text::{
  CARRIAGE_RETURN, CARRIAGE_RETURN_LINE_FEED_LENGTH, LINE_FEED, LINE_TERMINATORS, TERMINATOR_LENGTH, XML_WHITE_SPACE,
};
use crate::detect::constants::xml::{ENCODING_PUNCTUATION, PUBLIC_PUNCTUATION};
use crate::detect::progress::Walker;
use crate::detect::rules::xml::characters::{allowed, continues_name};

/// A class of characters that a run of them holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scan {
  /// Digits, which a subtitle line's template counts.
  Digits,
  /// Line terminators, the blank lines before a SubRip cue.
  Terminators,
  /// A line's characters before its terminator.
  Line,
  /// XML's white space, `[3] S`.
  WhiteSpace,
  /// A name's characters after its first, `[4a] NameChar`.
  NameCharacters,
  /// An encoding name's characters after its first, `[81] EncName`.
  EncodingCharacters,
  /// A literal's XML characters other than the quote that opened it, `[11] SystemLiteral`.
  Literal(u8),
  /// A public identifier's characters other than the quote that opened it, `[12] PubidLiteral`.
  PublicLiteral(u8),
}

impl Scan {
  /// Whether the class holds `character`.
  pub(crate) fn holds(self, character: u8) -> bool {
    match self {
      Scan::Digits => character.is_ascii_digit(),
      Scan::Terminators => LINE_TERMINATORS.contains(&character),
      Scan::Line => !LINE_TERMINATORS.contains(&character),
      Scan::WhiteSpace => XML_WHITE_SPACE.contains(&character),
      Scan::NameCharacters => continues_name(character),
      Scan::EncodingCharacters => character.is_ascii_alphanumeric() || ENCODING_PUNCTUATION.contains(&character),
      Scan::Literal(quote) => character != quote && allowed(character),
      Scan::PublicLiteral(quote) => {
        character != quote && (character.is_ascii_alphanumeric() || PUBLIC_PUNCTUATION.contains(&character))
      }
    }
  }
}

/// The end of the characters from `at` that `scan` holds, from where an earlier pass stopped.
pub(crate) fn span(text: &Text, scan: Scan, at: usize) -> usize {
  let walker = Walker::Characters(scan);
  let mut position = text.resume(walker, at);
  while text.character(position).is_some_and(|character| scan.holds(character)) {
    position = position.saturating_add(1);
  }
  text.keep(walker, at, position);
  position
}

/// How a search from `at` ends: at the first position at which `ends` decides, given the characters from there, each
/// character before it an XML character, `[2] Char`, from where an earlier pass stopped. `ends` decides wherever the
/// characters end.
pub(crate) fn search(
  text: &Text,
  walker: Walker,
  at: usize,
  ends: impl Fn(usize) -> Option<Result<usize, Fit>>,
) -> Result<usize, Fit> {
  let mut position = text.resume(walker, at);
  loop {
    if let Some(found) = ends(position) {
      text.keep(walker, at, position);
      return found;
    }
    match text.character(position) {
      Some(character) if allowed(character) => position = position.saturating_add(1),
      Some(_) | None => return Err(Fit::Mismatch),
    }
  }
}

/// Where the line whose characters from `at` hold no terminator ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineEnd {
  /// Its terminator's first character, or the end of the characters.
  pub(crate) end: usize,
  /// Where the next line starts.
  pub(crate) next: usize,
  /// Whether a terminator ends it, rather than the end of the characters.
  pub(crate) terminated: bool,
  /// Whether the characters read fix its terminator: a line feed, or a carriage return with a character after it.
  pub(crate) settled: bool,
}

/// Where the line whose characters from `at` hold no terminator ends: before a line feed, a carriage return, or both.
pub(crate) fn line_end(text: &Text, at: usize) -> LineEnd {
  let end = span(text, Scan::Line, at);
  let Some(terminator) = text.character(end) else {
    return LineEnd {
      end,
      next: end,
      terminated: false,
      settled: false,
    };
  };
  let after = text.character(end.saturating_add(1));
  let length = if terminator == CARRIAGE_RETURN && after == Some(LINE_FEED) {
    CARRIAGE_RETURN_LINE_FEED_LENGTH
  } else {
    TERMINATOR_LENGTH
  };
  LineEnd {
    end,
    next: end.saturating_add(length),
    terminated: true,
    settled: terminator != CARRIAGE_RETURN || after.is_some(),
  }
}
