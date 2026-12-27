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

//! Subtitle files of text whose first line is their own (`docs/design/detection.md` section 3): SubStation Alpha
//! (`kotus-ssa-v4-plus`, section 4: "The line that says "[Script Info]" must be the first line"), WebVTT (W3C WebVTT,
//! section 4.1: an optional byte order mark, "WEBVTT", then a space, a tab or a line terminator) and VobSub
//! (`ietf-draft-cellar-codec`, section 5.1: the index file's first line, `# VobSub index file, v7 (do not modify this
//! line!)`, whose version token ends at a space, a tab or a line terminator, as the review of the G3.5 proposal asked,
//! which read `v70` identified as version 7). Where the input's end cut the bytes read, an input that ends right after
//! the first line's magic decides, though the bytes end inside a character or a byte order mark, as the third review
//! of the proposal asked, which read a UTF-16 `[Script Info]` cut at its 27th byte ask for 30 where 28 identify it.

use super::characters::Text;
use crate::detect::constants::text::{
  AFTER_MAGIC, LINE_TERMINATORS, SCRIPT_INFORMATION, VOBSUB_FIRST_LINE, WEBVTT_MAGIC,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::detect::view::View;

/// `magic` at the text's start, then one of `allowed` or the input's end: a certain match, or a wait for the whole of
/// it, the character after the magic included where the input goes on.
fn first_line(text: &Text, magic: &[u8], allowed: &[u8]) -> Evaluation {
  let ending = !text.input_ended();
  match text.expect(0, magic) {
    Err(Evaluation::Pending(_)) => return text.pending(magic.len().saturating_add(usize::from(ending))),
    Err(evaluation) => return evaluation,
    Ok(()) => {}
  }
  match text.character(magic.len()) {
    Some(character) if allowed.contains(&character) => Evaluation::Match(Level::Certain),
    Some(_) => Evaluation::NoMatch,
    // A low byte read alone that is no permitted character rules the format out, whatever its high byte.
    None if text.tentative().is_some_and(|tentative| !allowed.contains(&tentative)) => Evaluation::NoMatch,
    None if text.ended() => Evaluation::Match(Level::Certain),
    None => text.pending(magic.len().saturating_add(1)),
  }
}

/// SubStation Alpha: "[Script Info]" as the first line.
pub(crate) fn substation_alpha(view: &View) -> Evaluation {
  first_line(&Text::of(view, true), SCRIPT_INFORMATION, &LINE_TERMINATORS)
}

/// WebVTT: "WEBVTT", then a space, a tab, a line terminator or the end of the input.
pub(crate) fn webvtt(view: &View) -> Evaluation {
  first_line(&Text::of(view, false), WEBVTT_MAGIC, &AFTER_MAGIC)
}

/// VobSub: the index file's first line up to its version, then a space, a tab, a line terminator or the input's end.
pub(crate) fn vobsub(view: &View) -> Evaluation {
  first_line(&Text::of(view, true), VOBSUB_FIRST_LINE, &AFTER_MAGIC)
}
