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

//! MicroDVD (`multimedia-wiki-microdvd`: `{START_FRAME}{END_FRAME}` before each line's text), a weak signature checked
//! as a run of lines (`docs/design/detection.md` section 6). A line's frame numbers and its text up to its terminator
//! are scans that keep their place between passes (`super::scans`).

use super::characters::{Text, tentatively};
use super::cues::{Shortfall, judge, text_shape, unit_of};
use super::scans::line_end;
use crate::detect::constants::text::{MICRODVD_RUN, MICRODVD_TEMPLATE, SMALLEST_MICRODVD_LINE, TERMINATOR_LENGTH};
use crate::detect::evaluation::Evaluation;
use crate::detect::run::{Unit, run};
use crate::detect::view::View;

/// MicroDVD: a run of lines that each start with two frame numbers in braces.
pub(crate) fn microdvd(view: &View) -> Evaluation {
  tentatively(&Text::of(view, true), |text| lines(view, text))
}

/// The run of the lines of `text`.
fn lines(view: &View, text: &Text) -> Evaluation {
  let template = SMALLEST_MICRODVD_LINE;
  let line_length = template.saturating_add(TERMINATOR_LENGTH);
  let shape = text_shape(text, MICRODVD_RUN, (line_length, template, template));
  let mut at = 0_usize;
  run(view, text.offset(0), &shape, |_, offset, position| {
    if text.character(at).is_none() {
      let shortfall = Shortfall::Short {
        header: template,
        rest: TERMINATOR_LENGTH,
      };
      return unit_of(text, offset, shortfall);
    }
    let end = match judge(text, at, MICRODVD_TEMPLATE, TERMINATOR_LENGTH) {
      Ok(end) => end,
      Err(shortfall) => return unit_of(text, offset, shortfall),
    };
    let line = line_end(text, end);
    if !line.terminated && !text.ended() && position.saturating_add(1) < MICRODVD_RUN {
      let shortfall = Shortfall::Short {
        header: 0,
        rest: TERMINATOR_LENGTH,
      };
      return unit_of(text, offset, shortfall);
    }
    at = line.next;
    Unit::Valid(text.offset(line.next).saturating_sub(offset).max(1))
  })
}
