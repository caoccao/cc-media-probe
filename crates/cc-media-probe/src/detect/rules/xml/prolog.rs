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

//! The prolog of an XML document before its root's start tag (W3C XML 1.0, Fifth Edition, section 2.8, `[22]
//! prolog`), checked by its productions, as the maintainer chose at the fourth review of the G3.5 proposal, which read
//! `<??>`, a processing instruction without a target, and `<!DOCTYPE a?b>`, a stray character after the name, identify
//! USF at `Certain`: the XML declaration at the document's start (section 2.8, `[23]` to `[26]`; section 2.9, `[32]`;
//! section 4.3.3, `[80]` and `[81]`), comments (section 2.5, `[15]`, no `--` inside), processing instructions
//! (section 2.6, `[16]` and `[17]`, a target other than `xml`), white space and names (section 2.3, `[3]` to `[5]`),
//! and one document type declaration (section 2.8, `[28]`; section 4.2.2, `[75]`; section 2.3, `[11]` to `[13]`).
//! Its internal subset is a sequence of markup declarations, processing instructions, comments, parameter-entity
//! references and white space (section 2.8, `[28a]`, `[28b]` and `[29]`; section 4.1, `[69]`), each markup
//! declaration checked by its keyword, the white space after it, its quoted literals and its closing `>`: what lies
//! between them, a content model or an attribute type, is not checked. Characters below a space other than a tab,
//! a line feed and a carriage return are no XML characters (section 2.2, `[2] Char`).
//!
//! The prolog's productions and its internal subset's declarations have no bound in number, so each walk resumes at
//! the first production that the last pass had not passed whole (`Walker::Prolog` and `Walker::Subset`), as the ISO
//! walk resumes at its next box.

use super::tokens::{Token, fit, fit_tokens};
use crate::detect::constants::xml::{
  BARE_PROCESSING, COMMENT, DECLARATION_CLOSE, DECLARATION_STARTS, DOCUMENT_TYPE, ENCODING_DECLARATION,
  PARAMETER_REFERENCE, PROCESSING, PUBLIC_DOCUMENT_TYPE, STANDALONE_DECLARATION, SUBSET_CLOSE, SUBSET_END, SUBSET_OPEN,
  SYSTEM_DOCUMENT_TYPE, VERSION_INFORMATION, XML_DECLARATION_END, XML_DECLARATION_HEAD,
};
use crate::detect::progress::Walker;
use crate::detect::rules::text::characters::Text;
use crate::detect::rules::text::fit::Fit;
use crate::detect::rules::text::scans::{Scan, span};

/// How the XML declaration fits at `at`, `[23] XMLDecl`: the best of its forms with and without each of its optional
/// parts, `[80] EncodingDecl` and `[32] SDDecl`.
fn xml_declaration(text: &Text, at: usize) -> Fit {
  let forms = [None, Some(ENCODING_DECLARATION)].into_iter().flat_map(|encoding| {
    [None, Some(STANDALONE_DECLARATION)].into_iter().map(move |standalone| {
      let parts = [
        Some(XML_DECLARATION_HEAD),
        Some(VERSION_INFORMATION),
        encoding,
        standalone,
        Some(XML_DECLARATION_END),
      ];
      fit_tokens(
        text,
        at,
        parts.into_iter().flatten().flat_map(|part| part.iter().copied()),
      )
    })
  });
  Fit::best(forms)
}

/// How a markup declaration, a processing instruction or a comment of an internal subset fits at `at`, `[29]
/// markupdecl`.
fn markup_declaration(text: &Text, at: usize) -> Fit {
  let declarations = DECLARATION_STARTS.map(|start| [Token::Literal(start), Token::Space, Token::DeclarationRest]);
  Fit::best(
    declarations
      .iter()
      .map(|template| fit(text, at, template))
      .chain([BARE_PROCESSING, PROCESSING, COMMENT].map(|template| fit(text, at, template))),
  )
}

