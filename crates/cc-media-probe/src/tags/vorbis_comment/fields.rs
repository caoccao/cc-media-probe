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

//! `comment_fields`, the fields of a Vorbis comment structure whose bytes are all at hand, such as the body of FLAC's
//! Vorbis comment metadata block (RFC 9639 section 8.6): "the metadata block header is directly followed by 4 bytes
//! containing the length in bytes of the vendor string as an unsigned number coded little-endian. The vendor string
//! follows", then "4 bytes containing the number of fields", and each field "stored with a 4-byte length". The bytes
//! are the structure's whole extent, so a length that runs past them damages the structure.

use crate::utilities::ByteReader;

/// A Vorbis comment structure whose lengths run past its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CommentDamaged;

/// The fields of a Vorbis comment structure, each its bytes as stored, in their order.
#[derive(Clone, Debug)]
pub(crate) struct CommentFields<'bytes> {
  /// The reader of the structure, at the next field's length.
  reader: ByteReader<'bytes>,
  /// The fields not read yet.
  remaining: u32,
}

/// The fields of the Vorbis comment structure that `bytes` hold whole, after its vendor string and number of fields,
/// or the damage of a structure whose vendor string or number of fields runs past them.
pub(crate) fn comment_fields(bytes: &[u8]) -> Result<CommentFields<'_>, CommentDamaged> {
  let mut reader = ByteReader::new(bytes);
  // vendor string's length (RFC 9639 section 8.6)
  let vendor_length = length(&mut reader)?;
  // vendor string
  reader.skip(vendor_length).map_err(|_| CommentDamaged)?;
  // number of fields
  let remaining = reader.little_endian::<u32>().map_err(|_| CommentDamaged)?;
  Ok(CommentFields { reader, remaining })
}

/// The next length of the structure, coded little-endian in 4 bytes.
fn length(reader: &mut ByteReader<'_>) -> Result<usize, CommentDamaged> {
  let length = reader.little_endian::<u32>().map_err(|_| CommentDamaged)?;
  usize::try_from(length).map_err(|_| CommentDamaged)
}

impl<'bytes> Iterator for CommentFields<'bytes> {
  type Item = Result<&'bytes [u8], CommentDamaged>;

  /// The next field as stored, or the damage of one that runs past the bytes, after which no field follows.
  fn next(&mut self) -> Option<Self::Item> {
    self.remaining = self.remaining.checked_sub(1)?;
    // field length, then the field (RFC 9639 section 8.6)
    let field = length(&mut self.reader).and_then(|length| self.reader.take(length).map_err(|_| CommentDamaged));
    if field.is_err() {
      self.remaining = 0;
    }
    Some(field)
  }
}

#[cfg(test)]
mod tests {
  use super::{CommentDamaged, comment_fields};

  /// The Vorbis comment structure of `vendor` and `fields`, each length little-endian.
  fn structure(vendor: &[u8], fields: &[&[u8]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(u32::try_from(vendor.len()).unwrap().to_le_bytes());
    bytes.extend(vendor);
    bytes.extend(u32::try_from(fields.len()).unwrap().to_le_bytes());
    for field in fields {
      bytes.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
      bytes.extend(*field);
    }
    bytes
  }

  #[test]
  fn gives_each_field_as_stored_in_order() {
    // The structure of RFC 9639, Appendix D.2's Vorbis comment: the vendor string and one field.
    let bytes = structure(b"reference libFLAC 1.3.3 20190804", &[b"TITLE=Lorem"]);
    let fields: Vec<_> = comment_fields(&bytes).unwrap().collect();
    assert_eq!(fields, [Ok(&b"TITLE=Lorem"[..])]);
    let none = structure(b"", &[]);
    assert_eq!(comment_fields(&none).unwrap().count(), 0);
  }

  #[test]
  fn a_length_that_runs_past_the_bytes_damages_the_structure() {
    let bytes = structure(b"vendor", &[b"A=1", b"B=2"]);
    // The vendor string's length runs past the bytes.
    assert_eq!(comment_fields(&bytes[..3]).err(), Some(CommentDamaged));
    assert_eq!(comment_fields(&bytes[..9]).err(), Some(CommentDamaged));
    // The number of fields runs past them.
    assert_eq!(comment_fields(&bytes[..12]).err(), Some(CommentDamaged));
    // The second field's length, then its text, runs past them, and no field follows the damage.
    let cut: Vec<_> = comment_fields(&bytes[..bytes.len() - 1]).unwrap().collect();
    assert_eq!(cut, [Ok(&b"A=1"[..]), Err(CommentDamaged)]);
    let mut more = structure(b"", &[b"A=1"]);
    more[4] = 3;
    let fields: Vec<_> = comment_fields(&more).unwrap().collect();
    assert_eq!(fields, [Ok(&b"A=1"[..]), Err(CommentDamaged)]);
  }
}
