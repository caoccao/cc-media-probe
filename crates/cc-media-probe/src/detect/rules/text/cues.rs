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

//! What the runs of the subtitle formats of cues in lines share, MicroDVD's and SubRip's (`docs/design/detection.md`
//! sections 5.3 and 6): how a line's start fits a template, read up to the line's terminator, and the unit that the
//! bytes read end inside, which waits for the least characters that complete its template and then the rest of the
//! unit, as the third review of the G3.5 proposal asked, which read `{1234567890` at the input's end ask for 12
//! characters where `}{0}` completes it at 15, and a SubRip counter of 40 digits ask for 41.

use super::characters::Text;
use super::scans::{Scan, span};
use crate::detect::constants::text::{LINE_TERMINATORS, MANY_DIGITS, ONE_DIGIT, SEPARATOR, SEPARATORS};
use crate::detect::run::{Shape, Unit};

/// Why a unit of text is not whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shortfall {
  /// The bytes read end before it does: at least `header` more characters complete its header, which counts the run's
  /// last unit, and `rest` more after them complete the unit, its terminators included.
  Short { header: usize, rest: usize },
  /// A character rules it out.
  Invalid,
}

/// How the start of the line at `at` fits `template`, whose `MANY_DIGITS` stands for one digit or more, whose
/// `ONE_DIGIT` for one digit, whose `SEPARATOR` for a line terminator, a space or a tab, and whose every other
/// character for itself: where the template ends; where the characters end before it does, the characters that
/// complete it, each token left one, with `rest` more after them; ruled out where a character differs or the line's
/// terminator comes before the template's `SEPARATOR`.
pub(crate) fn judge(text: &Text, at: usize, template: &[u8], rest: usize) -> Result<usize, Shortfall> {
  let mut position = at;
  for (index, token) in template.iter().enumerate() {
    let Some(character) = text.character(position) else {
      let header = template.len().saturating_sub(index);
      return Err(Shortfall::Short { header, rest });
    };
    let end = match *token {
      SEPARATOR if SEPARATORS.contains(&character) => Some(position.saturating_add(1)),
      _ if LINE_TERMINATORS.contains(&character) => None,
      MANY_DIGITS => Some(span(text, Scan::Digits, position)).filter(|end| *end > position),
      ONE_DIGIT if character.is_ascii_digit() => Some(position.saturating_add(1)),
      literal if character == literal => Some(position.saturating_add(1)),
      _ => None,
    };
    position = end.ok_or(Shortfall::Invalid)?;
  }
  Ok(position)
}

/// The unit at `offset` that the bytes read end inside, which a shortfall describes.
pub(crate) fn unit_of(text: &Text, offset: usize, shortfall: Shortfall) -> Unit {
  match shortfall {
    Shortfall::Short { header, rest } => {
      let read = text.length().saturating_add(header);
      Unit::short_of(
        text.offset(read).saturating_sub(offset),
        text.offset(read.saturating_add(rest)).saturating_sub(offset),
      )
    }
    Shortfall::Invalid => Unit::Invalid,
  }
}

/// The shape of a run of `required` units of text, each of at least `smallest` characters, `ending` where the input's
/// end ends it, whose last counts after `last`.
pub(crate) fn text_shape(text: &Text, required: usize, (smallest, ending, last): (usize, usize, usize)) -> Shape {
  let width = text.width();
  Shape::new(required, smallest.saturating_mul(width), last.saturating_mul(width))
    .ended_by_the_input(ending.saturating_mul(width))
}
