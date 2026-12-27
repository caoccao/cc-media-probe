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

//! The declared media types of the values' target, checked against a model of RFC 9110 sections 8.3.1 and 5.6 and RFC
//! 6838 sections 4.2 and 4.3, written apart from the library's parser as a machine of states that reads one byte at a
//! time, with sets of characters of its own, as the review of plan Phase 3, task 10, asked, which found the refusal of
//! `application/problem+json` passed: a media type exactly where the model ends the text in a state that may end it
//! and no parameter's name comes twice, and then the declared type and subtype in lowercase, which give themselves
//! again. The model reads the declaration's raw bytes, as the library does, so that a quoted value's `obs-text`, a
//! byte from 0x80 on that is not UTF-8, reaches both, as the second review of that task asked, which found such a
//! value rejected before the conversion ran. The parameters' names are compared as borrowed slices of the text,
//! sorted in place, as the third review of that task asked, which found a copy of every name and of their list.

use std::cmp::Ordering;

use super::checked::outcome;
use super::constants::{
  BACKSLASH, DOUBLE_QUOTE, LONGEST_NAME, OBSOLETE_TEXT_START, OPTIONAL_WHITE_SPACE, PARAMETER_SEPARATOR,
  RESTRICTED_SYMBOLS, TOKEN_CHARACTERS, TYPE_SEPARATOR, VALUE_SEPARATOR, VISIBLE_END, VISIBLE_START,
};
use crate::input::{Budget, NoOptionalMemory, Workspace};
use crate::model::MediaType;
use crate::{Limit, Limits};

/// Where the model is in a declaration.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
  /// In the type, after this many characters.
  Type(usize),
  /// In the subtype, after this many characters.
  Subtype(usize),
  /// In white space after the subtype or a value, before a `;`.
  Space,
  /// After a `;`, in white space or before a parameter.
  Separated,
  /// In a parameter's name, after this many characters.
  Name(usize),
  /// After a name's `=`.
  Equals,
  /// In a value that is a token.
  Token,
  /// In a quoted value.
  Quoted,
  /// After a backslash in a quoted value.
  Pair,
  /// After a quoted value's closing quote.
  Closed,
  /// Past what a media type may hold.
  Refused,
}

/// Whether `byte` may stand in a restricted name, first or not.
fn is_restricted(byte: u8, first: bool) -> bool {
  byte.is_ascii_alphanumeric() || !first && RESTRICTED_SYMBOLS.as_bytes().contains(&byte)
}

/// The state after `byte` in `state`, with the length of a name taken one character further.
fn next(state: State, byte: u8) -> State {
  let white = OPTIONAL_WHITE_SPACE.as_bytes().contains(&byte);
  let visible = (VISIBLE_START..=VISIBLE_END).contains(&byte) || byte >= OBSOLETE_TEXT_START;
  match state {
    State::Type(length) if byte == TYPE_SEPARATOR && length > 0 => State::Subtype(0),
    State::Type(length) if is_restricted(byte, length == 0) && length < LONGEST_NAME => {
      State::Type(length.saturating_add(1))
    }
    State::Subtype(length) if is_restricted(byte, length == 0) && length < LONGEST_NAME => {
      State::Subtype(length.saturating_add(1))
    }
    State::Subtype(length) | State::Name(length) if length == 0 => State::Refused,
    State::Subtype(_) | State::Token | State::Closed | State::Space if white => State::Space,
    State::Subtype(_) | State::Token | State::Closed | State::Space | State::Separated
      if byte == PARAMETER_SEPARATOR =>
    {
      State::Separated
    }
    State::Separated if white => State::Separated,
    State::Separated if is_restricted(byte, true) => State::Name(1),
    State::Name(length) if is_restricted(byte, false) && length < LONGEST_NAME => State::Name(length.saturating_add(1)),
    State::Name(_) if byte == VALUE_SEPARATOR => State::Equals,
    State::Equals if byte == DOUBLE_QUOTE => State::Quoted,
    State::Equals | State::Token if TOKEN_CHARACTERS.as_bytes().contains(&byte) || byte.is_ascii_alphanumeric() => {
      State::Token
    }
    State::Quoted if byte == DOUBLE_QUOTE => State::Closed,
    State::Quoted if byte == BACKSLASH => State::Pair,
    State::Quoted | State::Pair if white || visible => State::Quoted,
    _ => State::Refused,
  }
}

/// The order of the names `first` and `second`, byte by byte with the letters of either case taken as one, and the
/// shorter first where one begins the other.
fn folded(first: &[u8], second: &[u8]) -> Ordering {
  first
    .iter()
    .zip(second)
    .map(|(left, right)| left.to_ascii_lowercase().cmp(&right.to_ascii_lowercase()))
    .find(|order| order.is_ne())
    .unwrap_or_else(|| first.len().cmp(&second.len()))
}

/// The type and subtype in lowercase that the model takes `text` to declare, or `None`.
fn modeled(text: &[u8]) -> Option<String> {
  let (mut state, mut subtype_end, mut names) = (State::Type(0), None, Vec::new());
  let mut name_start = 0;
  for (position, &byte) in text.iter().enumerate() {
    let after = next(state, byte);
    if matches!(state, State::Subtype(_)) && !matches!(after, State::Subtype(_)) {
      subtype_end = Some(position);
    }
    if after == State::Name(1) {
      name_start = position;
    }
    if after == State::Equals {
      names.push(text.get(name_start..position)?);
    }
    state = after;
  }
  let ended = matches!(state, State::Subtype(length) if length > 0)
    || matches!(state, State::Token | State::Closed | State::Separated);
  names.sort_unstable_by(|first, second| folded(first, second));
  let repeated = names
    .iter()
    .zip(names.iter().skip(1))
    .any(|(first, second)| folded(first, second).is_eq());
  let declared = text.get(..subtype_end.unwrap_or(text.len()))?;
  let declared = String::from_utf8(declared.to_ascii_lowercase()).ok()?;
  (ended && !repeated).then_some(declared)
}

/// The media type that `text` declares, or `None` for none or a limit, which the default limits never reach here.
fn declared(text: &[u8]) -> Option<MediaType> {
  let mut budget = Budget::new(&Limits::new());
  let given: Result<Option<MediaType>, Limit> =
    MediaType::declared(text, &mut Workspace::new(&mut budget, &mut NoOptionalMemory));
  given.ok().flatten()
}

/// The outcome of the declared media type `text`: a media type exactly where the model takes one, the model's.
pub(super) fn media_type(text: &[u8]) -> &'static str {
  let given = declared(text);
  let expected = modeled(text);
  let held = given.as_ref().map(MediaType::as_str) == expected.as_deref()
    && given
      .as_ref()
      .is_none_or(|media_type| declared(media_type.as_str().as_bytes()).as_ref() == Some(media_type));
  outcome(given.is_some(), held)
}
