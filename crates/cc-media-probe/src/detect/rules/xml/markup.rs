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

//! The searches of an XML prolog's productions that have no bound for their ends (W3C XML 1.0, Fifth Edition): a
//! processing instruction's characters up to `?>` (section 2.6, `[16] PI`), a comment's up to `-->`, with no two
//! hyphens before it (section 2.5, `[15] Comment`), and a markup declaration's after its keyword up to the `>` that no
//! quoted literal holds (section 2.8, `[29] markupdecl`), each character an XML character (section 2.2, `[2] Char`).
//! Each search keeps its place between passes, at the first position at which its end can still begin, and a
//! markup declaration at the first character that it has not passed outside a literal, the literal's characters a scan
//! of their own.

use super::characters::allowed;
use crate::detect::constants::xml::{APOSTROPHE, COMMENT_END, COMMENT_HYPHENS, DECLARATION_CLOSE, QUOTATION_MARK};
use crate::detect::progress::Walker;
use crate::detect::rules::text::characters::Text;
use crate::detect::rules::text::fit::Fit;
use crate::detect::rules::text::scans::{Scan, search, span};

/// How many characters from `at` agree with `expected` before one differs or the characters end, and whether they
/// ended.
fn agreeing(text: &Text, at: usize, expected: &[u8]) -> (usize, bool) {
  let mut count = 0_usize;
  for (position, wanted) in (at..).zip(expected) {
    match text.character(position) {
      Some(character) if character == *wanted => count = count.saturating_add(1),
      Some(_) => return (count, false),
      None => return (count, true),
    }
  }
  (count, false)
}

/// Characters from `at` up to and including `end`: where they end, or how many more can still end them, those of
/// `end` that the characters' last do not begin.
pub(crate) fn until(text: &Text, at: usize, end: &'static [u8]) -> Result<usize, Fit> {
  search(text, Walker::Until(end), at, |position| {
    let (count, ended) = agreeing(text, position, end);
    if count == end.len() {
      Some(Ok(position.saturating_add(end.len())))
    } else if ended {
      Some(Err(Fit::Short(end.len().saturating_sub(count))))
    } else {
      None
    }
  })
}

/// A comment's characters from `at` and its end: the first two hyphens must begin `-->`.
pub(crate) fn comment_text(text: &Text, at: usize) -> Result<usize, Fit> {
  search(text, Walker::Comment, at, |position| {
    let (count, ended) = agreeing(text, position, COMMENT_END);
    match (count, ended) {
      (hyphens, true) => Some(Err(Fit::Short(COMMENT_END.len().saturating_sub(hyphens)))),
      (whole, false) if whole == COMMENT_END.len() => Some(Ok(position.saturating_add(whole))),
      (hyphens, false) if hyphens == COMMENT_HYPHENS.len() => Some(Err(Fit::Mismatch)),
      (_, false) => None,
    }
  })
}

/// A markup declaration's characters from `at`, up to and including its closing `>`, which no quoted literal holds:
/// where it ends, or how many more can still end it, the quote that closes an open literal and the `>`.
pub(crate) fn declaration_rest(text: &Text, at: usize) -> Result<usize, Fit> {
  let walker = Walker::Declaration;
  let mut position = text.resume(walker, at);
  loop {
    let Some(character) = text.character(position) else {
      text.keep(walker, at, position);
      return Err(Fit::Short(DECLARATION_CLOSE.len()));
    };
    if !allowed(character) {
      return Err(Fit::Mismatch);
    }
    if DECLARATION_CLOSE.contains(&character) {
      text.keep(walker, at, position);
      return Ok(position.saturating_add(1));
    }
    if character == QUOTATION_MARK || character == APOSTROPHE {
      let end = span(text, Scan::Literal(character), position.saturating_add(1));
      match text.character(end) {
        None => {
          text.keep(walker, at, position);
          return Err(Fit::Short(1_usize.saturating_add(DECLARATION_CLOSE.len())));
        }
        Some(close) if close == character => position = end,
        Some(_) => return Err(Fit::Mismatch),
      }
    }
    position = position.saturating_add(1);
  }
}
