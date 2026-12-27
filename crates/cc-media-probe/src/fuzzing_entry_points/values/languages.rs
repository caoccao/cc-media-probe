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

//! The languages of the values' target, each checked against the rules of its code system as the field guide states
//! them (section 2, "Language"), with expectations of their own, as the review of plan Phase 3, task 10, asked, which
//! found that a wrong mapping of a code passed: a BCP 47 tag against a model of RFC 5646 written apart; a code of ISO
//! 639-2 against a list of codes and their subtags taken from the code list by hand, and any other against the shape of
//! a subtag; a legacy Matroska value against its own list of the terminology codes and of regions the registry holds or
//! does not. Every conversion gives a language exactly where the text is allowed, `und` included, which keeps no tag.
//! The conversions read raw bytes, as a format's reader hands them over, and bytes that are not UTF-8 give no language,
//! since every code system's characters are ASCII, as the maintainer chose at the second review of that task.

use super::checked::outcome;
use super::constants::{
  CODE_LETTERS, COUNTRY_LETTERS, GREAT_BRITAIN, KNOWN_REGIONS, SAMPLE_CODES, SUBTAG_SEPARATOR, TERMINOLOGY_CODES,
  UNASSIGNED_REGIONS, UNDETERMINED, UNITED_KINGDOM,
};
use super::tag_model::{is_well_formed, recommended};
use crate::input::Budget;
use crate::model::{Language, LanguageCodeSystem};
use crate::{Limit, Limits};

/// The language that `result` gives, or `None` for none or a limit, which the default limits never reach here.
fn given(result: Result<Option<Language>, Limit>) -> Option<Language> {
  result.ok().flatten()
}

/// Whether `text` is `count` ASCII letters.
fn is_letters(text: &str, count: usize) -> bool {
  text.len() == count && text.bytes().all(|byte| byte.is_ascii_alphabetic())
}

/// Whether `language` keeps `text` as written in `system`.
fn keeps(language: &Language, text: &str, system: &LanguageCodeSystem) -> bool {
  language.as_written() == text && language.code_system() == system
}

/// Whether `tag` is what the three-letter code `code` gives: none for `und`, the listed subtag of a listed code, and
/// otherwise the code in lowercase or two lowercase letters.
fn is_code_tag(tag: Option<&str>, code: &str) -> bool {
  let lowered = code.to_ascii_lowercase();
  if lowered == UNDETERMINED {
    return tag.is_none();
  }
  let listed = SAMPLE_CODES.iter().find(|(sample, _)| *sample == lowered);
  tag.is_some_and(|tag| {
    listed.map_or(
      tag == lowered || is_letters(tag, COUNTRY_LETTERS) && tag.bytes().all(|byte| byte.is_ascii_lowercase()),
      |(_, subtag)| tag == *subtag,
    )
  })
}

/// The conversion of a code system: the language of the bytes as written, or none, or the limit that refused it.
type Conversion = fn(&[u8], &mut Budget) -> Result<Option<Language>, Limit>;

/// The check of a code system's rules: whether the language, or its lack, is what the text gives.
type Check = fn(&str, Option<&Language>, &mut Budget) -> bool;

/// The outcome of the bytes `data` in a code system: the language that `convert` gives, checked by `check` against the
/// text that the bytes spell, or none where they spell no UTF-8 text.
fn checked(data: &[u8], convert: Conversion, check: Check) -> &'static str {
  let budget = &mut Budget::new(&Limits::new());
  let language = given(convert(data, budget));
  let held = std::str::from_utf8(data).map_or(language.is_none(), |text| check(text, language.as_ref(), budget));
  outcome(language.is_some(), held)
}

/// Whether `language` is what the ISO 639-2 code `text` gives: a language exactly for three letters.
fn holds_iso639(text: &str, language: Option<&Language>, _budget: &mut Budget) -> bool {
  let letters = is_letters(text, CODE_LETTERS);
  language.map_or(!letters, |language| {
    letters && keeps(language, text, &LanguageCodeSystem::Iso639Alpha3) && is_code_tag(language.tag(), text)
  })
}

/// Whether `language` is what the BCP 47 tag `text` gives: a language exactly where the model takes the tag as
/// well-formed, whose tag is the model's recommended case, or none for `und`.
fn holds_bcp47(text: &str, language: Option<&Language>, _budget: &mut Budget) -> bool {
  let formed = is_well_formed(text);
  language.map_or(!formed, |language| {
    let expected = (!text.eq_ignore_ascii_case(UNDETERMINED)).then(|| recommended(text));
    formed && keeps(language, text, &LanguageCodeSystem::Bcp47) && language.tag() == expected.as_deref()
  })
}

/// The outcome of the ISO 639-2 code `data`.
pub(super) fn iso639_code(data: &[u8]) -> &'static str {
  checked(data, Language::of_iso639, holds_iso639)
}

/// The outcome of the BCP 47 tag `data`.
pub(super) fn bcp47_tag(data: &[u8]) -> &'static str {
  checked(data, Language::of_bcp47, holds_bcp47)
}

/// The outcome of the legacy Matroska language `data`.
pub(super) fn matroska_language(data: &[u8]) -> &'static str {
  checked(data, Language::of_matroska_legacy, holds_matroska_legacy)
}

/// Whether `language` is what the legacy Matroska language `text` gives: a language for a bibliographic code of three
/// letters and a region that the registry holds, or none for a terminology code that differs from it, a country of
/// another shape or one that the registry does not hold; its tag the code's, with the region in uppercase and `UK` as
/// `GB`.
fn holds_matroska_legacy(text: &str, language: Option<&Language>, budget: &mut Budget) -> bool {
  let (code, country) = text
    .split_once(SUBTAG_SEPARATOR)
    .map_or((text, None), |(code, country)| (code, Some(country)));
  let lowered = code.to_ascii_lowercase();
  let code_allowed = is_letters(code, CODE_LETTERS) && !TERMINOLOGY_CODES.contains(&lowered.as_str());
  let region = country.map(str::to_ascii_uppercase);
  let region = region.map(|region| {
    if region == UNITED_KINGDOM {
      GREAT_BRITAIN.to_owned()
    } else {
      region
    }
  });
  let shaped = country.is_none_or(|country| is_letters(country, COUNTRY_LETTERS));
  let known = region
    .as_deref()
    .map(|region| (KNOWN_REGIONS.contains(&region), UNASSIGNED_REGIONS.contains(&region)));
  let must_give = code_allowed && shaped && known.is_none_or(|(listed, _)| listed);
  let must_refuse = !code_allowed || !shaped || known.is_some_and(|(_, unassigned)| unassigned);
  let code_tag = given(Language::of_iso639(code.as_bytes(), budget))
    .and_then(|language| language.tag().map(str::to_owned))
    .unwrap_or_else(|| UNDETERMINED.to_owned());
  let expected = match region {
    Some(region) => Some([code_tag, region].join(&SUBTAG_SEPARATOR.to_string())),
    None => (lowered != UNDETERMINED).then_some(code_tag),
  };
  language.map_or(!must_give, |language| {
    !must_refuse && keeps(language, text, &LanguageCodeSystem::MatroskaLegacy) && language.tag() == expected.as_deref()
  })
}
