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

//! The text of the bytes read, which the subtitle rules match on its ASCII structure: a byte order mark of UTF-8
//! (Unicode Standard, section 3.10) starts any of them, and one of UTF-16 any but WebVTT, which is UTF-8; lines end
//! with a line feed, a carriage return, or both; and a template matches the start of a line, telling a line that the
//! bytes read cut short from one that rules the format out. Bytes that begin a byte order mark wait for the rest of
//! it, and a UTF-16 code unit of which one byte was read keeps what that byte says, as the second review of the
//! proposal asked: a low byte that is no permitted character rules the format out, and a high byte other than 0 makes
//! the character one outside ASCII. A rule rules a format out where the low byte's character and any character outside
//! ASCII both would, as the third review of the proposal asked, which read UTF-16 MicroDVD `{12345` followed by the low
//! byte of `!` wait; and it does so whatever the text before that byte gives, with the length that the completions
//! left wait for, as the fourth review asked, which read `{1}{2}` and a line feed before the low byte of `!` identified
//! at `Low`, and `{12345` before the low byte of `6` ask for 22 bytes where the least completion takes 24.

use crate::constants::text::{
  CARRIAGE_RETURN, CRLF_LENGTH, LINE_FEED, MANY_DIGITS, NON_ASCII, ONE_DIGIT, UTF8_MARK, UTF16_BIG_ENDIAN_MARK,
  UTF16_LITTLE_ENDIAN_MARK,
};
use crate::evaluation::Evaluation;
use crate::input::Cut;
use crate::view::View;

/// The text of the bytes read, one byte a character, ASCII kept and every other character `NON_ASCII`, with what maps
/// its positions back to the input.
pub struct Text {
  characters: Vec<u8>,
  start: usize,
  mark: usize,
  width: usize,
  ended: bool,
  input_ended: bool,
  tentative: Option<u8>,
}

/// A line of the text.
pub struct Line<'text> {
  /// Its characters, without its terminator.
  pub characters: &'text [u8],
  /// Where the next line starts.
  pub next: usize,
  /// Whether a terminator ends it, rather than the end of what was read.
  pub terminated: bool,
}

/// How a line's start fits a template.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fit {
  /// The template matched this many characters.
  Whole(usize),
  /// The characters agree with the template and end before it does, which at least this many more complete.
  Prefix(usize),
  /// A character differs.
  Mismatch,
}

impl Text {
  /// The text of the view, with a byte order mark of UTF-16 read where `utf16`.
  pub fn of(view: &View, utf16: bool) -> Text {
    let bytes = view.rest(0);
    view.progress().convert(bytes.len());
    let marks = [
      (UTF8_MARK, true),
      (UTF16_LITTLE_ENDIAN_MARK, utf16),
      (UTF16_BIG_ENDIAN_MARK, utf16),
    ];
    let found = marks
      .iter()
      .filter(|(_, allowed)| *allowed)
      .find(|(mark, _)| bytes.starts_with(mark) || (!bytes.is_empty() && mark.starts_with(bytes)));
    let (mark, width, big_endian) = match found {
      Some((mark, _)) if *mark == UTF8_MARK => (mark.len(), 1, false),
      Some((mark, _)) => (mark.len(), mark.len(), *mark == UTF16_BIG_ENDIAN_MARK),
      None => (0, 1, false),
    };
    let body = bytes.get(mark..).unwrap_or_default();
    let (whole, odd) = body.split_at(
      body
        .len()
        .saturating_sub(body.len().checked_rem(width).unwrap_or_default()),
    );
    let characters: Vec<u8> = if width == 1 {
      whole.to_vec()
    } else {
      whole
        .chunks(width)
        .map(|pair| {
          let (high, low) = if big_endian {
            (pair.first(), pair.get(1))
          } else {
            (pair.get(1), pair.first())
          };
          if high == Some(&0) && low.is_some_and(u8::is_ascii) {
            low.copied().unwrap_or(NON_ASCII)
          } else {
            NON_ASCII
          }
        })
        .collect()
    };
    // The byte read of a code unit cut in two: a high byte other than 0 makes a character outside ASCII, and a low
    // byte is the character where the high byte is 0.
    let mut characters = characters;
    let mut tentative = None;
    if let Some(byte) = odd.first().copied() {
      match (big_endian, byte) {
        (true, 0) => {}
        (false, low) if low.is_ascii() => tentative = Some(low),
        _ => characters.push(NON_ASCII),
      }
    }
    Text {
      characters,
      start: view.absolute(0),
      mark: view.absolute(mark),
      width,
      ended: view.cut() == Cut::InputEnd && odd.is_empty() && bytes.len() >= mark,
      input_ended: view.cut() == Cut::InputEnd,
      tentative,
    }
  }

  /// The same text with `character` after its characters, whole, in place of the byte read alone, and the input ending
  /// right after it where the input's end cut that character, or going on after it where a limit did.
  #[must_use]
  pub fn completed(&self, character: u8) -> Text {
    let mut characters = self.characters.clone();
    characters.push(character);
    Text {
      characters,
      start: self.start,
      mark: self.mark,
      width: self.width,
      ended: self.input_ended,
      input_ended: self.input_ended,
      tentative: None,
    }
  }

