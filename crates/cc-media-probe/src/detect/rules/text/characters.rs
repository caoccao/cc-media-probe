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

//! The text of the bytes held from a rule's start, which the subtitle rules match on its ASCII structure
//! (`docs/design/detection.md` sections 3 and 5.3): a byte order mark of UTF-8 starts any of them, and one of UTF-16
//! any but WebVTT, which is UTF-8 (the Unicode Standard, section 3.10; W3C WebVTT, section 4.1; W3C XML 1.0, section
//! 4.3.3: "Entities encoded in UTF-16 MUST and entities encoded in UTF-8 MAY begin with the Byte Order Mark"). Bytes
//! that begin a byte order mark wait for the rest of it.
//!
//! The text reads each code unit as a character, ASCII kept and every other `NON_ASCII`, in UTF-8 as in UTF-16, which
//! the spike kept as its bytes in UTF-8. An XML document's text decodes each character as Unicode instead, its code
//! units each becoming its class, as the review of the third part of plan Phase 3, task 18, asked, which read `<?·?>`
//! identify USF (`super::unicode`).
//!
//! A character of which the bytes read hold a part is judged with each character that can complete it
//! (`super::completions`), as the second review of the G3.5 proposal asked: a UTF-16 code unit of which one byte was
//! read, and, decoded as Unicode, a high surrogate without its low surrogate and a UTF-8 sequence cut short. A rule
//! rules a format out where every completion would, as the third review asked, and does so whatever the text before
//! that character gives, with the length that the completions left wait for, as the fourth review asked
//! (`tentatively`). A high byte of 0 read alone, of UTF-16 stored most significant byte first, makes the character any
//! up to U+00FF: the spike read nothing of it, so that MicroDVD cut by the input's end inside its first line's eighth
//! character asked for 16 bytes of an input of 17, where the same line stored least significant byte first asks for
//! 18. Where one completion alone is left, it is the character.
//!
//! The spike of G3.5, deleted with the fourth part of the task, converted every byte held into a buffer of characters at each judgment; the text here
//! decodes each character from the bytes held when a rule asks for it, a small fixed state that needs no buffer, as
//! the other rules read their units, and counts it among the work that the rules do (`Progress::scan`).

use super::completions::Completions;
use super::unicode::{cut_sequence, utf8_class, utf16_class};
use crate::detect::constants::text::{HIGH_SURROGATES, NON_ASCII};
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Cut;
use crate::detect::progress::{Progress, Walker};
use crate::detect::view::View;
use crate::utilities::{
  UTF8_BYTE_ORDER_MARK, UTF16_BIG_ENDIAN_BYTE_ORDER_MARK, UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK, UTF16_UNIT_LENGTH,
};

/// How the input ends after the bytes read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
  /// The bytes read end before the input's end, which a limit or the pinned prefix kept from them.
  Open,
  /// The input ends inside a character or a byte order mark.
  Cut,
  /// The input ends after a whole character.
  Whole,
}

/// How the text reads its characters outside ASCII.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
  /// Each code unit outside ASCII is one character, `NON_ASCII`.
  Units,
  /// Each character is decoded as Unicode, and each of its code units outside ASCII is its class.
  Unicode,
}

/// The text of the bytes held from a view's start, one character a code unit, with what maps its positions back to
/// the input.
#[derive(Clone, Copy)]
pub(crate) struct Text<'view, 'held> {
  view: &'view View<'held>,
  bytes: &'held [u8],
  mark: usize,
  width: usize,
  big_endian: bool,
  reading: Reading,
  whole: usize,
  last: Option<(u8, usize)>,
  ending: Ending,
  tentative: Option<Completions>,
  real: bool,
}

impl<'view, 'held> Text<'view, 'held> {
  /// The text of `view`, each code unit outside ASCII one character, with a byte order mark of UTF-16 read where
  /// `utf16` allows one.
  pub(crate) fn of(view: &'view View<'held>, utf16: bool) -> Self {
    Self::read(view, utf16, Reading::Units)
  }

  /// The text of `view` decoded as Unicode, in UTF-16 after its byte order mark and in UTF-8 otherwise.
  pub(crate) fn unicode(view: &'view View<'held>) -> Self {
    Self::read(view, true, Reading::Unicode)
  }

