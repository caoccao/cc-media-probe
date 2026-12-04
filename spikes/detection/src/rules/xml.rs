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

//! The prolog of an XML document before its root's start tag (W3C XML 1.0, Fifth Edition, section 2.8, `[22] prolog`),
//! checked by its productions, as the maintainer chose at the fourth review of the proposal, which read `<??>`, a
//! processing instruction without a target, and `<!DOCTYPE a?b>`, a stray character after the name, identify USF at
//! `Certain`: the XML declaration at the document's start (section 2.8, `[23]` to `[26]`; section 2.9, `[32]`;
//! section 4.3.3, `[80]` and `[81]`), comments (section 2.5, `[15]`, no `--` inside), processing instructions
//! (section 2.6, `[16]` and `[17]`, a target other than `xml`), white space and names (section 2.3, `[3]` to `[5]`),
//! and one document type declaration (section 2.8, `[28]`; section 4.2.2, `[75]`; section 2.3, `[11]` to `[13]`).
//! Its internal subset is a sequence of markup declarations, processing instructions, comments, parameter-entity
//! references and white space (section 2.8, `[28a]`, `[28b]` and `[29]`; section 4.1, `[69]`), each markup
//! declaration checked by its keyword, the white space after it, its quoted literals and its closing `>`: what lies
//! between them, a content model or an attribute type, is not checked. Characters below a space other than a tab,
//! a line feed and a carriage return are no XML characters (section 2.2, `[2] Char`).
//!
//! Each production is a template of tokens, matched greedily, which the grammar allows since no token can begin with
//! what the one before it consumes. Where the characters end inside a production, the least number of characters that
//! can still complete it is the rest of the token that they end in and the least of each token after it.

use crate::constants::text::{NON_ASCII, SPACE, XML_WHITE_SPACE};
use crate::constants::xml::{
  APOSTROPHE, BARE_PROCESSING, COMMENT, COMMENT_END, COMMENT_HYPHENS, CONTROL_CHARACTERS, DECLARATION_CLOSE,
  DECLARATION_STARTS, DOCUMENT_TYPE, ENCODING_DECLARATION, ENCODING_PUNCTUATION, NAME_PUNCTUATION,
  NAME_START_PUNCTUATION, PARAMETER_REFERENCE, PROCESSING, PUBLIC_DOCUMENT_TYPE, PUBLIC_PUNCTUATION, QUOTATION_MARK,
  RESERVED_TARGET, STANDALONE_DECLARATION, SUBSET_CLOSE, SUBSET_END, SUBSET_OPEN, SYSTEM_DOCUMENT_TYPE,
  VERSION_INFORMATION, XML_DECLARATION_END, XML_DECLARATION_START,
};

/// A token of a production's template, which matches as many characters as it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
  /// These characters.
  Literal(&'static [u8]),
  /// White space, one character or more, `[3] S`.
  Space,
  /// White space or none.
  OptionalSpace,
  /// A name, `[5] Name`.
  Name,
  /// A processing instruction's target, a name other than `xml` in any case, `[17] PITarget`.
  Target,
  /// An encoding's name, `[81] EncName`.
  EncodingName,
  /// One digit or more.
  Digits,
  /// A quotation mark or an apostrophe, which opens a literal that the same character closes.
  Open,
  /// The character that opened the literal.
  Close,
  /// A system literal's characters, any but the one that opened it, `[11] SystemLiteral`.
  SystemCharacters,
  /// A public identifier's characters but the one that opened it, `[12] PubidLiteral`.
  PublicCharacters,
  /// One of these words.
  Word(&'static [&'static [u8]]),
  /// Characters up to and including these, which end a processing instruction.
  Until(&'static [u8]),
  /// A comment's characters and its end: no two hyphens but in `-->`, `[15] Comment`.
  CommentText,
  /// A markup declaration's characters after its keyword, up to and including the `>` that no quoted literal holds.
  DeclarationRest,
}

/// How characters fit a template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
  /// The template matched up to this position.
  Whole(usize),
  /// The characters end inside it, and at least this many more complete it.
  Short(usize),
  /// A character rules it out.
  Mismatch,
}

impl Fit {
  /// The best of several fits of the same characters: a whole one, or the least short one.
  fn best(fits: impl IntoIterator<Item = Fit>) -> Fit {
    let mut best = Fit::Mismatch;
    for fit in fits {
      best = match (best, fit) {
        (Fit::Whole(_), _) | (Fit::Short(_), Fit::Mismatch) => best,
        (_, Fit::Whole(_)) | (Fit::Mismatch, _) => fit,
        (Fit::Short(first), Fit::Short(second)) => Fit::Short(first.min(second)),
      };
    }
    best
  }

