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

//! The tokens of the templates of an XML prolog's productions (W3C XML 1.0, Fifth Edition, the productions named
//! beside each), each matched greedily, which the grammar allows since no token can begin with what the one before it
//! consumes. Where the characters end inside a production, the least number of characters that can still complete it
//! is the rest of the token that they end in and the least of each token after it. Each token that has no bound is a
//! scan that keeps its place between passes (`crate::detect::rules::text::scans`).

use super::characters::starts_name;
use super::markup::{comment_text, declaration_rest, until};
use crate::detect::constants::xml::{APOSTROPHE, COMMENT_END, DECLARATION_CLOSE, QUOTATION_MARK, RESERVED_TARGET};
use crate::detect::rules::text::characters::Text;
use crate::detect::rules::text::fit::Fit;
use crate::detect::rules::text::scans::{Scan, span};

/// A token of a production's template, which matches as many characters as it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
  /// These characters.
  Literal(&'static [u8]),
  /// White space, one character or more, `[3] S`.
  Space,
  /// White space or none.
  OptionalSpace,
  /// A name, `[5] Name`.
  Name,
  /// A processing instruction's target, a name other than `xml` in any case, `[17] PITarget`.
  Target,
  /// An encoding's name, `[81] EncName`.
  EncodingName,
  /// One digit or more.
  Digits,
  /// A quotation mark or an apostrophe, which opens a literal that the same character closes.
  Open,
  /// The character that opened the literal.
  Close,
  /// A system literal's characters, any but the one that opened it, `[11] SystemLiteral`.
  SystemCharacters,
  /// A public identifier's characters but the one that opened it, `[12] PubidLiteral`.
  PublicCharacters,
  /// One of these words.
  Word(&'static [&'static [u8]]),
  /// Characters up to and including these, which end a processing instruction.
  Until(&'static [u8]),
  /// A comment's characters and its end: no two hyphens but in `-->`, `[15] Comment`.
  CommentText,
  /// A markup declaration's characters after its keyword, up to and including the `>` that no quoted literal holds.
  DeclarationRest,
}

impl Token {
  /// The least characters of the token.
  fn least(self) -> usize {
    match self {
      Token::Literal(characters) | Token::Until(characters) => characters.len(),
      Token::OptionalSpace | Token::SystemCharacters | Token::PublicCharacters => 0,
      Token::Word(words) => words.iter().map(|word| word.len()).min().unwrap_or_default(),
      Token::CommentText => COMMENT_END.len(),
      Token::DeclarationRest => DECLARATION_CLOSE.len(),
      Token::Space | Token::Name | Token::Target | Token::EncodingName | Token::Digits | Token::Open | Token::Close => {
        1
      }
    }
  }
}

/// How a run of one character or more fits at `at`, its first one that `first` allows and the rest of the class
/// `rest`: where it ends, or how it falls short.
fn run_of(text: &Text, at: usize, first: impl Fn(u8) -> bool, rest: Scan) -> Result<usize, Fit> {
  match text.character(at) {
    None => Err(Fit::Short(1)),
    Some(character) if first(character) => Ok(span(text, rest, at.saturating_add(1))),
    Some(_) => Err(Fit::Mismatch),
  }
}

/// How the characters from `at` fit `expected`: where they end, or how they fall short.
fn literal(text: &Text, at: usize, expected: &[u8]) -> Result<usize, Fit> {
  for (position, wanted) in (at..).zip(expected) {
    match text.character(position) {
      Some(character) if character == *wanted => {}
      Some(_) => return Err(Fit::Mismatch),
      None => return Err(Fit::Short(at.saturating_add(expected.len()).saturating_sub(position))),
    }
  }
  Ok(at.saturating_add(expected.len()))
}

/// How a literal's characters from `at` fit, those that `scan` holds, up to the quote that closes it.
fn literal_characters(text: &Text, at: usize, scan: Scan, quote: u8) -> Result<usize, Fit> {
  let end = span(text, scan, at);
  match text.character(end) {
    Some(character) if character != quote => Err(Fit::Mismatch),
    _ => Ok(end),
  }
}

