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

//! Subtitle files of cues in lines, weak signatures checked as runs: SubRip (`loc-subrip`: a numeric counter, a time
//! line "hours:minutes:seconds,milliseconds --> …", the text, then a blank line; the counter may share the time line)
//! and MicroDVD (`multimedia-wiki-microdvd`: `{START_FRAME}{END_FRAME}` before each line's text). A SubRip cue is
//! whole once it holds a line of text, as the review of the G3.5 proposal asked, which read three counters and time
//! lines without text identified at `High`. A unit that the bytes read end inside waits for the least characters that
//! complete its template and then the rest of the unit, as the third review of the proposal asked, which read
//! `{1234567890` at the input's end ask for 12 characters where `}{0}` completes it at 15, and a counter of 40 digits
//! ask for 41.

use crate::constants::text::{
  MICRODVD_RUN, MICRODVD_TEMPLATE, SMALLEST_MICRODVD_LINE, SMALLEST_SUBRIP_CUE, SPACE, SUBRIP_COUNTER,
  SUBRIP_CUE_HEADER, SUBRIP_CUE_REST, SUBRIP_RUN, SUBRIP_TIMES, TERMINATOR_LENGTH,
};
use crate::evaluation::Evaluation;
use crate::rules::plain_text::{Fit, Line, Text, fit, tentatively};
use crate::run::{Shape, Unit, run};
use crate::view::View;

/// Why a unit of text is not whole.
#[derive(Clone, Copy)]
enum Shortfall {
  /// The bytes read end before it does: at least `header` more characters complete its header, which counts the run's
  /// last unit, and `rest` more after them complete the unit, its terminators included.
  Short { header: usize, rest: usize },
  /// A character rules it out.
  Invalid,
}

/// How the start of `line` fits `template`: the characters matched; where the bytes read end inside the line before the
/// template does, the characters that complete it, with `rest` more after them; ruled out where its terminator ends it
/// first.
fn judge(line: &Line, template: &[u8], rest: usize) -> Result<usize, Shortfall> {
  match fit(line.characters, template) {
    Fit::Whole(length) => Ok(length),
    Fit::Prefix(header) if !line.terminated => Err(Shortfall::Short { header, rest }),
    Fit::Prefix(_) | Fit::Mismatch => Err(Shortfall::Invalid),
  }
}

