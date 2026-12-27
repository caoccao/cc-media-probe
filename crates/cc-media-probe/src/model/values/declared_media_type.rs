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

//! A media type that a file declares, such as a Matroska attachment's `FileMediaType` or a picture's MIME type. The
//! whole declaration is checked before anything of it is kept, as the review of plan Phase 3, task 10, asked, which
//! found `text/plain;garbage` kept and `text/plain ; charset=UTF-8` refused: it is a `media-type` of RFC 9110 section
//! 8.3.1, `type "/" subtype parameters`, with the type and the subtype each a restricted name of RFC 6838 section 4.2,
//! which a letter or a digit starts and at most 126 letters, digits and `!#$&-^_.+` follow, and the parameters those of
//! RFC 9110 section 5.6.6, `*( OWS ";" OWS [ parameter ] )`, each `parameter-name "=" parameter-value` with no white
//! space around the `=`, the name a restricted name too (RFC 6838 section 4.3) and never given twice in any case, "an
//! error" there, and the value a `token` or a `quoted-string` (RFC 9110 sections 5.6.2 and 5.6.4), as the maintainer
//! chose at that review. "Both top-level type and subtype names are case-insensitive", so the media type is the type
//! and the subtype in lowercase, without the parameters, as the maintainer chose at that task. Text that is no media
//! type gives none, so the media type is absent with a diagnostic, and the details keep the declared text. The list
//! that compares the parameters' names is working memory that the walk requires, so the source gives back optional
//! memory before its limit is named, and a declaration of fewer than two parameters, whose names cannot repeat, needs
//! none, as the second review of that task asked.

use super::constants::{
  BACKSLASH, LONGEST_RESTRICTED_NAME, MEDIA_TYPE_SEPARATOR, OBSOLETE_TEXT, OPTIONAL_WHITE_SPACE, PARAMETER_SEPARATOR,
  QUOTE, RESTRICTED_NAME_SYMBOLS, TOKEN_SYMBOLS, VALUE_SEPARATOR, VISIBLE_CHARACTERS,
};
use crate::Limit;
use crate::input::Workspace;

/// The bytes of a declaration, read from the front.
struct Cursor<'text> {
  /// The bytes still to be read.
  rest: &'text [u8],
}

impl<'text> Cursor<'text> {
  /// The next bytes while `accepted` holds of each.
  fn take_while(&mut self, accepted: impl Fn(u8) -> bool) -> &'text [u8] {
    let length = self
      .rest
      .iter()
      .position(|byte| !accepted(*byte))
      .unwrap_or(self.rest.len());
    let (taken, rest) = self.rest.split_at(length);
    self.rest = rest;
    taken
  }

  /// Whether the next byte is `expected`, which is then read.
  fn take(&mut self, expected: u8) -> bool {
    let Some((&first, rest)) = self.rest.split_first() else {
      return false;
    };
    if first == expected {
      self.rest = rest;
    }
    first == expected
  }

  /// A restricted name of RFC 6838 section 4.2, or `None` where the next bytes start none.
  fn restricted_name(&mut self) -> Option<&'text [u8]> {
    let name = self.take_while(|byte| byte.is_ascii_alphanumeric() || RESTRICTED_NAME_SYMBOLS.contains(&byte));
    let starts = name.first().is_some_and(u8::is_ascii_alphanumeric);
    (starts && name.len() <= LONGEST_RESTRICTED_NAME).then_some(name)
  }

  /// Whether the next bytes are a parameter's value: a token, or a quoted string with its quoted pairs.
  fn value(&mut self) -> bool {
    if !self.take(QUOTE) {
      return !self
        .take_while(|byte| byte.is_ascii_alphanumeric() || TOKEN_SYMBOLS.contains(&byte))
        .is_empty();
    }
    loop {
      self.take_while(|byte| byte != QUOTE && byte != BACKSLASH && (is_white_space(byte) || is_quoted_text(byte)));
      if self.take(QUOTE) {
        return true;
      }
      let Some((&BACKSLASH, [quoted, rest @ ..])) = self.rest.split_first() else {
        return false;
      };
      if !is_white_space(*quoted) && !is_quoted_text(*quoted) {
        return false;
      }
      self.rest = rest;
    }
  }
}

/// Whether `byte` is optional white space.
fn is_white_space(byte: u8) -> bool {
  OPTIONAL_WHITE_SPACE.contains(&byte)
}