  /// The text of `view` read as `reading` reads it.
  fn read(view: &'view View<'held>, utf16: bool, reading: Reading) -> Self {
    let bytes = view.rest(0);
    let marks = [
      (UTF8_BYTE_ORDER_MARK.as_slice(), true),
      (UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK.as_slice(), utf16),
      (UTF16_BIG_ENDIAN_BYTE_ORDER_MARK.as_slice(), utf16),
    ];
    let found = marks
      .into_iter()
      .filter(|(_, allowed)| *allowed)
      .map(|(mark, _)| mark)
      .find(|mark| bytes.starts_with(mark) || (!bytes.is_empty() && mark.starts_with(bytes)));
    let (mark, width, big_endian) = match found {
      Some(mark) if mark == UTF8_BYTE_ORDER_MARK => (mark.len(), 1, false),
      Some(mark) => (mark.len(), UTF16_UNIT_LENGTH, mark == UTF16_BIG_ENDIAN_BYTE_ORDER_MARK),
      None => (0, 1, false),
    };
    let body = bytes.len().saturating_sub(mark);
    let mut text = Self {
      view,
      bytes,
      mark,
      width,
      big_endian,
      reading,
      whole: body.checked_div(width).unwrap_or_default(),
      last: None,
      ending: Ending::Open,
      tentative: None,
      real: true,
    };
    let cut = text.cut();
    if let Some((whole, completions)) = cut {
      text.whole = whole;
      match completions.single() {
        Some(only) => text.last = Some(only),
        None => text.tentative = Some(completions),
      }
    }
    text.ending = match view.cut() {
      Cut::InputEnd if cut.is_none() && bytes.len() >= mark => Ending::Whole,
      Cut::InputEnd => Ending::Cut,
      Cut::Limit(_) | Cut::PinnedPrefix => Ending::Open,
    };
    text
  }

  /// The character that the end of the bytes read cuts, where one does: where it starts and what can complete it.
  fn cut(&self) -> Option<(usize, Completions)> {
    let unicode = self.reading == Reading::Unicode;
    if self.width == 1 {
      let lead = unicode.then(|| cut_sequence(self.bytes, self.mark)).flatten()?;
      return Some((
        lead.saturating_sub(self.mark),
        Completions::of_sequence(self.bytes.get(lead..)?),
      ));
    }
    let last = self.whole.checked_sub(1);
    let high = last.and_then(|index| Some((index, self.unit(index)?)));
    if let Some((index, high)) = high.filter(|(_, high)| unicode && HIGH_SURROGATES.contains(high)) {
      return Some((index, Completions::of_pair(high)));
    }
    let byte = self.bytes.get(self.offset(self.whole))?;
    Some((self.whole, Completions::of_unit(*byte, self.big_endian, unicode)))
  }

  /// The same text with `character`, which takes `units` code units, after its characters, whole, in place of the
  /// character of which the bytes read hold a part, and the input ending right after it where the input's end cut that
  /// character, or going on after it where a limit did. A rule over it keeps no place of its scans, which the bytes
  /// read do not fix.
  #[must_use]
  pub(crate) fn completed(&self, character: u8, units: usize) -> Self {
    Self {
      last: Some((character, units)),
      ending: if self.input_ended() {
        Ending::Whole
      } else {
        Ending::Open
      },
      tentative: None,
      real: false,
      ..*self
    }
  }

  /// The character at `index`, none past the characters.
  pub(crate) fn character(&self, index: usize) -> Option<u8> {
    if index >= self.whole {
      let within = |(_, units): &(u8, usize)| index < self.whole.saturating_add(*units);
      return self.last.filter(within).map(|(character, _)| character);
    }
    self.view.progress().scan(1);
    let ascii = |unit: u16| u8::try_from(unit).ok().filter(u8::is_ascii).unwrap_or(NON_ASCII);
    match (self.reading, self.width) {
      (Reading::Units, 1) => self.bytes.get(self.offset(index)).map(|byte| ascii(u16::from(*byte))),
      (Reading::Units, _) => self.unit(index).map(ascii),
      (Reading::Unicode, 1) => utf8_class(self.bytes, self.mark, self.offset(index)),
      (Reading::Unicode, _) => utf16_class(|index| self.unit(index).filter(|_| index < self.whole), index),
    }
  }

  /// The UTF-16 code unit at `index`, none where the bytes read do not hold it whole.
  fn unit(&self, index: usize) -> Option<u16> {
    let at = self.offset(index);
    let pair = [*self.bytes.get(at)?, *self.bytes.get(at.checked_add(1)?)?];
    Some(if self.big_endian {
      u16::from_be_bytes(pair)
    } else {
      u16::from_le_bytes(pair)
    })
  }

