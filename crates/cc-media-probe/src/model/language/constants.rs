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

//! The serialized names of the language code systems (`json-output.md` section 6.1).

/// The serialized name of `LanguageCodeSystem::Bcp47`.
pub const BCP47_NAME: &str = "bcp47";
/// The serialized name of `LanguageCodeSystem::Iso639Alpha3`.
pub const ISO639_ALPHA3_NAME: &str = "iso639_alpha3";
/// The serialized name of `LanguageCodeSystem::MatroskaLegacy`.
pub const MATROSKA_LEGACY_NAME: &str = "matroska_legacy";
/// The serialized name of `LanguageCodeSystem::QuickTimePacked`.
pub const QUICKTIME_PACKED_NAME: &str = "quicktime_packed";

/// The code of an undetermined language (ISO 639-2), which a language keeps as written with no BCP 47 tag (field guide
/// section 2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const UNDETERMINED: [u8; 3] = *b"und";
/// Between the subtags of a BCP 47 tag (RFC 5646 section 2.1), and between the code and the country of a legacy
/// Matroska language (RFC 9559 section 12).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const SUBTAG_SEPARATOR: u8 = b'-';
/// The letters of a three-letter code of ISO 639-2.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const ISO639_CODE_LENGTH: usize = 3;
/// The letters of a country code, "the RFC 5646 two-letter region subtags" (RFC 9559 section 13).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const COUNTRY_CODE_LENGTH: usize = 2;
/// The country code of the United Kingdom that legacy Matroska files write: "the RFC 5646 two-letter region subtags,
/// without the UK exception" (RFC 9559 section 13), the exception being RFC 5646 section 2.2.4's, which leaves `UK`, "an
/// exact synonym for the assigned code 'GB'", out of the registry, as the review of plan Phase 3, task 10, read it.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const UNITED_KINGDOM: [u8; 2] = *b"UK";
/// The region subtag of the United Kingdom, which `UNITED_KINGDOM` gives (RFC 5646 section 2.2.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const GREAT_BRITAIN: [u8; 2] = *b"GB";
/// The longest tag of a legacy Matroska language: a primary language subtag of three letters, a separator and a region
/// of two.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const LONGEST_LEGACY_TAG: usize = 6;
/// The most characters of a subtag: `1*8alphanum` (RFC 5646 section 2.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const LONGEST_SUBTAG: usize = 8;
/// The letters of a primary language subtag that extended language subtags may follow: `2*3ALPHA`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const SHORT_LANGUAGE: std::ops::RangeInclusive<usize> = 2..=3;
/// The letters of an extended language subtag: `3ALPHA`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const EXTENDED_LANGUAGE_LENGTH: usize = 3;
/// The most extended language subtags after the language: `3ALPHA *2("-" 3ALPHA)`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const MOST_EXTENDED_LANGUAGES: usize = 3;
/// The letters of a script subtag, `4ALPHA`, which is also the length of a language subtag reserved for future use
/// and of a variant that starts with a digit.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const FOUR_CHARACTERS: usize = 4;
/// The letters of a region subtag of ISO 3166-1, `2ALPHA`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const REGION_LETTERS: usize = 2;
/// The digits of a region subtag of UN M.49, `3DIGIT`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const REGION_DIGITS: usize = 3;
/// The characters of a registered language subtag or variant: `5*8ALPHA` and `5*8alphanum`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const LONG_SUBTAG: std::ops::RangeInclusive<usize> = 5..=8;
/// The characters of a subtag of an extension: `2*8alphanum`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const EXTENSION_SUBTAG: std::ops::RangeInclusive<usize> = 2..=8;
/// The singleton that starts a private use sequence: `"x"`, in either case.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const PRIVATE_USE: &[u8] = b"x";
/// The grandfathered tags of RFC 5646 section 2.1, `irregular` and `regular`, in lowercase: the tags registered under
/// RFC 3066, which are well-formed whatever their subtags.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const GRANDFATHERED_TAGS: [&str; 26] = [
  "en-gb-oed",
  "i-ami",
  "i-bnn",
  "i-default",
  "i-enochian",
  "i-hak",
  "i-klingon",
  "i-lux",
  "i-mingo",
  "i-navajo",
  "i-pwn",
  "i-tao",
  "i-tay",
  "i-tsu",
  "sgn-be-fr",
  "sgn-be-nl",
  "sgn-ch-de",
  "art-lojban",
  "cel-gaulish",
  "no-bok",
  "no-nyn",
  "zh-guoyu",
  "zh-hakka",
  "zh-min",
  "zh-min-nan",
  "zh-xiang",
];