/// The unit at `offset` that the bytes read end inside, which a shortfall describes.
fn unit_of(text: &Text, offset: usize, shortfall: Shortfall) -> Unit {
  match shortfall {
    Shortfall::Short { header, rest } => {
      let read = text.characters().len().saturating_add(header);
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
fn text_shape(text: &Text, required: usize, (smallest, ending, last): (usize, usize, usize)) -> Shape {
  let width = text.width();
  Shape::new(required, smallest.saturating_mul(width), last.saturating_mul(width))
    .ended_by_the_input(ending.saturating_mul(width))
}

/// MicroDVD: a run of lines that each start with two frame numbers in braces.
pub fn microdvd(view: &View) -> Evaluation {
  tentatively(&Text::of(view, true), |text| microdvd_lines(view, text))
}

fn microdvd_lines(view: &View, text: &Text) -> Evaluation {
  let template = SMALLEST_MICRODVD_LINE;
  let line_length = template.saturating_add(TERMINATOR_LENGTH);
  let shape = text_shape(text, MICRODVD_RUN, (line_length, template, template));
  let mut at = 0_usize;
  run(view, text.offset(0), &shape, |_, offset, position| {
    let Some(line) = text.line(at) else {
      let shortfall = Shortfall::Short {
        header: template,
        rest: TERMINATOR_LENGTH,
      };
      return unit_of(text, offset, shortfall);
    };
    if let Err(shortfall) = judge(&line, MICRODVD_TEMPLATE, TERMINATOR_LENGTH) {
      return unit_of(text, offset, shortfall);
    }
    if !line.terminated && !text.ended() && position.saturating_add(1) < MICRODVD_RUN {
      let shortfall = Shortfall::Short {
        header: 0,
        rest: TERMINATOR_LENGTH,
      };
      return unit_of(text, offset, shortfall);
    }
    let start = at;
    at = line.next;
    Unit::Valid(text.offset(line.next).saturating_sub(text.offset(start)).max(1))
  })
}

/// What follows a SubRip cue's time line: its text lines, then a blank line or the input's end; where the bytes read
/// end first, the line terminators and the character of text that the cue still needs.
fn cue_end(text: &Text, after: (usize, bool)) -> Result<usize, Shortfall> {
  let (mut next, mut terminated) = after;
  let mut has_text = false;
  loop {
    if !terminated {
      if text.ended() && has_text {
        return Ok(next);
      }
      let rest = if has_text {
        TERMINATOR_LENGTH.saturating_add(TERMINATOR_LENGTH)
      } else {
        SUBRIP_CUE_REST
      };
      return Err(Shortfall::Short { header: 0, rest });
    }
    match text.line(next) {
      Some(line) if line.characters.is_empty() && line.terminated => {
        return if has_text {
          Ok(line.next)
        } else {
          Err(Shortfall::Invalid)
        };
      }
      Some(line) => {
        has_text = true;
        (next, terminated) = (line.next, line.terminated);
      }
      None if text.ended() && has_text => return Ok(next),
      None => {
        let rest = if has_text {
          TERMINATOR_LENGTH
        } else {
          SUBRIP_CUE_REST.saturating_sub(TERMINATOR_LENGTH)
        };
        return Err(Shortfall::Short { header: 0, rest });
      }
    }
  }
}

/// A SubRip cue's counter and time line from `at`: where its text starts and whether a terminator ended the time line;
/// where the bytes read end first, the characters that its header still needs, a separator, a line terminator or a
/// space, before the time line among them.
fn cue_header(text: &Text, at: usize) -> Result<(usize, bool), Shortfall> {
  let short = |header: usize| Shortfall::Short {
    header,
    rest: SUBRIP_CUE_REST,
  };
  let counter = text.line(at).ok_or(short(SUBRIP_CUE_HEADER))?;
  let digits = match judge(&counter, SUBRIP_COUNTER, SUBRIP_CUE_REST) {
    Ok(digits) => digits,
    Err(Shortfall::Short { .. }) => return Err(short(SUBRIP_CUE_HEADER)),
    Err(Shortfall::Invalid) => return Err(Shortfall::Invalid),
  };
  if digits == counter.characters.len() {
    if !counter.terminated {
      return Err(short(SUBRIP_TIMES.len().saturating_add(TERMINATOR_LENGTH)));
    }
    let times = text.line(counter.next).ok_or(short(SUBRIP_TIMES.len()))?;
    judge(&times, SUBRIP_TIMES, SUBRIP_CUE_REST)?;
    return Ok((times.next, times.terminated));
  }
  let rest = counter.characters.get(digits..).unwrap_or_default();
  let times = rest.strip_prefix(&[SPACE]).ok_or(Shortfall::Invalid)?;
  let shared = Line {
    characters: times,
    next: counter.next,
    terminated: counter.terminated,
  };
  judge(&shared, SUBRIP_TIMES, SUBRIP_CUE_REST)?;
  Ok((counter.next, counter.terminated))
}

/// SubRip: a run of cues, each a counter, a time line, at least one line of text, and a blank line.
pub fn subrip(view: &View) -> Evaluation {
  tentatively(&Text::of(view, true), |text| subrip_cues(view, text))
}

fn subrip_cues(view: &View, text: &Text) -> Evaluation {
  let cue = SMALLEST_SUBRIP_CUE;
  let ending = cue.saturating_sub(TERMINATOR_LENGTH.saturating_add(TERMINATOR_LENGTH));
  let shape = text_shape(text, SUBRIP_RUN, (cue, ending, SUBRIP_CUE_HEADER));
  let mut at = 0_usize;
  run(view, text.offset(0), &shape, |_, offset, position| {
    while let Some(blank) = text
      .line(at)
      .filter(|line| line.characters.is_empty() && line.terminated)
    {
      at = blank.next;
    }
    let start = at;
    let header = match cue_header(text, at) {
      Ok(header) => header,
      Err(shortfall) => return unit_of(text, offset, shortfall),
    };
    if position.saturating_add(1) == SUBRIP_RUN {
      return Unit::Valid(1);
    }
    match cue_end(text, header) {
      Ok(next) => {
        at = next;
        Unit::Valid(text.offset(next).saturating_sub(text.offset(start)))
      }
      Err(shortfall) => unit_of(text, offset, shortfall),
    }
  })
}