  /// The same fit with `more` characters needed after it, where it is short.
  fn then(self, more: usize) -> Fit {
    match self {
      Fit::Short(needed) => Fit::Short(needed.saturating_add(more)),
      other => other,
    }
  }
}

/// Whether `character` is white space, `[3] S`.
fn white(character: u8) -> bool {
  XML_WHITE_SPACE.contains(&character)
}

/// Whether `character` is an XML character, `[2] Char`, as far as the text shows: every one outside ASCII is taken as
/// one.
fn allowed(character: u8) -> bool {
  character >= SPACE || CONTROL_CHARACTERS.contains(&character)
}

/// Whether `character` can start a name, `[4] NameStartChar`; every character outside ASCII is taken as one.
fn starts_name(character: u8) -> bool {
  character.is_ascii_alphabetic() || NAME_START_PUNCTUATION.contains(&character) || character == NON_ASCII
}

/// Whether `character` can continue a name, `[4a] NameChar`.
fn continues_name(character: u8) -> bool {
  starts_name(character) || character.is_ascii_digit() || NAME_PUNCTUATION.contains(&character)
}

/// The least characters of `token`.
fn least_of(token: Token) -> usize {
  match token {
    Token::Literal(characters) | Token::Until(characters) => characters.len(),
    Token::OptionalSpace | Token::SystemCharacters | Token::PublicCharacters => 0,
    Token::Word(words) => words.iter().map(|word| word.len()).min().unwrap_or_default(),
    Token::CommentText => COMMENT_END.len(),
    Token::DeclarationRest => DECLARATION_CLOSE.len(),
    Token::Space | Token::Name | Token::Target | Token::EncodingName | Token::Digits | Token::Open | Token::Close => 1,
  }
}

/// The characters from `at` while `holds` holds for each, and where they end.
fn span(characters: &[u8], at: usize, holds: impl Fn(u8) -> bool) -> usize {
  let rest = characters.get(at..).unwrap_or_default();
  at.saturating_add(rest.iter().take_while(|character| holds(**character)).count())
}

/// How a run of one character or more that `first` and `rest` allow fits at `at`: where it ends, or how it falls short.
fn run_of(characters: &[u8], at: usize, first: impl Fn(u8) -> bool, rest: impl Fn(u8) -> bool) -> Result<usize, Fit> {
  match characters.get(at) {
    None => Err(Fit::Short(1)),
    Some(character) if first(*character) => Ok(span(characters, at.saturating_add(1), rest)),
    Some(_) => Err(Fit::Mismatch),
  }
}

/// How one token fits at `at`, with the quote that opened the literal around it: where it ends, or how it falls short.
fn token_fit(characters: &[u8], at: usize, token: Token, quote: &mut u8) -> Result<usize, Fit> {
  let next = characters.get(at).copied();
  match token {
    Token::Literal(expected) => {
      let rest = characters.get(at..).unwrap_or_default();
      let compared = rest.len().min(expected.len());
      if rest.get(..compared) != expected.get(..compared) {
        return Err(Fit::Mismatch);
      }
      let missing = expected.len().saturating_sub(compared);
      if missing > 0 {
        Err(Fit::Short(missing))
      } else {
        Ok(at.saturating_add(expected.len()))
      }
    }
    Token::Space => run_of(characters, at, white, white),
    Token::OptionalSpace => Ok(span(characters, at, white)),
    Token::Name => run_of(characters, at, starts_name, continues_name),
    Token::Target => {
      let end = run_of(characters, at, starts_name, continues_name)?;
      let name = characters.get(at..end).unwrap_or_default();
      if !name.eq_ignore_ascii_case(RESERVED_TARGET) {
        Ok(end)
      } else if end == characters.len() {
        Err(Fit::Short(1))
      } else {
        Err(Fit::Mismatch)
      }
    }
    Token::EncodingName => run_of(
      characters,
      at,
      |character| character.is_ascii_alphabetic(),
      |character| character.is_ascii_alphanumeric() || ENCODING_PUNCTUATION.contains(&character),
    ),
    Token::Digits => run_of(
      characters,
      at,
      |character| character.is_ascii_digit(),
      |character| character.is_ascii_digit(),
    ),
    Token::Open => match next {
      None => Err(Fit::Short(1)),
      Some(character) if character == QUOTATION_MARK || character == APOSTROPHE => {
        *quote = character;
        Ok(at.saturating_add(1))
      }
      Some(_) => Err(Fit::Mismatch),
    },
    Token::Close => match next {
      None => Err(Fit::Short(1)),
      Some(character) if character == *quote => Ok(at.saturating_add(1)),
      Some(_) => Err(Fit::Mismatch),
    },
    Token::SystemCharacters => {
      let end = span(characters, at, |character| character != *quote && allowed(character));
      match characters.get(end) {
        Some(character) if *character != *quote => Err(Fit::Mismatch),
        _ => Ok(end),
      }
    }
    Token::PublicCharacters => {
      let public = |character: u8| {
        character != *quote && (character.is_ascii_alphanumeric() || PUBLIC_PUNCTUATION.contains(&character))
      };
      let end = span(characters, at, public);
      match characters.get(end) {
        Some(character) if *character != *quote => Err(Fit::Mismatch),
        _ => Ok(end),
      }
    }
    Token::Word(words) => {
      let rest = characters.get(at..).unwrap_or_default();
      if let Some(word) = words.iter().find(|word| rest.starts_with(word)) {
        return Ok(at.saturating_add(word.len()));
      }
      words
        .iter()
        .filter(|word| word.starts_with(rest))
        .map(|word| word.len().saturating_sub(rest.len()))
        .min()
        .map_or(Err(Fit::Mismatch), |needed| Err(Fit::Short(needed)))
    }
    Token::Until(end) => until(characters, at, end),
    Token::CommentText => comment_text(characters, at),
    Token::DeclarationRest => declaration_rest(characters, at),
  }
}

