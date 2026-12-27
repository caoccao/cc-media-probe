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

//! USF (`titlevision-usf`: the root element `USFSubtitles`, after an XML prolog, W3C XML 1.0, sections 2.5, 2.6, 2.8
//! and 3.1), whose prolog `super::prolog` checks by its productions. The root's name ends at XML's white space, `>`
//! or the `/>` of an empty element (sections 2.3 and 3.1), as the second review of the G3.5 proposal asked, which read
//! `<USFSubtitles/no>` identified. A prolog or a root tag that the bytes read cut short waits for the least input that
//! can still hold the root: the rest of what is open, then its start tag.

use super::encoding::document_text;
use super::prolog::prolog;
use crate::detect::constants::text::{MARKUP_CLOSE, SOLIDUS, USF_ROOT, XML_WHITE_SPACE};
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::detect::rules::text::characters::{Text, tentatively};
use crate::detect::view::View;

/// USF: an XML prolog, then the start tag of `USFSubtitles`.
pub(crate) fn usf(view: &View) -> Evaluation {
  tentatively(&document_text(view), |text| match prolog(text, USF_ROOT) {
    Ok(at) => root_tag(text, at.saturating_add(USF_ROOT.len())),
    Err(Some(needed)) => text.pending(text.length().saturating_add(needed)),
    Err(None) => Evaluation::NoMatch,
  })
}

/// The character after the root's name at `at`: XML's white space or `>` ends it, and `/` with the `>` after it.
fn root_tag(text: &Text, at: usize) -> Evaluation {
  let length = text.length();
  let next = |position: usize| {
    text
      .character(position)
      .or_else(|| (position == length).then(|| text.tentative()).flatten())
  };
  let whole = |position: usize| position < length;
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