/// Whether `byte` is a visible character or `obs-text`, which a quoted string and a quoted pair hold.
fn is_quoted_text(byte: u8) -> bool {
  VISIBLE_CHARACTERS.contains(&byte) || OBSOLETE_TEXT.contains(&byte)
}

/// Each parameter's name of the declaration's `parameters`, given to `each`, or `false` where they are no parameters.
fn parameters<'text>(parameters: &'text [u8], mut each: impl FnMut(&'text [u8])) -> bool {
  let mut cursor = Cursor { rest: parameters };
  while !cursor.rest.is_empty() {
    cursor.take_while(is_white_space);
    if !cursor.take(PARAMETER_SEPARATOR) {
      return false;
    }
    cursor.take_while(is_white_space);
    if cursor.rest.is_empty() || cursor.rest.first() == Some(&PARAMETER_SEPARATOR) {
      continue;
    }
    let Some(name) = cursor.restricted_name() else {
      return false;
    };
    if !cursor.take(VALUE_SEPARATOR) || !cursor.value() {
      return false;
    }
    each(name);
  }
  true
}

/// Whether no two of the `count` names that `parameters` give are equal in any case, sorted in a list charged to the
/// working memory where there are two or more.
fn has_distinct_names(parameters_text: &[u8], count: usize, workspace: &mut Workspace<'_>) -> Result<bool, Limit> {
  if count <= 1 {
    return Ok(true);
  }
  let mut names: Vec<&[u8]> = workspace.require(|budget| budget.try_allocate(count))?;
  parameters(parameters_text, |name| names.push(name));
  names.sort_unstable_by(|first, second| {
    first
      .iter()
      .map(u8::to_ascii_lowercase)
      .cmp(second.iter().map(u8::to_ascii_lowercase))
  });
  let distinct = names
    .iter()
    .zip(names.iter().skip(1))
    .all(|(first, second)| !first.eq_ignore_ascii_case(second));
  workspace.budget().free(names);
  Ok(distinct)
}

/// The media type that `text` declares, as `type/subtype` in lowercase, kept in the retained data at exactly its length,
/// or `None` where it declares none.
pub(super) fn type_and_subtype(text: &[u8], workspace: &mut Workspace<'_>) -> Result<Option<String>, Limit> {
  let mut cursor = Cursor { rest: text };
  let named =
    cursor.restricted_name().is_some() && cursor.take(MEDIA_TYPE_SEPARATOR) && cursor.restricted_name().is_some();
  let rest = cursor.rest;
  let mut count = 0_usize;
  if !named || !parameters(rest, |_| count = count.saturating_add(1)) || !has_distinct_names(rest, count, workspace)? {
    return Ok(None);
  }
  let declared = text.get(..text.len().saturating_sub(rest.len())).unwrap_or_default();
  let mut media_type = workspace.budget().retain_text(declared, 0)?;
  media_type.make_ascii_lowercase();
  Ok(Some(media_type))
}

#[cfg(test)]
mod tests {
  use super::type_and_subtype;
  use crate::input::tests::OptionalBlocks;
  use crate::input::{Budget, NoOptionalMemory, Workspace};
  use crate::{Limit, Limits};

  fn declared(text: &str) -> Option<String> {
    let mut budget = Budget::new(&Limits::new());
    type_and_subtype(text.as_bytes(), &mut Workspace::new(&mut budget, &mut NoOptionalMemory)).unwrap()
  }

  #[test]
  fn keeps_the_type_and_subtype_in_lowercase() {
    // The examples of RFC 9110 section 8.3.1, and the names that RFC 6838 section 4.2 allows.
    for (text, media_type) in [
      ("image/JPEG", "image/jpeg"),
      ("application/vnd.ms-asf", "application/vnd.ms-asf"),
      ("image/svg+xml", "image/svg+xml"),
      ("application/problem+json", "application/problem+json"),
      ("text/html;charset=utf-8", "text/html"),
      ("Text/HTML;Charset=\"utf-8\"", "text/html"),
      ("text/html; charset=\"utf-8\"", "text/html"),
      ("text/plain ; charset=UTF-8", "text/plain"),
      ("text/plain;\tformat=flowed ;delsp=yes", "text/plain"),
      ("text/plain;", "text/plain"),
      ("text/plain; ;a=b", "text/plain"),
      ("text/plain;title=\"a \\\"b\\\" \\\\ c\"", "text/plain"),
      ("text/plain;title=\"caf\u{e9}\"", "text/plain"),
      ("text/plain;a=!#$%&'*+-.^_`|~0", "text/plain"),
      ("a!#$&-^_.+/0z", "a!#$&-^_.+/0z"),
    ] {
      assert_eq!(declared(text).as_deref(), Some(media_type), "{text}");
    }
    assert!(declared(&format!("image/{}", "a".repeat(127))).is_some());
  }