/// Characters up to and including `end`, each an XML character: where they end, or how many more can still end them,
/// those of `end` that the characters' last do not begin.
fn until(characters: &[u8], at: usize, end: &[u8]) -> Result<usize, Fit> {
  let rest = characters.get(at..).unwrap_or_default();
  let found = rest.windows(end.len()).position(|candidate| candidate == end);
  let scanned = found.map_or(rest.len(), |found| found.saturating_add(end.len()));
  if !rest
    .get(..scanned)
    .unwrap_or_default()
    .iter()
    .all(|character| allowed(*character))
  {
    return Err(Fit::Mismatch);
  }
  if let Some(found) = found {
    return Ok(at.saturating_add(found).saturating_add(end.len()));
  }
  let begun = (1..end.len())
    .rev()
    .find(|count| end.get(..*count).is_some_and(|start| rest.ends_with(start)))
    .unwrap_or_default();
  Err(Fit::Short(end.len().saturating_sub(begun)))
}

/// A comment's characters from `at` and its end: the first two hyphens must be the start of `-->`.
fn comment_text(characters: &[u8], at: usize) -> Result<usize, Fit> {
  let rest = characters.get(at..).unwrap_or_default();
  let Some(hyphens) = rest
    .windows(COMMENT_HYPHENS.len())
    .position(|candidate| candidate == COMMENT_HYPHENS)
  else {
    return until(characters, at, COMMENT_END);
  };
  let after = hyphens.saturating_add(COMMENT_HYPHENS.len());
  match rest.get(after) {
    None => until(characters, at, COMMENT_END),
    Some(character) if DECLARATION_CLOSE.contains(character) => until(characters, at, COMMENT_END),
    Some(_) => Err(Fit::Mismatch),
  }
}

/// A markup declaration's characters from `at`, up to and including its closing `>`, which no quoted literal holds:
/// where it ends, or how many more can still end it, the quote that closes an open literal and the `>`.
fn declaration_rest(characters: &[u8], at: usize) -> Result<usize, Fit> {
  let mut quote: Option<u8> = None;
  for (position, character) in characters.iter().enumerate().skip(at) {
    if !allowed(*character) {
      return Err(Fit::Mismatch);
    }
    match quote {
      Some(open) if *character == open => quote = None,
      None if *character == QUOTATION_MARK || *character == APOSTROPHE => quote = Some(*character),
      None if DECLARATION_CLOSE.contains(character) => return Ok(position.saturating_add(1)),
      Some(_) | None => {}
    }
  }
  Err(Fit::Short(
    usize::from(quote.is_some()).saturating_add(DECLARATION_CLOSE.len()),
  ))
}

/// How the characters from `at` fit `template`.
pub fn fit(characters: &[u8], at: usize, template: &[Token]) -> Fit {
  let mut position = at;
  let mut quote = QUOTATION_MARK;
  for (index, token) in template.iter().enumerate() {
    match token_fit(characters, position, *token, &mut quote) {
      Ok(end) => position = end,
      Err(Fit::Short(needed)) => {
        let after: usize = template
          .get(index.saturating_add(1)..)
          .unwrap_or_default()
          .iter()
          .map(|token| least_of(*token))
          .sum();
        return Fit::Short(needed.saturating_add(after));
      }
      Err(other) => return other,
    }
  }
  Fit::Whole(position)
}

