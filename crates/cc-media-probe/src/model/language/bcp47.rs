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

//! Whether a BCP 47 tag is well-formed, and its form in the recommended case (RFC 5646). A tag is well-formed where
//! it follows the syntax of section 2.1, case aside, or is one of its grandfathered tags (section 2.2.9), which needs
//! no registry: a language subtag of 2 or 3 letters with up to three extended language subtags of 3 letters, or of
//! 4 or 5 to 8 letters; a script of 4 letters; a region of 2 letters or 3 digits; variants of 5 to 8 letters and
//! digits, or a digit and 3 more; extensions, each a singleton other than `x` and one or more subtags of 2 to 8; and
//! private use, `x` and one or more subtags of 1 to 8; or private use alone. A stored tag that is not well-formed
//! establishes no language, so an older element's value stands (field guide section 2, "The last known good
//! value"). The tag that the report gives is the one in the case of section 2.1.1, as the maintainer chose at plan
//! Phase 3, task 10, with no other change: lowercase, but a subtag of 2 letters in uppercase and one of 4 in
//! titlecase where it neither starts the tag nor follows a singleton, so `EN-us` gives `en-US`, `zh-hant` gives
//! `zh-Hant`, and `az-latn-x-latn` gives `az-Latn-x-latn`. The case is ASCII's, whatever the locale, as section 2.1.1
//! asks.
//!
//! The check reads the stored bytes where they are, and the case is set on the copy that the report keeps, so that no
//! text the size of the input is made before the tag is known to be well-formed, as the review of that task asked.

use std::iter::Peekable;

use super::constants::{
  EXTENDED_LANGUAGE_LENGTH, EXTENSION_SUBTAG, FOUR_CHARACTERS, GRANDFATHERED_TAGS, LONG_SUBTAG, LONGEST_SUBTAG,
  MOST_EXTENDED_LANGUAGES, PRIVATE_USE, REGION_DIGITS, REGION_LETTERS, SHORT_LANGUAGE, SUBTAG_SEPARATOR,
};

/// Whether `text` is a well-formed tag, case aside.
pub(super) fn is_well_formed(text: &[u8]) -> bool {
  let mut subtags = text.split(|byte| *byte == SUBTAG_SEPARATOR).peekable();
  GRANDFATHERED_TAGS
    .iter()
    .any(|tag| tag.as_bytes().eq_ignore_ascii_case(text))
    || if subtags.next_if(|subtag| is_private_use_singleton(subtag)).is_some() {
      is_private_use(&mut subtags)
    } else {
      is_language_tag(&mut subtags)
    }
}

/// Whether `subtag` is the singleton `x`, in either case.
fn is_private_use_singleton(subtag: &[u8]) -> bool {
  subtag.eq_ignore_ascii_case(PRIVATE_USE)
}

/// Whether `subtag` is one or more ASCII letters.
fn is_letters(subtag: &[u8]) -> bool {
  !subtag.is_empty() && subtag.iter().all(u8::is_ascii_alphabetic)
}

/// Whether `subtag` is one or more ASCII letters and digits.
fn is_alphanumeric(subtag: &[u8]) -> bool {
  !subtag.is_empty() && subtag.iter().all(u8::is_ascii_alphanumeric)
}

/// Whether `subtag` is a variant: `5*8alphanum / (DIGIT 3alphanum)`.
fn is_variant(subtag: &[u8]) -> bool {
  let starts_with_digit = subtag.first().is_some_and(u8::is_ascii_digit);
  is_alphanumeric(subtag)
    && (LONG_SUBTAG.contains(&subtag.len()) || subtag.len() == FOUR_CHARACTERS && starts_with_digit)
}

/// Whether the rest of `subtags` is a `langtag`: a language, then each optional part in its order.
fn is_language_tag<'text>(subtags: &mut Peekable<impl Iterator<Item = &'text [u8]>>) -> bool {
  let Some(language) = subtags.next() else {
    return false;
  };
  let short = SHORT_LANGUAGE.contains(&language.len());
  if !is_letters(language) || !(short || language.len() == FOUR_CHARACTERS || LONG_SUBTAG.contains(&language.len())) {
    return false;
  }
  if short {
    let extended = |subtag: &&[u8]| is_letters(subtag) && subtag.len() == EXTENDED_LANGUAGE_LENGTH;
    for _ in 0..MOST_EXTENDED_LANGUAGES {
      subtags.next_if(extended);
    }
  }
  subtags.next_if(|subtag| is_letters(subtag) && subtag.len() == FOUR_CHARACTERS);
  subtags.next_if(|subtag| {
    is_letters(subtag) && subtag.len() == REGION_LETTERS
      || subtag.len() == REGION_DIGITS && subtag.iter().all(u8::is_ascii_digit)
  });
  while subtags.next_if(|subtag| is_variant(subtag)).is_some() {}
  is_extensions(subtags)
}

