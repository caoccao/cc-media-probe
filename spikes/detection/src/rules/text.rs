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

//! Subtitle files of text whose first line or element is their own: SubStation Alpha (`kotus-ssa-v4-plus`, section
//! 4: "The line that says "[Script Info]" must be the first line"), WebVTT (W3C WebVTT, section 4.1: an optional byte
//! order mark, "WEBVTT", then a space, a tab or a line terminator), USF (`titlevision-usf`, the root element
//! `USFSubtitles`, after an XML prolog, W3C XML 1.0, sections 2.5, 2.6, 2.8 and 3.1) and VobSub (the pinned codec
//! draft, section 5.1: the index file's first line, `# VobSub index file, v7 (do not modify this line!)`, whose
//! version token ends at a space, a tab or a line terminator, as the review of the G3.5 proposal asked, which read
//! `v70` identified as version 7). Where the input's end cut the bytes read, an input that ends right after the first
//! line's magic decides, though the bytes end inside a character or a byte order mark, as the third review of the
//! proposal asked, which read a UTF-16 `[Script Info]` cut at its 27th byte ask for 30 where 28 identify it.

use crate::constants::text::{
  CARRIAGE_RETURN, LINE_FEED, MARKUP_CLOSE, SCRIPT_INFORMATION, SOLIDUS, SPACE, TAB, USF_ROOT, VOBSUB_FIRST_LINE,
  WEBVTT_MAGIC, XML_WHITE_SPACE,
};
use crate::evaluation::Evaluation;
use crate::level::Level;
use crate::rules::plain_text::{Text, tentatively};
use crate::rules::xml;
use crate::view::View;

fn certain(checked: Result<(), Evaluation>) -> Evaluation {
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// `magic` at the text's start, then one of `allowed`, or the input's end where `at_end` allows it: a wait for the
/// whole of it, the character after the magic included where the input goes on.
fn first_line(text: &Text, magic: &[u8], allowed: &[u8], at_end: bool) -> Result<(), Evaluation> {
  let ending = !(at_end && text.input_ended());
  match text.expect(0, magic) {
    Err(Evaluation::Pending(_)) => return Err(text.pending(magic.len().saturating_add(usize::from(ending)))),
    other => other?,
  }
  match text.characters().get(magic.len()) {
    Some(character) if allowed.contains(character) => Ok(()),
    Some(_) => Err(Evaluation::NoMatch),
    // A low byte read alone that is no permitted character rules the format out, whatever its high byte.
    None if text.tentative().is_some_and(|tentative| !allowed.contains(&tentative)) => Err(Evaluation::NoMatch),
    None if at_end && text.ended() => Ok(()),
    None => Err(text.pending(magic.len().saturating_add(1))),
  }
}

/// SubStation Alpha: "[Script Info]" as the first line.
pub fn substation_alpha(view: &View) -> Evaluation {
  let text = Text::of(view, true);
  certain(first_line(
    &text,
    SCRIPT_INFORMATION,
    &[LINE_FEED, CARRIAGE_RETURN],
    true,
  ))
}

/// WebVTT: "WEBVTT", then a space, a tab, a line terminator or the end of the input.
pub fn webvtt(view: &View) -> Evaluation {
  let text = Text::of(view, false);
  certain(first_line(
    &text,
    WEBVTT_MAGIC,
    &[SPACE, TAB, LINE_FEED, CARRIAGE_RETURN],
    true,
  ))
}

/// VobSub: the index file's first line up to its version, then a space, a tab, a line terminator or the input's end.
pub fn vobsub(view: &View) -> Evaluation {
  let text = Text::of(view, true);
  certain(first_line(
    &text,
    VOBSUB_FIRST_LINE,
    &[SPACE, TAB, LINE_FEED, CARRIAGE_RETURN],
    true,
  ))
}

/// USF: an XML prolog checked by its productions (`xml::prolog`), then the start tag of `USFSubtitles`, whose name
/// XML's white space, `>` or the `/>` of an empty element ends (W3C XML 1.0, sections 2.3 and 3.1), as the second
/// review of the proposal asked, which read `<USFSubtitles/no>` identified. A prolog or a root tag that the bytes read
/// cut short waits for the least input that can still hold the root: the rest of what is open, then its start tag.
pub fn usf(view: &View) -> Evaluation {
  tentatively(&Text::of(view, true), |text| {
    match xml::prolog(text.characters(), USF_ROOT) {
      Ok(at) => root_tag(text, at.saturating_add(USF_ROOT.len())),
      Err(Some(needed)) => text.pending(text.characters().len().saturating_add(needed)),
      Err(None) => Evaluation::NoMatch,
    }
  })
}

/// The character after the root's name at `at`: XML's white space or `>` ends it, and `/` with the `>` after it.
fn root_tag(text: &Text, at: usize) -> Evaluation {
  let characters = text.characters();
  let next = |position: usize| {
    characters
      .get(position)
      .copied()
      .or_else(|| (position == characters.len()).then(|| text.tentative()).flatten())
  };
  let whole = |position: usize| position < characters.len();
  match next(at) {
    Some(character) if XML_WHITE_SPACE.contains(&character) || character == MARKUP_CLOSE => {
      if whole(at) {
        Evaluation::Match(Level::Certain)
      } else {
        text.pending(at.saturating_add(1))
      }
    }
    Some(SOLIDUS) => {
      let close = at.saturating_add(1);
      match next(close) {
        Some(MARKUP_CLOSE) if whole(close) => Evaluation::Match(Level::Certain),
        Some(MARKUP_CLOSE) | None => text.pending(close.saturating_add(1)),
        Some(_) => Evaluation::NoMatch,
      }
    }
    Some(_) => Evaluation::NoMatch,
    None => text.pending(at.saturating_add(1)),
  }
}
