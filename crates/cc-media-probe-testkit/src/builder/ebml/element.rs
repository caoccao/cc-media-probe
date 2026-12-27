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

//! `EbmlElement`, an element of an EBML document as values.

use super::checksum::crc32;
use super::constants::{CHECKSUM_IDENTIFIER, LONGEST_SIZE, VALUE_BITS_PER_BYTE};
use crate::builder::BuildError;

/// The size that an element states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Size {
  /// The length of its data, in the shortest form.
  Shortest,
  /// The length of its data, in a form of that many bytes.
  OfLength(u32),
  /// That value in the shortest form, whatever the length of its data.
  Stated(u64),
  /// The unknown size, in a form of that many bytes.
  Unknown(u32),
}

/// What an element holds.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Content {
  /// Bytes.
  Data(Vec<u8>),
  /// Other elements.
  Children(Vec<EbmlElement>),
}

/// An EBML element: its ID, and its data or the elements in it. `build()` gives its bytes, with its size.
///
/// ```
/// use cc_media_probe_testkit::builder::ebml::EbmlElement;
///
/// // An `Info` element that holds a `Title`.
/// let title = EbmlElement::new(0x7BA9, "toy");
/// let information = EbmlElement::master(0x1549_A966, [title]);
/// assert_eq!(information.build().unwrap(), b"\x15\x49\xa9\x66\x86\x7b\xa9\x83toy");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EbmlElement {
  identifier: u32,
  size: Size,
  content: Content,
  has_checksum: bool,
}

impl EbmlElement {
  /// The element with that ID, its marker included, over `data`.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// assert_eq!(EbmlElement::new(0xEC, [0, 0]).build().unwrap(), [0xEC, 0x82, 0, 0]);
  /// // An identifier of zero is a byte that a walk refuses, and not left out.
  /// assert_eq!(EbmlElement::new(0, [0x80]).build().unwrap(), [0, 0x81, 0x80]);
  /// ```
  #[must_use]
  pub fn new(identifier: u32, data: impl Into<Vec<u8>>) -> EbmlElement {
    EbmlElement {
      identifier,
      size: Size::Shortest,
      content: Content::Data(data.into()),
      has_checksum: false,
    }
  }

  /// The element with that ID over an unsigned integer, in the fewest bytes that hold it. A 0 takes a byte too, since
  /// an element without data has its default (RFC 8794, section 6.1), as the review of plan revision 290 asked, which
  /// read a `FlagEnabled` of 0 as its default of 1.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// assert_eq!(EbmlElement::unsigned(0xD7, 256).build().unwrap(), [0xD7, 0x82, 1, 0]);
  /// assert_eq!(EbmlElement::unsigned(0xB9, 0).build().unwrap(), [0xB9, 0x81, 0]);
  /// ```
  #[must_use]
  pub fn unsigned(identifier: u32, value: u64) -> EbmlElement {
    EbmlElement::new(identifier, shortest_form(&value.to_be_bytes()))
  }

  /// The master element with that ID over `children`.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// assert_eq!(EbmlElement::master(0xE1, []).build().unwrap(), [0xE1, 0x80]);
  /// ```
  #[must_use]
  pub fn master(identifier: u32, children: impl Into<Vec<EbmlElement>>) -> EbmlElement {
    let content = Content::Children(children.into());
    EbmlElement {
      content,
      ..EbmlElement::new(identifier, [])
    }
  }

  /// The element with its size in a form of `length` bytes, from 1 to 8.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// // The size 2 in the forms of RFC 8794, table 2.
  /// let of_length = |length| EbmlElement::new(0xEC, "ab").with_size_length(length).build().unwrap();
  /// assert_eq!(of_length(2), b"\xec\x40\x02ab");
  /// assert_eq!(of_length(4), b"\xec\x10\x00\x00\x02ab");
  /// ```
  #[must_use]
  pub fn with_size_length(self, length: u32) -> EbmlElement {
    self.with(Size::OfLength(length))
  }

  /// The element that states `size`, whatever its data have.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// assert_eq!(EbmlElement::new(0xEC, "ab").with_size(200).build().unwrap(), b"\xec\x40\xc8ab");
  /// ```
  #[must_use]
  pub fn with_size(self, size: u64) -> EbmlElement {
    self.with(Size::Stated(size))
  }

  /// The element of unknown size, in a form of `length` bytes, from 1 to 8.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// let segment = EbmlElement::master(0x1853_8067, []);
  /// assert_eq!(segment.clone().with_unknown_size(1).build().unwrap(), b"\x18\x53\x80\x67\xff");
  /// assert_eq!(segment.with_unknown_size(2).build().unwrap(), b"\x18\x53\x80\x67\x7f\xff");
  /// ```
  #[must_use]
  pub fn with_unknown_size(self, length: u32) -> EbmlElement {
    self.with(Size::Unknown(length))
  }

  /// The element with that size.
  fn with(self, size: Size) -> EbmlElement {
    EbmlElement { size, ..self }
  }