  #[test]
  fn refuses_text_that_is_no_media_type() {
    // A FLAC picture's link marker (RFC 9639 section 8.8); names that start with a symbol, are empty or too long, or
    // hold another character; white space where none may stand; and parameters that are malformed or given twice.
    let long = format!("image/{}", "a".repeat(128));
    for text in [
      "-->",
      "image",
      "/png",
      "image/",
      ".image/png",
      "image/-png",
      "image/png/x",
      "image/png ",
      " image/png",
      "image / png",
      "image/p ng",
      "image/pñg",
      &long,
      "text/plain;garbage",
      "text/plain;charset=\"UTF-8",
      "text/plain;\0",
      "text/plain;charset =UTF-8",
      "text/plain;charset= UTF-8",
      "text/plain;charset=",
      "text/plain;charset=UTF 8",
      "text/plain;charset=a\"b",
      "text/plain;title=\"a\\",
      "text/plain;title=\"a\u{7}\"",
      "text/plain;*name=a",
      "text/plain;a=b;A=c",
      "text/plain charset=UTF-8",
    ] {
      assert_eq!(declared(text), None, "{text}");
    }
  }

  #[test]
  fn keeps_the_media_type_within_the_limits() {
    let (mut budget, mut room) = (Budget::new(&Limits::new().with_retained_data(9)), NoOptionalMemory);
    let workspace = &mut Workspace::new(&mut budget, &mut room);
    assert_eq!(
      type_and_subtype(b"Image/PNG; a=b", workspace),
      Ok(Some("image/png".to_owned()))
    );
    assert_eq!(type_and_subtype(b"image/png", workspace), Err(Limit::RetainedData));
    // Each name takes 16 bytes of the list that compares them: 2 fit in 32 bytes, 3 do not.
    let mut none = Budget::new(&Limits::new().with_retained_data(0));
    let empty = &mut Workspace::new(&mut none, &mut room);
    assert_eq!(type_and_subtype(b"text/plain;garbage", empty), Ok(None));
    assert_eq!(empty.budget().exhausted(), []);
    let mut small = Budget::new(&Limits::new().with_working_memory(32));
    let small = &mut Workspace::new(&mut small, &mut room);
    assert_eq!(
      type_and_subtype(b"text/plain;a=b;c=d;e=f", small),
      Err(Limit::WorkingMemory)
    );
    assert_eq!(
      type_and_subtype(b"text/plain;a=b;c=d", small),
      Ok(Some("text/plain".to_owned()))
    );
  }

  #[test]
  fn needs_no_list_for_one_parameter_and_takes_back_optional_memory_for_more() {
    // The second review of plan Phase 3, task 10, found one parameter refused by a working memory of 0 bytes, and the
    // list of two names refused while optional cache blocks held the working memory.
    let (mut none, mut room) = (Budget::new(&Limits::new().with_working_memory(0)), NoOptionalMemory);
    let empty = &mut Workspace::new(&mut none, &mut room);
    for text in [&b"text/plain;a=b"[..], b"text/plain", b"text/plain; ;a=\"b\";"] {
      assert_eq!(type_and_subtype(text, empty), Ok(Some("text/plain".to_owned())));
    }
    assert_eq!(empty.budget().exhausted(), []);
    let mut budget = Budget::new(&Limits::new().with_working_memory(32));
    budget.try_charge_memory(32).unwrap();
    let mut cache = OptionalBlocks(32);
    let workspace = &mut Workspace::new(&mut budget, &mut cache);
    assert_eq!(
      type_and_subtype(b"text/plain;a=b;c=d", workspace),
      Ok(Some("text/plain".to_owned()))
    );
    assert_eq!(workspace.budget().exhausted(), []);
    assert_eq!(workspace.budget().working_memory(), 0);
    assert_eq!(cache.0, 0);
  }
}
