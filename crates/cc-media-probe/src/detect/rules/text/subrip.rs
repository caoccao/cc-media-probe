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

//! SubRip (`loc-subrip`: a numeric counter, a time line "hours:minutes:seconds,milliseconds --> …", the text, then a
//! blank line; the counter may share the time line), a weak signature checked as a run of cues
//! (`docs/design/detection.md` section 6). A cue is whole once it holds a line of text, as the review of the G3.5
//! proposal asked, which read three counters and time lines without text identified at `High`. Its end time ends at a
//! line terminator, a space or a tab, after which the rest of the line is passed over, as the maintainer chose at the
//! review of the third part of plan Phase 3, task 18, which read end times `00:00:01,0000` identify SubRip; the
//! coordinates that some files write after the end time follow a space. The blank lines before
//! a cue, its counter's and hours' digits, the rest of its time line, and its lines of text up to the blank line are
//! scans that keep their place between passes (`super::scans`), its lines of text from the first that the last pass
//! had not passed whole (`Walker::Cue`).

use super::characters::{Text, tentatively};
use super::cues::{Shortfall, judge, text_shape, unit_of};
use super::scans::{Scan, line_end, span};
use crate::detect::constants::text::{
  LINE_TERMINATORS, SMALLEST_SUBRIP_CUE, SPACE, SUBRIP_COUNTER, SUBRIP_CUE_HEADER, SUBRIP_CUE_REST, SUBRIP_RUN,
  SUBRIP_TIMES, TERMINATOR_LENGTH,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::progress::Walker;
use crate::detect::run::{Unit, run};
use crate::detect::view::View;

/// SubRip: a run of cues, each a counter, a time line, at least one line of text, and a blank line.
pub(crate) fn subrip(view: &View) -> Evaluation {
  tentatively(&Text::of(view, true), |text| cues(view, text))
}

/// The run of the cues of `text`.
fn cues(view: &View, text: &Text) -> Evaluation {
  let cue = SMALLEST_SUBRIP_CUE;
  let ending = cue.saturating_sub(TERMINATOR_LENGTH.saturating_add(TERMINATOR_LENGTH));
  let shape = text_shape(text, SUBRIP_RUN, (cue, ending, SUBRIP_CUE_HEADER));
  let mut at = 0_usize;
  run(view, text.offset(0), &shape, |_, offset, position| {
    at = span(text, Scan::Terminators, at);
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
        Unit::Valid(text.offset(next).saturating_sub(offset))
      }
      Err(shortfall) => unit_of(text, offset, shortfall),
    }
  })
}

/// A cue's counter and time line from `at`: where its text starts and whether a terminator ended the time line; where
/// the bytes read end first, the characters that its header still needs, a separator, a line terminator or a space,
/// before the time line and the character after its end time among them.
fn cue_header(text: &Text, at: usize) -> Result<(usize, bool), Shortfall> {
  let short = |header: usize| Shortfall::Short {
    header,
    rest: SUBRIP_CUE_REST,
  };
  if text.character(at).is_none() {
    return Err(short(SUBRIP_CUE_HEADER));
  }
  let digits = judge(text, at, SUBRIP_COUNTER, SUBRIP_CUE_REST)?;
  let times = match text.character(digits) {
    None => return Err(short(SUBRIP_TIMES.len().saturating_add(TERMINATOR_LENGTH))),
    Some(SPACE) => digits.saturating_add(1),
    Some(character) if LINE_TERMINATORS.contains(&character) => {
      let next = line_end(text, digits).next;
      if text.character(next).is_none() {
        return Err(short(SUBRIP_TIMES.len()));
      }
      next
    }
    Some(_) => return Err(Shortfall::Invalid),
  };
  let separator = judge(text, times, SUBRIP_TIMES, SUBRIP_CUE_REST)?.saturating_sub(1);
  let line = line_end(text, separator);
  Ok((line.next, line.terminated))
}

/// What follows a cue's time line: its lines of text, then a blank line or the input's end; where the bytes read end
/// first, the line terminators and the character of text that the cue still needs. The lines resume from the first
/// that an earlier pass had not passed whole, after one of text at least.
fn cue_end(text: &Text, (first, terminated): (usize, bool)) -> Result<usize, Shortfall> {
  if !terminated {
    return Err(Shortfall::Short {
      header: 0,
      rest: TERMINATOR_LENGTH.saturating_add(SUBRIP_CUE_REST),
    });
  }
  let mut next = text.resume(Walker::Cue, first);
  let mut has_text = next > first;
  loop {
    if text.character(next).is_none() {
      if text.ended() && has_text {
        return Ok(next);
      }
      let rest = if has_text { TERMINATOR_LENGTH } else { SUBRIP_CUE_REST };
      return Err(Shortfall::Short { header: 0, rest });
    }
    let line = line_end(text, next);
    if line.end == next {
      return if has_text {
        Ok(line.next)
      } else {
        Err(Shortfall::Invalid)
      };
    }
    has_text = true;
    if !line.terminated {
      if text.ended() {
        return Ok(line.next);
      }
      let rest = TERMINATOR_LENGTH.saturating_add(TERMINATOR_LENGTH);
      return Err(Shortfall::Short { header: 0, rest });
    }
    next = line.next;
    if line.settled {
      text.keep(Walker::Cue, first, next);
    }
  }
}
