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

//! A language as each code system that a file writes it in gives it (field guide section 2, "Language"), with the code
//! as written kept beside its BCP 47 tag:
//!
//! - **A three-letter code of ISO 639-2,** bibliographic or terminology, gives the shortest tag that names its
//!   language, the code's primary language subtag in the ISO 639-2 table, so `ger` and `deu` give `de`. A code of
//!   three letters that the code list does not hold, such as one of ISO 639-3, gives itself in lowercase, as the
//!   maintainer chose at plan Phase 3, task 10.
//! - **A BCP 47 tag** gives itself in the case of RFC 5646 section 2.1.1 where it is well-formed.
//! - **A Matroska language of versions 1 to 3,** "the three-letter bibliographic ISO 639-2 form ... or such a language
//!   code followed by a dash and a country code" (RFC 9559 section 12), gives the code's tag with the country as its
//!   region subtag in uppercase, so `fre-ca` gives `fr-CA`. As the maintainer chose at the review of that task, which
//!   found `fra-ca`, `eng-UK` and `eng-AB` all converted, a terminology code that differs from its bibliographic code
//!   gives none, and a country is a two-letter region subtag of the IANA Language Subtag Registry or `UK`, "without the
//!   UK exception" (RFC 9559 section 13), which RFC 5646 section 2.2.4 makes `GB`.
//!
//! Text that the code system does not allow gives no language, so that the caller can tell it from a declaration and
//! write a diagnostic, and an older element's value stands (field guide section 2, "The last known good value"). `und`
//! names no language, so its language keeps the code as written with no tag, in every code system alike, as the review
//! asked; a tag that says more, such as `und-Latn`, or `und-CA` from a legacy Matroska value, is kept. `mis`, `mul` and
//! `zxx` keep their codes as tags. Each conversion reads the stored bytes where they are, and keeps the code as written
//! and the tag in the retained data at exactly their lengths (plan section 7.5), so that a limit can refuse them.

use super::bcp47::is_well_formed;
use super::constants::{
  COUNTRY_CODE_LENGTH, GREAT_BRITAIN, ISO639_CODE_LENGTH, LONGEST_LEGACY_TAG, SUBTAG_SEPARATOR, UNDETERMINED,
  UNITED_KINGDOM,
};
use super::iso639::{is_terminology_code, primary_subtag};
use super::regions::is_region_subtag;
use super::{Language, LanguageCodeSystem};
use crate::Limit;
use crate::input::Budget;
use crate::utilities::widen;

impl Language {
  /// The language that a file writes as the three-letter code `as_written` of ISO 639-2, or `None` for anything but
  /// three ASCII letters.
  pub(crate) fn of_iso639(as_written: &[u8], budget: &mut Budget) -> Result<Option<Language>, Limit> {
    let Some(code) = three_letters(as_written) else {
      return Ok(None);
    };
    let tag = (code != UNDETERMINED).then(|| code_subtag(&code));
    kept(as_written, tag, LanguageCodeSystem::Iso639Alpha3, budget)
  }

  /// The language that a file writes as the BCP 47 tag `as_written`, or `None` where the tag is not well-formed.
  pub(crate) fn of_bcp47(as_written: &[u8], budget: &mut Budget) -> Result<Option<Language>, Limit> {
    if !is_well_formed(as_written) {
      return Ok(None);
    }
    let tag = (!as_written.eq_ignore_ascii_case(&UNDETERMINED)).then_some(as_written);
    kept(as_written, tag, LanguageCodeSystem::Bcp47, budget)
  }

