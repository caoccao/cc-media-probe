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

//! The classes of XML's characters that the prolog's productions read (W3C XML 1.0, Fifth Edition, sections 2.2 and
//! 2.3). A document in UTF-8 or UTF-16 is decoded as Unicode, and each character outside ASCII becomes its class:
//! `NAME_START_OUTSIDE_ASCII` for one that starts a name, `NAME_OUTSIDE_ASCII` for one that only continues a name,
//! such as U+00B7, `OTHER_OUTSIDE_ASCII` for any other XML character, and `NO_CHARACTER` for code units that are part
//! of none, as the review of the third part of plan Phase 3, task 18, asked, which read `<?·?>`, a processing
//! instruction whose target starts with a character that only continues a name, identify USF. A document whose
//! declaration names another encoding keeps each byte outside ASCII as `NON_ASCII`, a character that a name may start
//! with or hold, since the rules decode no other encoding (`super::encoding`).

use crate::detect::constants::text::{
  NAME_OUTSIDE_ASCII, NAME_START_OUTSIDE_ASCII, NO_CHARACTER, NON_ASCII, OTHER_OUTSIDE_ASCII, SPACE,
};
use crate::detect::constants::xml::{CHARACTER_CLASSES, CONTROL_CHARACTERS, NAME_PUNCTUATION, NAME_START_PUNCTUATION};

/// Whether `character` is an XML character, `[2] Char`: none below a space but a tab, a line feed and a carriage
/// return, and no code unit of an ill-formed sequence, an unpaired surrogate, U+FFFE or U+FFFF.
pub(crate) fn allowed(character: u8) -> bool {
  character != NO_CHARACTER && (character >= SPACE || CONTROL_CHARACTERS.contains(&character))
}

/// Whether `character` can start a name, `[4] NameStartChar`.
pub(crate) fn starts_name(character: u8) -> bool {
  character.is_ascii_alphabetic()
    || NAME_START_PUNCTUATION.contains(&character)
    || character == NAME_START_OUTSIDE_ASCII
    || character == NON_ASCII
}

/// Whether `character` can continue a name, `[4a] NameChar`.
pub(crate) fn continues_name(character: u8) -> bool {
  starts_name(character)
    || character.is_ascii_digit()
    || NAME_PUNCTUATION.contains(&character)
    || character == NAME_OUTSIDE_ASCII
}

/// The classes of the code points outside ASCII from `first` to `last`, each class as often as the table's ranges
/// that meet them hold it, and `OTHER_OUTSIDE_ASCII` where one of them is in no range.
pub(crate) fn classes_between(first: u32, last: u32) -> impl Iterator<Item = u8> {
  let met = CHARACTER_CLASSES
    .iter()
    .filter(move |(start, end, _)| *start <= last && *end >= first);
  let covered = met
    .clone()
    .map(|(start, end, _)| (*end).min(last).saturating_sub((*start).max(first)).saturating_add(1))
    .fold(0_u32, u32::saturating_add);
  let other = covered < last.saturating_sub(first).saturating_add(1);
  met
    .map(|(_, _, class)| *class)
    .chain(other.then_some(OTHER_OUTSIDE_ASCII))
}

/// The class of the code point outside ASCII `code_point`.
pub(crate) fn class_of(code_point: u32) -> u8 {
  classes_between(code_point, code_point)
    .next()
    .unwrap_or(OTHER_OUTSIDE_ASCII)
}
