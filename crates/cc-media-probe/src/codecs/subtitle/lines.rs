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

//! The lines of a text whose lines end as WebVTT's do, with a carriage return and a line feed, or with either alone
//! (WebVTT, section 4.1, "WebVTT line terminator"), which a VobSub index is read with too.

use super::constants::{CARRIAGE_RETURN, LINE_FEED, TERMINATOR_PAIR};

/// One line of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Line<'text> {
  /// The line's bytes, without its terminator.
  pub(super) bytes: &'text [u8],
  /// The place of the line's first byte in the text.
  pub(super) start: usize,
  /// The place after the line and its terminator.
  pub(super) next: usize,
  /// Whether the line's end is known: its terminator is there whole, or the text ends with it.
  pub(super) closed: bool,
}

/// The lines of `text` from a place on, where `whole` says that the text's end is known, so that nothing follows the
/// bytes held.
#[derive(Clone, Debug)]
pub(super) struct Lines<'text> {
  text: &'text [u8],
  whole: bool,
  position: usize,
}

impl<'text> Lines<'text> {
  pub(super) fn new(text: &'text [u8], whole: bool, position: usize) -> Lines<'text> {
    Lines { text, whole, position }
  }

  /// The place of the next line.
  pub(super) fn position(&self) -> usize {
    self.position
  }
}

impl<'text> Iterator for Lines<'text> {
  type Item = Line<'text>;

  /// The next line, none after the last: a text that ends with a terminator has no empty line after it.
  fn next(&mut self) -> Option<Line<'text>> {
    let start = self.position;
    let rest = self.text.get(start..).filter(|rest| !rest.is_empty())?;
    let length = rest
      .iter()
      .position(|&byte| byte == LINE_FEED || byte == CARRIAGE_RETURN)
      .unwrap_or(rest.len());
    let (bytes, terminator) = rest.split_at_checked(length)?;
    let (width, closed) = match terminator {
      [] => (0, self.whole),
      [CARRIAGE_RETURN, LINE_FEED, ..] => (TERMINATOR_PAIR, true),
      // A line feed can still follow a carriage return that ends the bytes held.
      [CARRIAGE_RETURN] => (1, self.whole),
      _ => (1, true),
    };
    let next = start.saturating_add(length).saturating_add(width);
    self.position = next;
    Some(Line {
      bytes,
      start,
      next,
      closed,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::{Line, Lines};

  fn lines(text: &[u8], whole: bool) -> Vec<(&[u8], usize, bool)> {
    Lines::new(text, whole, 0)
      .map(
        |Line {
           bytes, next, closed, ..
         }| (bytes, next, closed),
      )
      .collect()
  }

  #[test]
  fn ends_a_line_at_each_terminator() {
    let text = b"one\r\ntwo\nthree\r\rfour";
    let expected: [(&[u8], usize, bool); 5] = [
      (b"one", 5, true),
      (b"two", 9, true),
      (b"three", 15, true),
      (b"", 16, true),
      (b"four", 20, true),
    ];
    assert_eq!(lines(text, true), expected);
    // Without the text's end, its last line may go on.
    assert_eq!(lines(text, false).last(), Some(&(&b"four"[..], 20, false)));
    assert_eq!(lines(b"", true), []);
    assert_eq!(lines(b"\n", true), [(&b""[..], 1, true)]);
  }

  #[test]
  fn a_carriage_return_that_ends_the_bytes_held_may_be_half_a_terminator() {
    assert_eq!(lines(b"one\r", false), [(&b"one"[..], 4, false)]);
    assert_eq!(lines(b"one\r", true), [(&b"one"[..], 4, true)]);
    assert_eq!(lines(b"one\r\n", false), [(&b"one"[..], 5, true)]);
  }
}