  /// The number of characters.
  pub(crate) fn length(&self) -> usize {
    self.whole.saturating_add(self.last.map_or(0, |(_, units)| units))
  }

  /// The character of ASCII that a low byte read alone gives where its high byte is 0, after the characters.
  pub(crate) fn tentative(&self) -> Option<u8> {
    self.tentative.and_then(Completions::ascii_alone)
  }

  /// Whether the input ended where the bytes read do, after a whole character.
  pub(crate) fn ended(&self) -> bool {
    self.ending == Ending::Whole
  }

  /// Whether the input's end cut the bytes read, though it may cut a character or a byte order mark, so that an input
  /// that ends where they would be whole can decide.
  pub(crate) fn input_ended(&self) -> bool {
    self.ending != Ending::Open
  }

  /// Whether a byte order mark starts the text.
  pub(crate) fn marked(&self) -> bool {
    self.mark > 0
  }

  /// The bytes of a code unit.
  pub(crate) fn width(&self) -> usize {
    self.width
  }
  /// The offset from the view's start of the end of the first `count` characters, the byte order mark included.
  pub(crate) fn offset(&self, count: usize) -> usize {
    self.mark.saturating_add(count.saturating_mul(self.width))
  }

  /// The evaluation that waits for the first `count` characters.
  pub(crate) fn pending(&self, count: usize) -> Evaluation {
    Evaluation::pending(self.view.absolute(self.offset(count)))
  }

  /// Whether the characters from `at` are `expected`: no match where one differs, a wait where too few were read.
  pub(crate) fn expect(&self, at: usize, expected: &[u8]) -> Result<(), Evaluation> {
    let mut compared = 0_usize;
    for (position, wanted) in (at..).zip(expected) {
      match self.character(position) {
        Some(character) if character == *wanted => compared = compared.saturating_add(1),
        Some(_) => return Err(Evaluation::NoMatch),
        None => break,
      }
    }
    if let Some(next) = expected.get(compared) {
      let adjacent = at.saturating_add(compared) == self.length();
      if adjacent && self.tentative().is_some_and(|tentative| tentative != *next) {
        return Err(Evaluation::NoMatch);
      }
      return Err(self.pending(at.saturating_add(expected.len())));
    }
    Ok(())
  }

  /// What the rules keep between the passes of detection.
  pub(crate) fn progress(&self) -> &Progress {
    self.view.progress()
  }

  /// The character at which `walker` from the character at `at` resumes, `at` where it kept no place, and never past
  /// the characters.
  pub(crate) fn resume(&self, walker: Walker, at: usize) -> usize {
    let passed = self.progress().resume(walker, self.key(at));
    at.saturating_add(passed).min(self.length().max(at))
  }

  /// Keeps that `walker` from the character at `at` passed every character before `end`, where the bytes read fix
  /// them: a completed text keeps nothing.
  pub(crate) fn keep(&self, walker: Walker, at: usize, end: usize) {
    let passed = end.saturating_sub(at);
    if self.real && passed > 0 {
      self.progress().keep(walker, self.key(at), passed);
    }
  }

  /// The offset from the input's start of the character at `at`, which names a scan from it.
  fn key(&self, at: usize) -> usize {
    self.view.absolute(self.offset(at))
  }
}

/// The evaluation of `rule` over `text`, where a character of which the bytes read hold a part follows its characters,
/// judged with each completion of that character (`Completions`). Where every completion rules the format out, the
/// bytes read do, whatever the characters before it give; otherwise those characters' match stands, and where they
/// wait, the least length that a completion left decides at: its own wait, or the end of the completed character where
/// it matches.
pub(crate) fn tentatively(text: &Text, rule: impl Fn(&Text) -> Evaluation) -> Evaluation {
  let evaluation = rule(text);
  let Some(completions) = text.tentative else {
    return evaluation;
  };
  let least = completions
    .judged()
    .filter_map(|(character, units)| {
      let completed = text.view.absolute(text.offset(text.length().saturating_add(units)));
      match rule(&text.completed(character, units)) {
        Evaluation::Pending(length) => Some(length),
        Evaluation::Match(_) | Evaluation::Family(_) => u64::try_from(completed).ok(),
        Evaluation::NoMatch => None,
      }
    })
    .min();
  match (evaluation, least) {
    (_, None) | (Evaluation::NoMatch, _) => Evaluation::NoMatch,
    (Evaluation::Pending(_), Some(least)) => Evaluation::Pending(least),
    (decided, Some(_)) => decided,
  }
}
