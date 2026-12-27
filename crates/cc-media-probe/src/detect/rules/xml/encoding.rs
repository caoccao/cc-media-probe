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

//! How the rules read an XML document's characters (W3C XML 1.0, Fifth Edition, section 4.3.3): decoded as Unicode,
//! in UTF-16 or UTF-8 by its byte order mark, and in UTF-8 where it has none ("it is also a fatal error if an XML entity
//! contains no encoding declaration and its content is not legal UTF-8 or UTF-16"), unless its XML declaration names
//! another encoding. The rules decode no other encoding, so a document in one keeps each byte outside ASCII a
//! character that a name may start with or hold, `NON_ASCII`, as the maintainer chose at the review of the third part
//! of plan Phase 3, task 18.

use super::tokens::{fit_tokens, spells};
use crate::detect::constants::xml::{
  ENCODING_DECLARATION, UTF8_ENCODING_NAME, VERSION_INFORMATION, XML_DECLARATION_HEAD,
};
use crate::detect::rules::text::characters::Text;
use crate::detect::rules::text::fit::Fit;
use crate::detect::view::View;

/// The text of the XML document of `view`, decoded as Unicode unless its declaration names an encoding other than
/// UTF-8.
pub(crate) fn document_text<'view, 'held>(view: &'view View<'held>) -> Text<'view, 'held> {
  let units = Text::of(view, true);
  if units.marked() || !declares_another(&units) {
    Text::unicode(view)
  } else {
    units
  }
}

/// Whether the whole XML declaration at the start of `text` names an encoding other than UTF-8, in any case.
fn declares_another(text: &Text) -> bool {
  let parts = [XML_DECLARATION_HEAD, VERSION_INFORMATION, ENCODING_DECLARATION];
  let Fit::Whole(end) = fit_tokens(text, 0, parts.into_iter().flat_map(|part| part.iter().copied())) else {
    return false;
  };
  let close = end.saturating_sub(1);
  let named = close.checked_sub(UTF8_ENCODING_NAME.len()).is_some_and(|start| {
    let quoted = start.checked_sub(1).and_then(|open| text.character(open)) == text.character(close);
    quoted && spells(text, start, UTF8_ENCODING_NAME)
  });
  !named
}