/// Whether the rest of `subtags` is extensions, each a singleton other than `x` and one or more subtags of 2 to 8
/// letters and digits, and then optionally private use.
fn is_extensions<'text>(subtags: &mut Peekable<impl Iterator<Item = &'text [u8]>>) -> bool {
  while let Some(singleton) = subtags.next() {
    if is_private_use_singleton(singleton) {
      return is_private_use(subtags);
    }
    let extension = |subtag: &&[u8]| is_alphanumeric(subtag) && EXTENSION_SUBTAG.contains(&subtag.len());
    if !is_alphanumeric(singleton) || singleton.len() != 1 || subtags.next_if(extension).is_none() {
      return false;
    }
    while subtags.next_if(extension).is_some() {}
  }
  true
}

/// Whether the rest of `subtags`, after an `x`, is one or more subtags of 1 to 8 letters and digits.
fn is_private_use<'text>(subtags: impl Iterator<Item = &'text [u8]>) -> bool {
  let mut count = 0_usize;
  for subtag in subtags {
    if !is_alphanumeric(subtag) || subtag.len() > LONGEST_SUBTAG {
      return false;
    }
    count = count.saturating_add(1);
  }
  count > 0
}

/// Sets `tag`, a well-formed tag, in the case of RFC 5646 section 2.1.1, in place.
pub(super) fn recase(tag: &mut str) {
  tag.make_ascii_lowercase();
  let (mut start, mut index, mut after_singleton) = (0_usize, 0_usize, false);
  while start <= tag.len() {
    let rest = tag.as_bytes().get(start..).unwrap_or_default();
    let length = rest
      .iter()
      .position(|byte| *byte == SUBTAG_SEPARATOR)
      .unwrap_or(rest.len());
    let end = start.saturating_add(length);
    let cased = index > 0 && !after_singleton;
    if let Some(subtag) = tag.get_mut(start..end) {
      match (cased, length) {
        (true, REGION_LETTERS) => subtag.make_ascii_uppercase(),
        (true, FOUR_CHARACTERS) => subtag.get_mut(..1).into_iter().for_each(str::make_ascii_uppercase),
        _ => {}
      }
    }
    after_singleton = after_singleton || length == 1;
    (start, index) = (end.saturating_add(1), index.saturating_add(1));
  }
}

#[cfg(test)]
mod tests {
  use super::{is_well_formed, recase};

  /// `text` in the recommended case where it is well-formed.
  fn well_formed(text: &str) -> Option<String> {
    is_well_formed(text.as_bytes()).then(|| {
      let mut tag = text.to_owned();
      recase(&mut tag);
      tag
    })
  }

  #[test]
  fn writes_a_well_formed_tag_in_the_recommended_case() {
    // The examples of RFC 5646 sections 2.1.1 and 2.2, and a tag with every part.
    for (text, tag) in [
      ("mn-cyrl-mn", "mn-Cyrl-MN"),
      ("MN-cYRL-mn", "mn-Cyrl-MN"),
      ("en-ca-x-ca", "en-CA-x-ca"),
      ("SGN-be-fr", "sgn-BE-FR"),
      ("az-latn-x-latn", "az-Latn-x-latn"),
      ("I-AMI", "i-ami"),
      ("en-GB-oed", "en-GB-oed"),
      ("zh-min-nan", "zh-min-nan"),
      ("zh-yue-hk", "zh-yue-HK"),
      ("de-CH-1901", "de-CH-1901"),
      ("sl-rozaj-biske", "sl-rozaj-biske"),
      ("es-419", "es-419"),
      ("en-a-bbb-x-a-ccc", "en-a-bbb-x-a-ccc"),
      ("en-u-ca-gregory", "en-u-ca-gregory"),
      ("X-whatever", "x-whatever"),
      ("qaa-Qaaa-QM-x-southern", "qaa-Qaaa-QM-x-southern"),
      (
        "zh-cmn-hans-cn-variant1-a-ext1-b-ext2-x-private",
        "zh-cmn-Hans-CN-variant1-a-ext1-b-ext2-x-private",
      ),
      ("abcd", "abcd"),
      ("abcdefgh", "abcdefgh"),
      ("und", "und"),
    ] {
      assert_eq!(well_formed(text).as_deref(), Some(tag), "{text}");
    }
  }

  #[test]
  fn refuses_a_tag_that_is_not_well_formed() {
    // Examples of RFC 5646 Appendix A and subtags of each wrong length or position.
    for text in [
      "",
      "a",
      "abcdefghi",
      "de-419-DE",
      "a-DE",
      "ar-a-aaa-b-bbb-a",
      "en-",
      "-en",
      "en--us",
      "en-a",
      "en-x",
      "x-",
      "x-abcdefghi",
      "en-us-abcdefghi",
      "abcd-ext",
      "en-ext-ext-ext-ext",
      "en_us",
      "fr-ça",
      "1en",
      "en-12",
      "en-a-b-c",
    ] {
      assert_eq!(well_formed(text), None, "{text}");
    }
  }
}