  /// The master element with a `CRC-32` over its children, ahead of them.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::ebml::{EbmlElement, crc32};
  ///
  /// let children = [EbmlElement::unsigned(0xD7, 1)];
  /// let bytes = EbmlElement::master(0xAE, children).with_checksum().build().unwrap();
  /// assert_eq!(&bytes[..4], [0xAE, 0x89, 0xBF, 0x84]);
  /// assert_eq!(bytes[4..8], crc32(&bytes[8..]).to_le_bytes());
  /// ```
  #[must_use]
  pub fn with_checksum(self) -> EbmlElement {
    EbmlElement {
      has_checksum: true,
      ..self
    }
  }

  /// The element's bytes.
  ///
  /// # Errors
  ///
  /// `BuildError::TooWide` for a size that does not fit the form asked for, the unknown size's among those, and
  /// `BuildError::SizeLength` for a form of no byte or of more than 8.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::BuildError;
  /// use cc_media_probe_testkit::builder::ebml::EbmlElement;
  ///
  /// let element = EbmlElement::new(0xEC, vec![0; 127]);
  /// // 127 in one byte would be the unknown size (RFC 8794, section 6.3).
  /// let error = element.clone().with_size_length(1).build().unwrap_err();
  /// assert_eq!(error, BuildError::TooWide { value: 127, bits: 7 });
  /// assert_eq!(&element.build().unwrap()[..3], [0xEC, 0x40, 0x7F]);
  /// let error = element.with_unknown_size(9).build().unwrap_err();
  /// assert_eq!(error, BuildError::SizeLength(9));
  /// assert_eq!(error.to_string(), "an element's size takes 1 to 8 bytes, not 9");
  /// ```
  pub fn build(&self) -> Result<Vec<u8>, BuildError> {
    let mut data = match &self.content {
      Content::Data(data) => data.clone(),
      Content::Children(children) => {
        let children: Result<Vec<Vec<u8>>, BuildError> = children.iter().map(EbmlElement::build).collect();
        children?.concat()
      }
    };
    if self.has_checksum {
      let checksum = EbmlElement::new(CHECKSUM_IDENTIFIER, crc32(&data).to_le_bytes()).build()?;
      data = [checksum, data].concat();
    }
    let own = u64::try_from(data.len()).unwrap_or(u64::MAX);
    let size = match self.size {
      Size::Shortest => shortest(own)?,
      Size::Stated(size) => shortest(size)?,
      Size::OfLength(length) => integer(own, length)?,
      Size::Unknown(length) => {
        fitting(length)?;
        bytes_of(every_bit(length), length)
      }
    };
    let identifier = self.identifier.to_be_bytes();
    Ok([shortest_form(&identifier), &size, &data].concat())
  }
}

/// The bytes without the zeros that they start with, but for the last one, so that a value or an identifier of zero is
/// the byte that it is. No element has that identifier, and a walk refuses it (RFC 8794, section 5), as the review of
/// plan revision 297 asked, which built an element of another one.
fn shortest_form(bytes: &[u8]) -> &[u8] {
  let zeros = bytes.iter().take_while(|byte| **byte == 0).count();
  let start = zeros.min(bytes.len().saturating_sub(1));
  bytes.get(start..).unwrap_or_default()
}

/// The bits of the value of a variable-size integer of `length` bytes, all of them set.
fn every_bit(length: u32) -> u64 {
  let bits = length.saturating_mul(VALUE_BITS_PER_BYTE);
  1_u64.checked_shl(bits).unwrap_or_default().wrapping_sub(1)
}

/// The variable-size integer of `length` bytes over `value`, which fits it.
fn bytes_of(value: u64, length: u32) -> Vec<u8> {
  let marked = value | every_bit(length).saturating_add(1);
  let start = LONGEST_SIZE.saturating_sub(length);
  let start = usize::try_from(start).unwrap_or_default();
  marked.to_be_bytes().get(start..).unwrap_or_default().to_vec()
}

/// Whether a size can take `length` bytes.
fn fitting(length: u32) -> Result<(), BuildError> {
  if (1..=LONGEST_SIZE).contains(&length) {
    Ok(())
  } else {
    Err(BuildError::SizeLength(length))
  }
}

/// The variable-size integer of `length` bytes over `value`, where it fits and is not the unknown size.
fn integer(value: u64, length: u32) -> Result<Vec<u8>, BuildError> {
  fitting(length)?;
  if value < every_bit(length) {
    Ok(bytes_of(value, length))
  } else {
    let bits = length.saturating_mul(VALUE_BITS_PER_BYTE);
    Err(BuildError::TooWide { value, bits })
  }
}

/// The shortest variable-size integer over `value`.
fn shortest(value: u64) -> Result<Vec<u8>, BuildError> {
  let fits = |length: &u32| value < every_bit(*length);
  let length = (1..LONGEST_SIZE).find(fits).unwrap_or(LONGEST_SIZE);
  integer(value, length)
}
