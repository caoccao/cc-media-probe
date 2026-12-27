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

//! WebVTT, sections 4.1 and 6.1: the signature line of a header text and the blocks after it, up to the first cue or
//! the text's end, as the parsing algorithm collects them. The lines right after the signature line belong to the
//! header itself and are passed over up to the first empty one, and so is every block but the style blocks and the
//! regions, the comments among them. A block whose third line or a later one holds "-->" ends before that line, which
//! begins a cue; one whose first or second line holds it is a cue.

use super::constants::{BYTE_ORDER_MARK, REGION, SIGNATURE, SPACE, STYLE, TABULATION};
use crate::codecs::subtitle::constants::{CARRIAGE_RETURN, LINE_FEED};
use crate::codecs::subtitle::lines::{Line, Lines};
use crate::details::webvtt::constants::ARROW;

/// Why no further block of the text is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
  /// The text ends.
  Whole,
  /// A cue begins, which ends the header.
  Cue,
  /// The bytes held end before the block does.
  Cut,
  /// The text lacks its signature, or its bytes are not UTF-8.
  Fault,
}

/// The kind of a block that the details keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
  Style,
  Region,
}

/// A part of the text, from one place to another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Part {
  pub(super) start: usize,
  pub(super) end: usize,
}

impl Part {
  /// The bytes of the part in `text`.
  pub(super) fn of(self, text: &[u8]) -> &[u8] {
    text.get(self.start..self.end).unwrap_or_default()
  }
}

/// The text of `line` once its end is known. Bytes that are not UTF-8 are a fault wherever the line ends, but for the
/// first bytes of a character that the bytes held cut, so that no cut hides one.
fn text_of<'text>(line: &Line<'text>) -> Result<&'text str, End> {
  match str::from_utf8(line.bytes) {
    Ok(text) if line.closed => Ok(text),
    Err(error) if line.closed || error.error_len().is_some() => Err(End::Fault),
    _ => Err(End::Cut),
  }
}

/// The signature line of `text`: where the lines after it begin, and the text on the line after the signature, without
/// the white space around it.
pub(super) fn signature(text: &[u8], whole: bool) -> Result<(usize, Part), End> {
  let cut = |expected: &[u8], found: &[u8]| {
    if !whole && expected.starts_with(found) {
      End::Cut
    } else {
      End::Fault
    }
  };
  let begin = if text.starts_with(BYTE_ORDER_MARK) {
    BYTE_ORDER_MARK.len()
  } else if !text.is_empty() && BYTE_ORDER_MARK.starts_with(text) {
    return Err(cut(BYTE_ORDER_MARK, text));
  } else {
    0
  };
  let rest = text.get(begin..).unwrap_or_default();
  let Some(after) = rest.strip_prefix(SIGNATURE) else {
    return Err(cut(SIGNATURE, rest));
  };
  let place = begin.saturating_add(SIGNATURE.len());
  match after.first() {
    None if whole => return Ok((place, Part::default())),
    None => return Err(End::Cut),
    Some(&(SPACE | TABULATION | LINE_FEED | CARRIAGE_RETURN)) => {}
    Some(_) => return Err(End::Fault),
  }
  let line = Lines::new(text, whole, place).next().ok_or(End::Cut)?;
  let on_the_line = text_of(&line)?;
  let trimmed = on_the_line.trim();
  let before = on_the_line.len().saturating_sub(on_the_line.trim_start().len());
  let start = line.start.saturating_add(before);
  Ok((
    line.next,
    Part {
      start,
      end: start.saturating_add(trimmed.len()),
    },
  ))
}

/// The style blocks and the regions of a header text, from the line after its signature.
pub(super) struct Blocks<'text> {
  text: &'text [u8],
  lines: Lines<'text>,
  whole: bool,
  in_header: bool,
  kept: usize,
}

impl<'text> Blocks<'text> {
  pub(super) fn new(text: &'text [u8], whole: bool, position: usize) -> Blocks<'text> {
    Blocks {
      text,
      lines: Lines::new(text, whole, position),
      whole,
      in_header: true,
      kept: position,
    }
  }

  /// The place after the last block read whole.
  pub(super) fn kept(&self) -> usize {
    self.kept
  }

  /// The next line, whose text is known to its end or holds "-->" already.
  fn line(&mut self) -> Result<(Line<'text>, &'text str), End> {
    let Some(line) = self.lines.next() else {
      return Err(if self.whole { End::Whole } else { End::Cut });
    };
    // A line that holds "-->" begins a cue, whatever follows it.
    let valid = line.bytes.utf8_chunks().next().map(|chunk| chunk.valid());
    match valid.filter(|text| text.contains(ARROW)) {
      Some(text) => Ok((line, text)),
      None => text_of(&line).map(|text| (line, text)),
    }
  }

  /// The next style block or region, with the lines after its first, or why there is none.
  pub(super) fn next_block(&mut self) -> Result<(Kind, &'text [u8]), End> {
    while self.in_header {
      let (_, text) = self.line()?;
      if text.contains(ARROW) {
        return Err(End::Cue);
      }
      self.in_header = !text.is_empty();
    }
    loop {
      let (first, name) = self.line()?;
      if name.contains(ARROW) {
        return Err(End::Cue);
      }
      if name.is_empty() {
        continue;
      }
      let body = self.body(first.next)?;
      self.kept = self.lines.position();
      if let Some(kind) = kind(name)
        && body.start < body.end
      {
        return Ok((kind, body.of(self.text)));
      }
    }
  }

  /// The lines of a block after its first, which end at an empty line, at the text's end or before a line that begins
  /// a cue.
  fn body(&mut self, start: usize) -> Result<Part, End> {
    let mut body = Part { start, end: start };
    loop {
      let before = self.lines.clone();
      match self.line() {
        Ok((_, text)) if text.contains(ARROW) => {
          if body.end == body.start {
            return Err(End::Cue);
          }
          self.lines = before;
          return Ok(body);
        }
        Ok((line, text)) if !text.is_empty() => body.end = line.start.saturating_add(line.bytes.len()),
        Ok(_) | Err(End::Whole) => return Ok(body),
        Err(end) => return Err(end),
      }
    }
  }
}

/// The kind of the block whose first line is `name`: "STYLE" or "REGION", with white space alone after it.
fn kind(name: &str) -> Option<Kind> {
  let named = |word: &str| {
    name
      .strip_prefix(word)
      .is_some_and(|rest| rest.bytes().all(|byte| byte.is_ascii_whitespace()))
  };
  if named(STYLE) {
    Some(Kind::Style)
  } else if named(REGION) {
    Some(Kind::Region)
  } else {
    None
  }
}