  /// The language that a file writes as the legacy Matroska value `as_written`, a bibliographic code and optionally a
  /// country, or `None` for anything else.
  pub(crate) fn of_matroska_legacy(as_written: &[u8], budget: &mut Budget) -> Result<Option<Language>, Limit> {
    let (code, country) = match as_written.iter().position(|byte| *byte == SUBTAG_SEPARATOR) {
      Some(position) => {
        let (code, rest) = as_written.split_at(position);
        (code, rest.get(1..))
      }
      None => (as_written, None),
    };
    let Some(code) = three_letters(code).filter(|code| !is_terminology_code(*code)) else {
      return Ok(None);
    };
    let region = match country.map(legacy_region) {
      Some(None) => return Ok(None),
      Some(Some(region)) => Some(region),
      None => None,
    };
    let subtag = code_subtag(&code);
    let mut tag = [0; LONGEST_LEGACY_TAG];
    let separator = region.map(|_| SUBTAG_SEPARATOR);
    let region = region.as_ref().map_or(&[][..], |region| region.as_slice());
    let mut length = 0_usize;
    for (cell, byte) in tag
      .iter_mut()
      .zip(subtag.iter().chain(separator.as_slice()).chain(region))
    {
      *cell = *byte;
      length = length.saturating_add(1);
    }
    let named = separator.is_some() || code != UNDETERMINED;
    let tag = tag.get(..length).filter(|_| named);
    kept(as_written, tag, LanguageCodeSystem::MatroskaLegacy, budget)
  }
}

/// `code` in lowercase where it is three ASCII letters.
fn three_letters(code: &[u8]) -> Option<[u8; ISO639_CODE_LENGTH]> {
  let code: [u8; ISO639_CODE_LENGTH] = code.try_into().ok()?;
  code
    .iter()
    .all(u8::is_ascii_alphabetic)
    .then(|| code.map(|letter| letter.to_ascii_lowercase()))
}

/// The primary language subtag of `code`, three lowercase letters: its subtag in the ISO 639-2 table, or the code
/// itself where the code list does not hold it.
fn code_subtag(code: &[u8; ISO639_CODE_LENGTH]) -> &[u8] {
  primary_subtag(*code).map_or(code.as_slice(), str::as_bytes)
}

/// The region subtag of a legacy Matroska country: two ASCII letters in uppercase that the registry holds as a region
/// subtag, `GB` for `UK`, and `None` for anything else.
fn legacy_region(country: &[u8]) -> Option<[u8; COUNTRY_CODE_LENGTH]> {
  let country: [u8; COUNTRY_CODE_LENGTH] = country.try_into().ok()?;
  let region = country.map(|letter| letter.to_ascii_uppercase());
  if region == UNITED_KINGDOM {
    return Some(GREAT_BRITAIN);
  }
  is_region_subtag(region).then_some(region)
}

