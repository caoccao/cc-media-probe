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

//! A model of the well-formed tags of RFC 5646, written apart from the library's check, as the review of plan Phase 3,
//! task 10, asked, which found that the values' target accepted the refusal of `en-u-ca-gregory`: a tag is the subtags
//! of a `langtag`, each told by its shape and allowed only after the parts that come before it in section 2.1, then
//! extensions and private use; or private use alone; or one of the grandfathered tags, which the model lists on its
//! own. The model reads the subtags one at a time, borrowed, from one stage to the next, and writes the recommended
//! case of section 2.1.1 character by character into one text, so that its memory does not grow with the subtags.

use super::constants::{
  EXTENDED_LETTERS, EXTENSION_LENGTHS, GRANDFATHERED_TAGS, LANGUAGE_LENGTHS, LONGEST_PRIVATE_SUBTAG,
  MOST_EXTENDED_LANGUAGES, PRIVATE_USE_SINGLETON, REGION_DIGITS, REGION_LETTERS, SCRIPT_LETTERS,
  SHORT_LANGUAGE_LETTERS, SUBTAG_SEPARATOR, VARIANT_LENGTHS,
};

/// The parts of a `langtag` after its language, in the order in which they may follow one another.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
  /// The primary language subtag.
  Language,
  /// An extended language subtag.
  Extended,
  /// The script subtag.
  Script,
  /// The region subtag.
  Region,
  /// A variant subtag.
  Variant,
}

/// Whether `subtag` is one or more ASCII letters.
fn is_letters(subtag: &str) -> bool {
  !subtag.is_empty() && subtag.bytes().all(|byte| byte.is_ascii_alphabetic())
}

/// Whether `subtag` is one or more ASCII letters and digits.
fn is_alphanumeric(subtag: &str) -> bool {
  !subtag.is_empty() && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// The part that `subtag` is after `last` in a tag whose language has `language` letters and which has `extended`
/// extended language subtags, or `None` where it can be none.
fn part_after(subtag: &str, last: Part, language: usize, extended: usize) -> Option<Part> {
  let length = subtag.len();
  let starts_with_digit = subtag.bytes().next().is_some_and(|byte| byte.is_ascii_digit());
  if is_letters(subtag) && length == EXTENDED_LETTERS && last <= Part::Extended {
    (language <= SHORT_LANGUAGE_LETTERS && extended < MOST_EXTENDED_LANGUAGES).then_some(Part::Extended)
  } else if is_letters(subtag) && length == SCRIPT_LETTERS && last < Part::Script {
    Some(Part::Script)
  } else if (is_letters(subtag) && length == REGION_LETTERS
    || length == REGION_DIGITS && subtag.bytes().all(|byte| byte.is_ascii_digit()))
    && last < Part::Region
  {
    Some(Part::Region)
  } else if is_alphanumeric(subtag)
    && (VARIANT_LENGTHS.contains(&length) || length == SCRIPT_LETTERS && starts_with_digit)
  {
    Some(Part::Variant)
  } else {
    None
  }
}

/// Where the model is in a tag, after the subtags read so far.
#[derive(Clone, Copy)]
enum Stage {
  /// Before the first subtag.
  Start,
  /// In a `langtag`, after the part `last`, with a language of `language` letters and `extended` extended language
  /// subtags.
  Langtag {
    /// The part of the last subtag.
    last: Part,
    /// The letters of the language.
    language: usize,
    /// The extended language subtags so far.
    extended: usize,
  },
  /// After a singleton other than `x`, with this many subtags of its extension so far.
  Extension(usize),
  /// After an `x`, with this many subtags of private use so far.
  Private(usize),
  /// Past what a tag may hold.
  Malformed,
}

/// Whether `subtag` is a singleton, one letter or digit.
fn is_singleton(subtag: &str) -> bool {
  subtag.len() == 1 && is_alphanumeric(subtag)
}

/// The stage after `subtag` in `stage`.
fn step(stage: Stage, subtag: &str) -> Stage {
  let private = subtag.eq_ignore_ascii_case(PRIVATE_USE_SINGLETON);
  match stage {
    Stage::Start | Stage::Langtag { .. } | Stage::Extension(1..) if private => Stage::Private(0),
    Stage::Start if is_letters(subtag) && LANGUAGE_LENGTHS.contains(&subtag.len()) => Stage::Langtag {
      last: Part::Language,
      language: subtag.len(),
      extended: 0,
    },
    Stage::Langtag { .. } | Stage::Extension(1..) if is_singleton(subtag) => Stage::Extension(0),
    Stage::Langtag {
      last,
      language,
      extended,
    } => part_after(subtag, last, language, extended).map_or(Stage::Malformed, |part| Stage::Langtag {
      last: part,
      language,
      extended: extended.saturating_add(usize::from(part == Part::Extended)),
    }),
    Stage::Extension(count) if is_alphanumeric(subtag) && EXTENSION_LENGTHS.contains(&subtag.len()) => {
      Stage::Extension(count.saturating_add(1))
    }
    Stage::Private(count) if is_alphanumeric(subtag) && subtag.len() <= LONGEST_PRIVATE_SUBTAG => {
      Stage::Private(count.saturating_add(1))
    }
    _ => Stage::Malformed,
  }
}

/// Whether `tag` is well-formed in the model, its subtags read one at a time, borrowed, as the second review of plan
/// Phase 3, task 10, asked, which found the model holding a list of every subtag of a long tag.
pub(super) fn is_well_formed(tag: &str) -> bool {
  GRANDFATHERED_TAGS.iter().any(|known| known.eq_ignore_ascii_case(tag))
    || matches!(
      tag.split(SUBTAG_SEPARATOR).fold(Stage::Start, step),
      Stage::Langtag { .. } | Stage::Extension(1..) | Stage::Private(1..)
    )
}

/// `tag` in the case of RFC 5646 section 2.1.1: lowercase, but a subtag of 2 characters in uppercase and one of 4 in
/// titlecase where it neither starts the tag nor follows a singleton. It is written into one text of the tag's length,
/// as the second review of plan Phase 3, task 10, asked, which found a text made for each subtag.
pub(super) fn recommended(tag: &str) -> String {
  let mut cased = String::with_capacity(tag.len());
  let mut after_singleton = false;
  for (index, subtag) in tag.split(SUBTAG_SEPARATOR).enumerate() {
    if index > 0 {
      cased.push(SUBTAG_SEPARATOR);
    }
    let titled = index > 0 && !after_singleton;
    after_singleton = after_singleton || subtag.len() == 1;
    for (position, character) in subtag.chars().enumerate() {
      let upper = titled && (subtag.len() == REGION_LETTERS || subtag.len() == SCRIPT_LETTERS && position == 0);
      cased.push(if upper {
        character.to_ascii_uppercase()
      } else {
        character.to_ascii_lowercase()
      });
    }
  }
  cased
}
