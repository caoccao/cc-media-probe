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

//! The file header of the toy format: the signature, the version, the flags and the offset of the first element
//! (`docs/design/toy-format.md` section 2.1).

use super::constants::{
  FILE_HEADER_LENGTH, FIRST_ELEMENT_OFFSET_START, SIGNATURE, SIGNATURE_LENGTH, VERSION, VERSION_AND_FLAGS_LENGTH,
  WORD_LENGTH,
};
use crate::utilities::{ByteReader, widen};

/// The offset of the first element that a toy file's header states, or `None` for a header of another format: another
/// signature or version, or a first element inside the header. A reader ignores the flags.
pub(crate) fn first_element(header: &[u8; FILE_HEADER_LENGTH]) -> Option<u64> {
  let mut reader = ByteReader::new(header);
  // signature (section 2.1)
  let signature: [u8; SIGNATURE_LENGTH] = reader.array().ok()?;
  // version and flags (section 2.1)
  let [version, _flags]: [u8; VERSION_AND_FLAGS_LENGTH] = reader.array().ok()?;
  // offset of the first element (section 2.1)
  let first_element = u64::from(reader.big_endian::<u32>().ok()?);
  let header_length = u64::try_from(FILE_HEADER_LENGTH).ok()?;
  (signature == SIGNATURE && version == VERSION && first_element >= header_length).then_some(first_element)
}

/// Whether `bytes`, the start of a file header that ended early, can still begin a toy file: a start of the
/// signature and, once the version byte is there, the one version (section 4). Then detection lacked data, rather
/// than finding another format.
pub(crate) fn is_header_prefix(bytes: &[u8]) -> bool {
  let signature = bytes.get(..bytes.len().min(SIGNATURE_LENGTH)).unwrap_or_default();
  SIGNATURE.starts_with(signature) && bytes.get(SIGNATURE_LENGTH).is_none_or(|version| *version == VERSION)
}

/// The least offset of the first element that `bytes`, the start of a file header that ended early, still allow:
/// the bytes of the offset that are there, followed by zeros, and never inside the header (section 2.1).
pub(crate) fn least_first_element(bytes: &[u8]) -> u64 {
  let mut offset = [0_u8; WORD_LENGTH];
  let read = bytes.get(FIRST_ELEMENT_OFFSET_START..).unwrap_or_default();
  for (target, byte) in offset.iter_mut().zip(read) {
    *target = *byte;
  }
  u64::from(u32::from_be_bytes(offset)).max(widen(FILE_HEADER_LENGTH))
}

#[cfg(test)]
mod tests {
  use super::{first_element, is_header_prefix, least_first_element};

  #[test]
  fn reads_the_offset_of_the_first_element() {
    assert_eq!(first_element(b"CCToy\x00\x01\x00\x00\x00\x00\x0c"), Some(12));
    assert_eq!(first_element(b"CCToy\x00\x01\xff\x00\x00\x01\x00"), Some(256));
  }

  #[test]
  fn refuses_another_signature_version_or_a_first_element_inside_the_header() {
    assert_eq!(first_element(b"CCToY\x00\x01\x00\x00\x00\x00\x0c"), None);
    assert_eq!(first_element(b"CCToy\x00\x02\x00\x00\x00\x00\x0c"), None);
    assert_eq!(first_element(b"CCToy\x00\x01\x00\x00\x00\x00\x0b"), None);
  }

  #[test]
  fn tells_a_start_of_a_toy_file_from_another_format() {
    assert!(is_header_prefix(b""));
    assert!(is_header_prefix(b"CCT"));
    assert!(is_header_prefix(b"CCToy\x00\x01\x00\x00"));
    assert!(!is_header_prefix(b"CCX"));
    assert!(!is_header_prefix(b"CCToy\x00\x02"));
  }

  #[test]
  fn bounds_the_first_element_by_the_offset_s_bytes_that_are_there() {
    assert_eq!(least_first_element(b"CCToy\x00\x01"), 12);
    assert_eq!(least_first_element(b"CCToy\x00\x01\x00\x00\x01"), 65_536);
    assert_eq!(least_first_element(b"CCToy\x00\x01\x00\x00\x00\x00"), 12);
    assert_eq!(least_first_element(b"CCToy\x00\x01\x00\x00\x00\x00\x20"), 32);
  }
}