/// The language of `as_written` in `system`, with the tag that `tag` spells in the case of RFC 5646 section 2.1.1,
/// which a well-formed tag of each code system takes, each kept in the retained data at exactly its length; where the
/// retained data refuses either, neither is kept.
fn kept(
  as_written: &[u8],
  tag: Option<&[u8]>,
  system: LanguageCodeSystem,
  budget: &mut Budget,
) -> Result<Option<Language>, Limit> {
  let as_written = budget.retain_text(as_written, 0)?;
  match tag.map(|tag| budget.retain_text(tag, 0)).transpose() {
    Ok(tag) => Ok(Some(Language::of_parts(as_written, tag, system))),
    Err(limit) => {
      budget.release_retained(widen(as_written.capacity()));
      Err(limit)
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::input::Budget;
  use crate::model::{Language, LanguageCodeSystem};
  use crate::{Limit, Limits};

  type Conversion = fn(&[u8], &mut Budget) -> Result<Option<Language>, Limit>;

  /// The language that `conversion` gives `text` in `system`, which keeps the text as written.
  fn language(conversion: Conversion, text: &str, system: &LanguageCodeSystem) -> Option<Language> {
    let language = conversion(text.as_bytes(), &mut Budget::new(&Limits::new())).unwrap()?;
    assert_eq!(
      (language.as_written(), language.code_system()),
      (text, system),
      "{text}"
    );
    Some(language)
  }

  /// Whether `conversion` gives `text` a language whose tag is `expected`.
  fn gives(conversion: Conversion, text: &str, system: &LanguageCodeSystem, expected: Option<&str>) -> bool {
    language(conversion, text, system).is_some_and(|language| language.tag() == expected)
  }

  #[test]
  fn gives_the_shortest_tag_of_an_iso_639_2_code() {
    let system = LanguageCodeSystem::Iso639Alpha3;
    for (code, expected) in [
      ("ger", Some("de")),
      ("DEU", Some("de")),
      ("fre", Some("fr")),
      ("ace", Some("ace")),
      ("yue", Some("yue")),
      ("Qab", Some("qab")),
      ("mis", Some("mis")),
      ("zxx", Some("zxx")),
    ] {
      assert!(gives(Language::of_iso639, code, &system, expected), "{code}");
    }
    // `und` gives a language without a tag, and anything but three letters no language, as the review of plan Phase 3,
    // task 10, asked, which found `und` refused by ISO 639 and given by BCP 47.
    assert!(gives(Language::of_iso639, "UND", &system, None));
    for code in ["en", "engl", "e1g", "", "gér"] {
      assert!(language(Language::of_iso639, code, &system).is_none(), "{code}");
    }
  }

  #[test]
  fn keeps_a_well_formed_bcp_47_tag_in_the_recommended_case() {
    let system = LanguageCodeSystem::Bcp47;
    for (text, expected) in [("EN-us", Some("en-US")), ("und-latn", Some("und-Latn")), ("und", None)] {
      assert!(gives(Language::of_bcp47, text, &system, expected), "{text}");
    }
    for text in ["en_US", ""] {
      assert!(language(Language::of_bcp47, text, &system).is_none(), "{text}");
    }
  }

  #[test]
  fn converts_a_legacy_matroska_language_and_its_country() {
    let system = LanguageCodeSystem::MatroskaLegacy;
    // The example of RFC 9559 section 12, a code and a country in any case, the United Kingdom as legacy files write
    // it, private-use and deprecated regions, and `und` with and without a country.
    for (value, expected) in [
      ("fre-ca", Some("fr-CA")),
      ("FRE-CA", Some("fr-CA")),
      ("ger", Some("de")),
      ("eng-UK", Some("en-GB")),
      ("eng-gb", Some("en-GB")),
      ("eng-qm", Some("en-QM")),
      ("bur-bu", Some("my-BU")),
      ("yue-hk", Some("yue-HK")),
      ("und-ca", Some("und-CA")),
      ("und", None),
    ] {
      assert!(gives(Language::of_matroska_legacy, value, &system, expected), "{value}");
    }
    // The review of plan Phase 3, task 10: a terminology code and an unassigned region give no language; nor do a
    // country of another shape, or a code of two letters.
    for value in [
      "fra-ca", "fra", "deu", "eng-AB", "fre-can", "fre-c1", "fre-", "fr-ca", "fre-ca-x", "-ca",
    ] {
      assert!(
        language(Language::of_matroska_legacy, value, &system).is_none(),
        "{value}"
      );
    }
  }

  #[test]
  fn refuses_text_that_its_code_system_does_not_allow_before_keeping_any() {
    // The review of plan Phase 3, task 10: the text is checked where it is, so a malformed one charges nothing, under a
    // limit of no retained data at all.
    let mut budget = Budget::new(&Limits::new().with_retained_data(0));
    let long = vec![b'a'; 1 << 16];
    assert_eq!(Language::of_iso639(&long, &mut budget), Ok(None));
    assert_eq!(Language::of_bcp47(b"en_US", &mut budget), Ok(None));
    assert_eq!(Language::of_bcp47(&long, &mut budget), Ok(None));
    assert_eq!(Language::of_matroska_legacy(b"fra-ca", &mut budget), Ok(None));
    assert_eq!(budget.exhausted(), []);
  }

  #[test]
  fn keeps_nothing_that_the_retained_data_cannot_hold() {
    // `EN-us` and `en-US` take 10 bytes; with 9, neither is kept.
    let mut budget = Budget::new(&Limits::new().with_retained_data(9));
    assert_eq!(Language::of_bcp47(b"EN-us", &mut budget), Err(Limit::RetainedData));
    assert_eq!(budget.usage().retained_data(), 0);
    assert!(Language::of_iso639(b"ger", &mut budget).unwrap().is_some());
    assert_eq!(budget.usage().retained_data(), 5);
  }
}