  /// The character that a low byte read alone gives where its high byte is 0, after the characters.
  pub fn tentative(&self) -> Option<u8> {
    self.tentative
  }

  /// The characters.
  pub fn characters(&self) -> &[u8] {
    &self.characters
  }

  /// Whether the input ended where the bytes read do, after a whole character.
  pub fn ended(&self) -> bool {
    self.ended
  }

  /// Whether the input's end cut the bytes read, though it may cut a character or a byte order mark, so that an input
  /// that ends where they would be whole can decide.
  pub fn input_ended(&self) -> bool {
    self.input_ended
  }

  /// The bytes of a character.
  pub fn width(&self) -> usize {
    self.width
  }

  /// The offset from the view's start of the end of the first `count` characters, the byte order mark included.
  pub fn offset(&self, count: usize) -> usize {
    self.input_length(count).saturating_sub(self.start)
  }

  /// The length of the input that holds the first `count` characters.
  pub fn input_length(&self, count: usize) -> usize {
    self.mark.saturating_add(count.saturating_mul(self.width))
  }

  /// The evaluation that waits for the first `count` characters.
  pub fn pending(&self, count: usize) -> Evaluation {
    Evaluation::pending(self.input_length(count))
  }

  /// Whether the characters from `at` are `expected`: no match where one differs, a wait where too few were read.
  pub fn expect(&self, at: usize, expected: &[u8]) -> Result<(), Evaluation> {
    let available = self.characters.get(at..).unwrap_or_default();
    let compared = available.len().min(expected.len());
    if available.get(..compared) != expected.get(..compared) {
      return Err(Evaluation::NoMatch);
    }
    if compared < expected.len() {
      let next = expected.get(compared).copied();
      let adjacent = at.saturating_add(compared) == self.characters.len();
      if adjacent && self.tentative.is_some_and(|tentative| Some(tentative) != next) {
        return Err(Evaluation::NoMatch);
      }
      return Err(self.pending(at.saturating_add(expected.len())));
    }
    Ok(())
  }

  /// The line at `at`, ended by its terminator or by the end of what was read; none at the end of the text.
  pub fn line(&self, at: usize) -> Option<Line<'_>> {
    let rest = self.characters.get(at..).filter(|rest| !rest.is_empty())?;
    let Some(end) = rest
      .iter()
      .position(|character| *character == LINE_FEED || *character == CARRIAGE_RETURN)
    else {
      return Some(Line {
        characters: rest,
        next: self.characters.len(),
        terminated: false,
      });
    };
    let after = rest.get(end.saturating_add(1)).copied();
    let terminator = if rest.get(end) == Some(&CARRIAGE_RETURN) && after == Some(LINE_FEED) {
      CRLF_LENGTH
    } else {
      1
    };
    let characters = rest.get(..end)?;
    Some(Line {
      characters,
      next: at.saturating_add(end).saturating_add(terminator),
      terminated: true,
    })
  }
}

/// The evaluation of `rule` over `text`, where a character whose low byte alone was read follows its characters, judged
/// with each completion of that character: the low byte's character, which a high byte of 0 makes, and a character
/// outside ASCII, which any other makes. Where both rule the format out, the byte read does, whatever the characters
/// before it give; otherwise those characters' match stands, and where they wait, the least length that a completion
/// left decides at: its own wait, or the end of the completed character where it matches.
pub fn tentatively(text: &Text, rule: impl Fn(&Text) -> Evaluation) -> Evaluation {
  let evaluation = rule(text);
  let Some(low) = text.tentative() else {
    return evaluation;
  };
  let completed = text.input_length(text.characters().len().saturating_add(1));
  let left: Vec<u64> = [low, NON_ASCII]
    .into_iter()
    .filter_map(|character| match rule(&text.completed(character)) {
      Evaluation::Pending(length) => Some(length),
      Evaluation::Match(_) | Evaluation::Family(_) => u64::try_from(completed).ok(),
      Evaluation::NoMatch => None,
    })
    .collect();
  match (evaluation, left.iter().min()) {
    (_, None) | (Evaluation::NoMatch, _) => Evaluation::NoMatch,
    (Evaluation::Pending(_), Some(least)) => Evaluation::Pending(*least),
    (decided, Some(_)) => decided,
  }
}

/// How the start of `line` fits `template`, whose `MANY_DIGITS` stands for one digit or more, whose `ONE_DIGIT` for one
/// digit, and whose every other character for itself; where the line ends first, each token left needs one character.
pub fn fit(line: &[u8], template: &[u8]) -> Fit {
  let mut at = 0_usize;
  for (index, token) in template.iter().enumerate() {
    let available = line.get(at..).unwrap_or_default();
    let Some(first) = available.first() else {
      return Fit::Prefix(template.len().saturating_sub(index));
    };
    match *token {
      MANY_DIGITS => {
        let digits = available
          .iter()
          .take_while(|character| character.is_ascii_digit())
          .count();
        if digits == 0 {
          return Fit::Mismatch;
        }
        at = at.saturating_add(digits);
      }
      ONE_DIGIT if first.is_ascii_digit() => at = at.saturating_add(1),
      ONE_DIGIT => return Fit::Mismatch,
      literal if *first == literal => at = at.saturating_add(1),
      _ => return Fit::Mismatch,
    }
  }
  Fit::Whole(at)
}