/// How the characters from `at` fit the template that `parts` make, each part with whether it may be left out.
fn fit_parts(characters: &[u8], at: usize, parts: &[(&[Token], bool)]) -> Fit {
  let mut templates: Vec<Vec<Token>> = vec![Vec::new()];
  for (part, optional) in parts {
    let with: Vec<Vec<Token>> = templates
      .iter()
      .map(|template| template.iter().chain(part.iter()).copied().collect())
      .collect();
    if *optional {
      templates.extend(with);
    } else {
      templates = with;
    }
  }
  Fit::best(templates.iter().map(|template| fit(characters, at, template)))
}

/// How the XML declaration fits at `at`, `[23] XMLDecl`.
fn xml_declaration(characters: &[u8], at: usize) -> Fit {
  let start: &[Token] = &[Token::Literal(XML_DECLARATION_START)];
  fit_parts(
    characters,
    at,
    &[
      (start, false),
      (VERSION_INFORMATION, false),
      (ENCODING_DECLARATION, true),
      (STANDALONE_DECLARATION, true),
      (XML_DECLARATION_END, false),
    ],
  )
}

/// How a markup declaration, a processing instruction or a comment of an internal subset fits at `at`, `[29]
/// markupdecl`.
fn markup_declaration(characters: &[u8], at: usize) -> Fit {
  let declarations = DECLARATION_STARTS.map(|start| [Token::Literal(start), Token::Space, Token::DeclarationRest]);
  Fit::best(
    declarations
      .iter()
      .map(|template| fit(characters, at, template))
      .chain([BARE_PROCESSING, PROCESSING, COMMENT].map(|template| fit(characters, at, template))),
  )
}

/// How an internal subset from `at`, after its `[`, fits up to the end of its document type declaration, `[28b]
/// intSubset`; the least that completes it counts its `]` and the declaration's `>`.
fn internal_subset(characters: &[u8], at: usize) -> Fit {
  let closing = SUBSET_CLOSE.len().saturating_add(DECLARATION_CLOSE.len());
  let mut position = at;
  loop {
    position = span(characters, position, white);
    let fit = match characters.get(position) {
      None => return Fit::Short(closing),
      Some(character) if SUBSET_CLOSE.contains(character) => return fit(characters, position, SUBSET_END),
      Some(_) => Fit::best([
        fit(characters, position, PARAMETER_REFERENCE),
        markup_declaration(characters, position),
      ]),
    };
    match fit {
      Fit::Whole(end) => position = end,
      other => return other.then(closing),
    }
  }
}

/// How the document type declaration fits at `at`, `[28] doctypedecl`: its name and external identifier, then its
/// internal subset or its `>`.
fn document_type(characters: &[u8], at: usize) -> Fit {
  let heads =
    [DOCUMENT_TYPE, SYSTEM_DOCUMENT_TYPE, PUBLIC_DOCUMENT_TYPE].map(|template| match fit(characters, at, template) {
      Fit::Whole(end) => match characters.get(end) {
        None => Fit::Short(DECLARATION_CLOSE.len()),
        Some(character) if DECLARATION_CLOSE.contains(character) => Fit::Whole(end.saturating_add(1)),
        Some(character) if *character == SUBSET_OPEN => internal_subset(characters, end.saturating_add(1)),
        Some(_) => Fit::Mismatch,
      },
      other => other.then(DECLARATION_CLOSE.len()),
    });
  Fit::best(heads)
}

/// Where the root's start tag, whose name with its `<` is `root`, starts after the prolog of `characters`: `Err(None)`
/// where a character rules the prolog out, and where the characters end first, the least number of characters more
/// that can still hold the root's start tag and the character after its name. The XML declaration comes first, at the
/// document's start, and one document type declaration at most, as the fourth review of the proposal asked, which read
/// `<!DOCTYPE a><!D` wait for a second one.
pub fn prolog(characters: &[u8], root: &'static [u8]) -> Result<usize, Option<usize>> {
  let after = root.len().saturating_add(1);
  let mut position = 0;
  let mut declared = false;
  loop {
    let first = position == 0;
    position = span(characters, position, white);
    let tag = fit(characters, position, &[Token::Literal(root)]);
    if let Fit::Whole(_) = tag {
      return Ok(position);
    }
    let document = if declared {
      Fit::Mismatch
    } else {
      document_type(characters, position)
    };
    let declaration = if first && position == 0 {
      xml_declaration(characters, position)
    } else {
      Fit::Mismatch
    };
    let others = Fit::best(
      [BARE_PROCESSING, PROCESSING, COMMENT]
        .map(|template| fit(characters, position, template))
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
          .filter_map(|fit| match fit {
            Fit::Short(needed) => Some(needed),
            Fit::Whole(_) | Fit::Mismatch => None,
          })
          .min();
        return Err(least);
      }
    }
  }
}
