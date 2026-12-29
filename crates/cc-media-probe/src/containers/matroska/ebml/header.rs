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

//! The header of an element, its ID and its size (RFC 8794, sections 5 and 6, with errata 7189 and 7191, which RFC
//! 9559, section 4.2, takes in: 0x80 is an ID).

use super::constants::ROOT_ELEMENTS;
use crate::utilities::ebml::{LONGEST_ELEMENT_IDENTIFIER, LONGEST_ELEMENT_SIZE, integer_length, value_bits};
use crate::utilities::widen;

/// Why the bytes at a position are no element that can stand there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Damage {
  /// No Element ID: one of more than 4 bytes, one whose bits after the marker are all set, or one that a shorter form
  /// holds (section 5).
  Identifier,
  /// No size of at most 8 bytes (RFC 9559, section 4.3).
  Size,
  /// A size that is unknown, of an element that must have one (section 6.2). Where it ends, nothing tells.
  UnknownSize,
  /// An element that ends past the one that holds it, or past the largest offset.
  Overrun,
  /// An element that cannot stand at the root of a document, which holds an EBML header and a `Segment` (section 8;
  /// RFC 9559, section 5.1).
  Root,
}

/// Why no header was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeaderStop {
  /// The bytes end inside it. It is at least that long.
  Short(usize),
  /// It is damaged.
  Damaged(Damage),
}

/// An element's header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ElementHeader {
  /// The Element ID, with its marker.
  pub(crate) identifier: u32,
  /// The Element Data Size, absent where it is unknown (section 6.2).
  pub(crate) size: Option<u64>,
  /// The length of the Element Data Size.
  pub(crate) size_length: usize,
  /// The length of the header.
  pub(crate) length: usize,
}

/// The value of `bytes`, at most 8, most significant byte first.
pub(crate) fn big_endian(bytes: &[u8]) -> u64 {
  bytes.iter().fold(0, |value: u64, byte| {
    value.checked_shl(u8::BITS).unwrap_or_default() | u64::from(*byte)
  })
}

/// The bytes of an Element ID with its marker, of the `number` that holds it.
fn written(number: &[u8; LONGEST_ELEMENT_IDENTIFIER]) -> &[u8] {
  let ahead = number.iter().take_while(|byte| **byte == 0).count();
  number.get(ahead..).unwrap_or_default()
}

/// Whether an element that can stand at the root of a document can start with `bytes`, which end inside its header.
pub(super) fn can_start_at_root(bytes: &[u8]) -> bool {
  let can_be = |identifier: &u32| ElementHeader::can_start(*identifier, bytes);
  ROOT_ELEMENTS.iter().any(can_be)
}

impl ElementHeader {
  /// Whether `identifier`, a number, is an Element ID with its marker.
  pub(crate) fn is_identifier(identifier: u32) -> bool {
    let number = identifier.to_be_bytes();
    let own = written(&number);
    ElementHeader::read_identifier(own) == Ok((identifier, own.len()))
  }

  /// Whether an element of `identifier` can start with `bytes`, which can end inside its header, inside the ID too.
  pub(crate) fn can_start(identifier: u32, bytes: &[u8]) -> bool {
    let number = identifier.to_be_bytes();
    written(&number).iter().zip(bytes).all(|(own, byte)| own == byte)
  }

  /// The ID of the element that starts with `bytes`, which can end inside its header, and the bytes that this header
  /// takes at the least: all of them where it was read whole, and else those up to where it goes on or is damaged. No
  /// other element starts in them. Absent where the bytes hold no whole ID.
  pub(crate) fn begin(bytes: &[u8]) -> Option<(u32, usize)> {
    let (identifier, length) = ElementHeader::read_identifier(bytes).ok()?;
    let least = match ElementHeader::read(bytes) {
      Ok(header) => header.length,
      Err(HeaderStop::Short(least)) => least,
      // The first byte of the size is none.
      Err(HeaderStop::Damaged(_)) => length.saturating_add(1),
    };
    Some((identifier, least))
  }

  /// Where the element ends whose header starts at `position`, absent where its size is unknown or leads past the
  /// largest offset.
  pub(crate) fn end(&self, position: u64) -> Option<u64> {
    position.checked_add(widen(self.length))?.checked_add(self.size?)
  }

  /// The Element ID that `bytes` begin with, with its marker, and its length. It says what element starts there,
  /// whether or not the size behind it was read.
  ///
  /// # Errors
  ///
  /// The length of the ID where the bytes end inside it, or how the ID is damaged. The ID alone says what ends ahead of
  /// it, so it is asked for by itself, whether or not a size fits behind it (the review of plan revision 310).
  pub(crate) fn read_identifier(bytes: &[u8]) -> Result<(u32, usize), HeaderStop> {
    let first = bytes.first().ok_or(HeaderStop::Short(1))?;
    let identifier_length = integer_length(*first);
    if identifier_length > LONGEST_ELEMENT_IDENTIFIER {
      return Err(HeaderStop::Damaged(Damage::Identifier));
    }
    let identifier = bytes
      .get(..identifier_length)
      .ok_or(HeaderStop::Short(identifier_length))
      .map(big_endian)?;
    let every_bit = value_bits(identifier_length);
    let value = identifier & every_bit;
    // A form shorter by a byte holds every value below its own bits all set, which are no value.
    if value == every_bit || value < value_bits(identifier_length.saturating_sub(1)) {
      return Err(HeaderStop::Damaged(Damage::Identifier));
    }
    Ok((u32::try_from(identifier).unwrap_or(u32::MAX), identifier_length))
  }

  /// Reads the header that `bytes` begin with.
  ///
  /// # Errors
  ///
  /// The least length that the header has where the bytes end inside it, or how it is damaged.
  pub(crate) fn read(bytes: &[u8]) -> Result<ElementHeader, HeaderStop> {
    let (identifier, identifier_length) = ElementHeader::read_identifier(bytes)?;
    let with_a_size = identifier_length.saturating_add(1);
    let first = bytes.get(identifier_length).ok_or(HeaderStop::Short(with_a_size))?;
    let size_length = integer_length(*first);
    if size_length > LONGEST_ELEMENT_SIZE {
      return Err(HeaderStop::Damaged(Damage::Size));
    }
    let length = identifier_length.saturating_add(size_length);
    let every_bit = value_bits(size_length);
    let size = bytes
      .get(identifier_length..length)
      .ok_or(HeaderStop::Short(length))
      .map(big_endian)?
      & every_bit;
    Ok(ElementHeader {
      identifier,
      size: Some(size).filter(|size| *size != every_bit),
      size_length,
      length,
    })
  }
}
