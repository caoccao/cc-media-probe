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

//! The value of an EBML String Element, as detection's rule and the validation check compare the `DocType`: it ends
//! at the element's end or at its first null octet, and "any Null octet itself and any following data within that
//! Element SHOULD be ignored" (RFC 8794, section 13, whose Table 11 reads `65 62 00 6C` as `65 62`). The eighth review
//! of the proposal read a `DocType` "webm" followed by a null octet and another byte not match, where both compared
//! every byte after the name with a null octet.

use super::constants::containers::NULL_OCTET;

/// The bytes of a string element of `length` bytes that decide whether its value is `wanted`: those of `wanted`, and
/// the byte after them, which ends the value where it is a null octet; the bytes after that one are ignored.
#[must_use]
pub(crate) fn deciding_length(length: usize, wanted: &[u8]) -> usize {
  length.min(wanted.len().saturating_add(1))
}

/// Whether a string element of `length` bytes, of which `held` are held from its start, can have the value `wanted`,
/// each byte held that decides compared: one shorter than `wanted` cannot.
#[must_use]
pub(crate) fn agrees(held: &[u8], length: usize, wanted: &[u8]) -> bool {
  length >= wanted.len()
    && held
      .iter()
      .take(deciding_length(length, wanted))
      .enumerate()
      .all(|(position, byte)| {
        wanted
          .get(position)
          .map_or(*byte == NULL_OCTET, |expected| byte == expected)
      })
}
