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
//! Whether two uppercase letters are a region subtag of the registry, which the table lists in ascending order.

use super::region_subtags::REGION_SUBTAGS;
use crate::model::language::constants::COUNTRY_CODE_LENGTH;

/// Whether `region`, in uppercase, is a two-letter region subtag of the IANA Language Subtag Registry.
pub(crate) fn is_region_subtag(region: [u8; COUNTRY_CODE_LENGTH]) -> bool {
  REGION_SUBTAGS.binary_search(&region).is_ok()
}

#[cfg(test)]
mod tests {
  use super::super::region_subtags::REGION_SUBTAGS;
  use super::is_region_subtag;

  #[test]
  fn holds_the_assigned_private_use_and_deprecated_subtags() {
    // Assigned, exceptionally reserved, private use from a range and alone, and deprecated with a preferred value.
    for region in [
      b"GB", b"CA", b"US", b"EU", b"AC", b"QM", b"QZ", b"XK", b"AA", b"ZZ", b"BU", b"YU",
    ] {
      assert!(is_region_subtag(*region), "{region:?}");
    }
    // Unassigned, the synonym that RFC 5646 section 2.2.4 leaves out, and lowercase.
    for region in [b"AB", b"UK", b"QL", b"gb"] {
      assert!(!is_region_subtag(*region), "{region:?}");
    }
    assert!(REGION_SUBTAGS.is_sorted());
  }
}