/// How one of `words` fits at `at`: where it ends, or the least characters that complete one that the characters
/// begin.
fn word(text: &Text, at: usize, words: &[&[u8]]) -> Result<usize, Fit> {
  let fits = words.iter().map(|word| literal(text, at, word));
  let mut least = None;
  for fit in fits {
    match fit {
      Ok(end) => return Ok(end),
      Err(Fit::Short(needed)) => least = Some(least.map_or(needed, |least: usize| least.min(needed))),
      Err(_) => {}
    }
  }
  Err(least.map_or(Fit::Mismatch, Fit::Short))
}

/// Whether the characters from `at` spell `word`, its letters in any case.
pub(super) fn spells(text: &Text, at: usize, word: &[u8]) -> bool {
  (at..).zip(word).all(|(position, expected)| {
    text
      .character(position)
      .is_some_and(|character| character.eq_ignore_ascii_case(expected))
  })
}

/// How a processing instruction's target fits at `at`: a name other than `xml` in any case, which a longer name the
/// characters do not end yet can still become.
fn target(text: &Text, at: usize) -> Result<usize, Fit> {
  let end = run_of(text, at, starts_name, Scan::NameCharacters)?;
  let reserved = end.saturating_sub(at) == RESERVED_TARGET.len() && spells(text, at, RESERVED_TARGET);
  match (reserved, end == text.length()) {
    (false, _) => Ok(end),
    (true, true) => Err(Fit::Short(1)),
    (true, false) => Err(Fit::Mismatch),
  }
}

/// How one token fits at `at`, with the quote that opened the literal around it: where it ends, or how it falls short.
fn token_fit(text: &Text, at: usize, token: Token, quote: &mut u8) -> Result<usize, Fit> {
  let next = text.character(at);
  match token {
    Token::Literal(expected) => literal(text, at, expected),
    Token::Space => run_of(
      text,
      at,
      |character| Scan::WhiteSpace.holds(character),
      Scan::WhiteSpace,
    ),
    Token::OptionalSpace => Ok(span(text, Scan::WhiteSpace, at)),
    Token::Name => run_of(text, at, starts_name, Scan::NameCharacters),
    Token::Target => target(text, at),
    Token::EncodingName => run_of(
      text,
      at,
      |character| character.is_ascii_alphabetic(),
      Scan::EncodingCharacters,
    ),
    Token::Digits => run_of(text, at, |character| character.is_ascii_digit(), Scan::Digits),
    Token::Open => match next {
      None => Err(Fit::Short(1)),
      Some(character) if character == QUOTATION_MARK || character == APOSTROPHE => {
        *quote = character;
        Ok(at.saturating_add(1))
      }
      Some(_) => Err(Fit::Mismatch),
    },
    Token::Close => match next {
      None => Err(Fit::Short(1)),
      Some(character) if character == *quote => Ok(at.saturating_add(1)),
      Some(_) => Err(Fit::Mismatch),
    },
    Token::SystemCharacters => literal_characters(text, at, Scan::Literal(*quote), *quote),
    Token::PublicCharacters => literal_characters(text, at, Scan::PublicLiteral(*quote), *quote),
    Token::Word(words) => word(text, at, words),
    Token::Until(end) => until(text, at, end),
    Token::CommentText => comment_text(text, at),
    Token::DeclarationRest => declaration_rest(text, at),
  }
}

/// How the characters from `at` fit the template that `tokens` make, in their order.
pub(crate) fn fit_tokens(text: &Text, at: usize, tokens: impl Iterator<Item = Token>) -> Fit {
  let mut position = at;
  let mut quote = QUOTATION_MARK;
  let mut tokens = tokens;
  while let Some(token) = tokens.next() {
    match token_fit(text, position, token, &mut quote) {
      Ok(end) => position = end,
      Err(Fit::Short(needed)) => {
        let after: usize = tokens.map(Token::least).sum();
        return Fit::Short(needed.saturating_add(after));
      }
      Err(other) => return other,
    }
  }
  Fit::Whole(position)
}

/// How the characters from `at` fit `template`.
pub(crate) fn fit(text: &Text, at: usize, template: &[Token]) -> Fit {
  fit_tokens(text, at, template.iter().copied())
}
