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

//! The primary language subtag of a code of ISO 639-2, which the two files of the table list in ascending order, and
//! whether a code is a terminology code that differs from its bibliographic code.

use super::codes_from_m::CODES_FROM_M;
use super::codes_through_l::CODES_THROUGH_L;
use super::terminology_codes::TERMINOLOGY_CODES;
use crate::model::language::constants::ISO639_CODE_LENGTH;

/// The primary language subtag of the language that `code`, in lowercase, names in ISO 639-2, or `None` for a code
/// that the code list does not hold.
pub(crate) fn primary_subtag(code: [u8; ISO639_CODE_LENGTH]) -> Option<&'static str> {
  [CODES_THROUGH_L.as_slice(), CODES_FROM_M.as_slice()]
    .into_iter()
    .find_map(|codes| {
      let index = codes.binary_search_by(|(listed, _)| listed.cmp(&code)).ok()?;
      codes.get(index).map(|(_, subtag)| *subtag)
    })
}

/// Whether `code`, in lowercase, is a terminology code of ISO 639-2 that differs from its bibliographic code.
pub(crate) fn is_terminology_code(code: [u8; ISO639_CODE_LENGTH]) -> bool {
  TERMINOLOGY_CODES.binary_search(&code).is_ok()
}

#[cfg(test)]
mod tests {
  use super::super::codes_from_m::CODES_FROM_M;
  use super::super::codes_through_l::CODES_THROUGH_L;
  use super::super::terminology_codes::TERMINOLOGY_CODES;
  use super::{is_terminology_code, primary_subtag};

  #[test]
  fn gives_the_shortest_subtag_of_each_code() {
    // The bibliographic and terminology codes of one language, a code without an ISO 639-1 code, and the special
    // codes of RFC 5646 section 4.1, which name no language.
    for (code, subtag) in [
      (b"ger", "de"),
      (b"deu", "de"),
      (b"fre", "fr"),
      (b"tib", "bo"),
      (b"bod", "bo"),
      (b"eng", "en"),
      (b"ace", "ace"),
      (b"und", "und"),
      (b"mis", "mis"),
      (b"mul", "mul"),
      (b"zxx", "zxx"),
      (b"zza", "zza"),
    ] {
      assert_eq!(primary_subtag(*code), Some(subtag), "{code:?}");
    }
    for code in [b"qaa", b"xyz", b"aaa", b"zzz"] {
      assert_eq!(primary_subtag(*code), None, "{code:?}");
    }
  }

  #[test]
  fn holds_each_file_in_ascending_order_split_at_m() {
    assert!(CODES_THROUGH_L.is_sorted_by(|first, second| first.0 < second.0));
    assert!(CODES_FROM_M.is_sorted_by(|first, second| first.0 < second.0));
    assert!(CODES_THROUGH_L.iter().all(|(code, _)| code[0] < b'm'));
    assert!(CODES_FROM_M.iter().all(|(code, _)| code[0] >= b'm'));
    assert_eq!(CODES_THROUGH_L.len() + CODES_FROM_M.len(), 506);
  }

  #[test]
  fn knows_the_terminology_codes_that_differ_from_their_bibliographic_codes() {
    for code in [b"fra", b"deu", b"zho", b"bod", b"ces"] {
      assert!(is_terminology_code(*code), "{code:?}");
      assert!(primary_subtag(*code).is_some());
    }
    for code in [b"fre", b"ger", b"eng", b"ace", b"und", b"yue"] {
      assert!(!is_terminology_code(*code), "{code:?}");
    }
    assert!(TERMINOLOGY_CODES.is_sorted());
    assert_eq!(TERMINOLOGY_CODES.len(), 20);
  }
}
