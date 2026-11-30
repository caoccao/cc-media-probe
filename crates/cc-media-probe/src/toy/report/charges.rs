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

//! What each thing that a toy walk keeps costs the retained data in its report (plan section 7.5): the stated charge
//! of each entry that the mapping of `docs/design/toy-format.md` section 5 builds for it, beside the length of each
//! string that the entry owns, every one held at exactly its length (`docs/design/limits.md` section 3). The walk
//! charges it when it keeps the thing, so the limit stops the part that the thing belongs to where the walk finds it.

use super::constants::{CODEC_CODE_DIGITS, LENGTH_INPUT, SIZE_FIELD, TITLE_TAG_NAME};
use super::diagnostics::description;
use crate::input::{
  DIAGNOSTIC_CHARGE, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, RAW_CODEC_IDENTIFIER_CHARGE, REFERENCE_CHARGE,
  STREAM_CHARGE, TAG_CHARGE, TAG_SET_CHARGE, UNDECODED_TEXT_CHARGE,
};
use crate::toy::constants::{COMPANION_EXTENSION, EXTENSION_SEPARATOR, TITLE_CODE};
use crate::toy::walker::FindingKind;
use crate::utilities::{decimal_length, widen};

/// The charge of the stream that a declaration of `number` keeps: its entry, its native identifier, the number in
/// decimal, and its one raw codec identifier, the code's four bytes in hexadecimal.
pub(crate) fn stream_charge(number: u8) -> u64 {
  STREAM_CHARGE
    .saturating_add(widen(decimal_length(u64::from(number))))
    .saturating_add(RAW_CODEC_IDENTIFIER_CHARGE)
    .saturating_add(widen(CODEC_CODE_DIGITS))
}

/// The charge of a title tag without its text, which the text's length joins: its entry and its name, as written
/// and as bytes, with the tag set of the whole file where it is the `first` title.
pub(crate) fn title_charge(first: bool) -> u64 {
  let tag_set = if first { TAG_SET_CHARGE } else { 0 };
  TAG_CHARGE
    .saturating_add(widen(TITLE_TAG_NAME.len()))
    .saturating_add(widen(TITLE_CODE.len()))
    .saturating_add(tag_set)
}

/// The charge of an expected companion's reference, with its identifier and its location where `identifier` gives
/// them.
pub(crate) fn reference_charge(identifier: Option<&str>) -> u64 {
  let named = identifier.map_or(0, |identifier| {
    let location = identifier
      .len()
      .saturating_add(EXTENSION_SEPARATOR.len_utf8())
      .saturating_add(COMPANION_EXTENSION.len());
    widen(identifier.len()).saturating_add(widen(location))
  });
  REFERENCE_CHARGE.saturating_add(named)
}

/// The charge of a diagnostic of `kind`: its entry, its code and its message.
pub(crate) fn diagnostic_charge(kind: FindingKind) -> u64 {
  let (_, code, message) = description(kind);
  DIAGNOSTIC_CHARGE
    .saturating_add(widen(code.len()))
    .saturating_add(widen(message.len()))
}

/// The charge of the bytes of a title that are not UTF-8, `data`, which the details keep with the offset of its
/// element: their entry, the undecoded text with the offset beside it, and the bytes, at their buffer's capacity.
pub(crate) fn undecoded_title_charge((_, data): &(u64, Vec<u8>)) -> u64 {
  UNDECODED_TEXT_CHARGE.saturating_add(widen(data.capacity()))
}

/// The charge of the exact value that keeps a length of `length` bytes beyond the exact range in the details: the
/// value with its field and its numerator, and its one input with its name and its value, the length in decimal.
pub(crate) fn exact_length_charge(length: u64) -> u64 {
  let digits = widen(decimal_length(length));
  EXACT_VALUE_CHARGE
    .saturating_add(widen(SIZE_FIELD.len()))
    .saturating_add(digits)
    .saturating_add(EXACT_INPUT_CHARGE)
    .saturating_add(widen(LENGTH_INPUT.len()))
    .saturating_add(digits)
}