/// How an internal subset from `at`, after its `[`, fits up to the end of its document type declaration, `[28b]
/// intSubset`, from the first declaration that an earlier pass had not passed whole; the least that completes it
/// counts its `]` and the declaration's `>`.
fn internal_subset(text: &Text, at: usize) -> Fit {
  let closing = SUBSET_CLOSE.len().saturating_add(DECLARATION_CLOSE.len());
  let mut position = text.resume(Walker::Subset, at);
  loop {
    position = span(text, Scan::WhiteSpace, position);
    let fit = match text.character(position) {
      None => return Fit::Short(closing),
      Some(character) if SUBSET_CLOSE.contains(&character) => return fit(text, position, SUBSET_END),
      Some(_) => Fit::best([
        fit(text, position, PARAMETER_REFERENCE),
        markup_declaration(text, position),
      ]),
    };
    match fit {
      Fit::Whole(end) => {
        position = end;
        text.keep(Walker::Subset, at, end);
      }
      other => return other.then(closing),
    }
  }
}

/// How the document type declaration fits at `at`, `[28] doctypedecl`: its name and external identifier, then its
/// internal subset or its `>`.
fn document_type(text: &Text, at: usize) -> Fit {
  let heads =
    [DOCUMENT_TYPE, SYSTEM_DOCUMENT_TYPE, PUBLIC_DOCUMENT_TYPE].map(|template| match fit(text, at, template) {
      Fit::Whole(end) => match text.character(end) {
        None => Fit::Short(DECLARATION_CLOSE.len()),
        Some(character) if DECLARATION_CLOSE.contains(&character) => Fit::Whole(end.saturating_add(1)),
        Some(SUBSET_OPEN) => internal_subset(text, end.saturating_add(1)),
        Some(_) => Fit::Mismatch,
      },
      other => other.then(DECLARATION_CLOSE.len()),
    });
  Fit::best(heads)
}

/// Where the root's start tag, whose name with its `<` is `root`, starts after the prolog of `text`: `Err(None)` where
/// a character rules the prolog out, and where the characters end first, the least number of characters more that can
/// still hold the root's start tag and the character after its name. The XML declaration comes first, at the
/// document's start, and one document type declaration at most, as the fourth review of the G3.5 proposal asked,
/// which read `<!DOCTYPE a><!D` wait for a second one. The walk resumes after the last production that an earlier pass
/// passed whole, with whether a document type declaration was among them.
pub(crate) fn prolog(text: &Text, root: &'static [u8]) -> Result<usize, Option<usize>> {
  let after = root.len().saturating_add(1);
  let declared_at = text.resume(Walker::Prolog(true), 0);
  let (mut position, mut declared) = if declared_at > 0 {
    (declared_at, true)
  } else {
    (text.resume(Walker::Prolog(false), 0), false)
  };
  loop {
    let first = position == 0;
    position = span(text, Scan::WhiteSpace, position);
    let tag = fit(text, position, &[Token::Literal(root)]);
    if let Fit::Whole(_) = tag {
      return Ok(position);
    }
    let document = if declared {
      Fit::Mismatch
    } else {
      document_type(text, position)
    };
    let declaration = if first && position == 0 {
      xml_declaration(text, position)
    } else {
      Fit::Mismatch
    };
    let others = Fit::best(
      [BARE_PROCESSING, PROCESSING, COMMENT]
        .map(|template| fit(text, position, template))
        .into_iter()
        .chain([declaration]),
    );
    match (document, others) {
      (Fit::Whole(end), _) => {
        declared = true;
        position = end;
      }
      (_, Fit::Whole(end)) => position = end,
      _ => {
        let least = [tag.then(1), document.then(after), others.then(after)]
          .into_iter()
          .filter_map(Fit::needed)
          .min();
        return Err(least);
      }
    }
    text.keep(Walker::Prolog(declared), 0, position);
  }
}
