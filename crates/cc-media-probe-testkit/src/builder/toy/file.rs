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

//! `ToyFile`, a toy file as values (`docs/design/toy-format.md` section 2): its header and its elements, whose
//! first element's offset, lengths and references `build` computes.

use super::constants::{FILE_HEADER_LENGTH, NO_FLAGS, SIGNATURE, SIGNATURE_LENGTH, VERSION};
use super::element::ToyElement;
use super::layout::Layout;
use crate::builder::BuildError;

/// A toy file: the file header's values, the padding before the first element, and the elements. The first
/// element's offset is computed from the padding unless the file states one.
///
/// ```
/// use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile};
///
/// let file = ToyFile::new().element(ToyElement::title("Main")).build().unwrap();
/// assert_eq!(file, b"CCToy\0\x01\0\0\0\0\x0cTITL\0\0\0\x04Main");
///
/// // Padding moves the first element, and the stated offset can be one that no element has.
/// let padded = ToyFile::new().with_padding(4).build().unwrap();
/// assert_eq!(padded, b"CCToy\0\x01\0\0\0\0\x10\0\0\0\0");
/// let wrong = ToyFile::new().with_first_element(64).with_version(2).build().unwrap();
/// assert_eq!(wrong, b"CCToy\0\x02\0\0\0\0\x40");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToyFile {
  signature: [u8; SIGNATURE_LENGTH],
  version: u8,
  flags: u8,
  padding: u32,
  first_element: Option<u32>,
  elements: Vec<ToyElement>,
}

impl Default for ToyFile {
  fn default() -> ToyFile {
    ToyFile::new()
  }
}

impl ToyFile {
  /// A file of no element, whose first element would follow the file header.
  #[must_use]
  pub fn new() -> ToyFile {
    ToyFile {
      signature: SIGNATURE,
      version: VERSION,
      flags: NO_FLAGS,
      padding: 0,
      first_element: None,
      elements: Vec::new(),
    }
  }

  /// The same file with `element` after its elements.
  #[must_use]
  pub fn element(mut self, element: ToyElement) -> ToyFile {
    self.elements.push(element);
    self
  }

  /// The same file with `length` zero bytes of padding between the header and the first element.
  #[must_use]
  pub fn with_padding(mut self, length: u32) -> ToyFile {
    self.padding = length;
    self
  }

  /// The same file with `offset` written as the first element's offset instead of the computed one.
  #[must_use]
  pub fn with_first_element(mut self, offset: u32) -> ToyFile {
    self.first_element = Some(offset);
    self
  }

  /// The same file with another signature.
  #[must_use]
  pub fn with_signature(self, signature: [u8; SIGNATURE_LENGTH]) -> ToyFile {
    ToyFile { signature, ..self }
  }

  /// The same file with another version.
  #[must_use]
  pub fn with_version(self, version: u8) -> ToyFile {
    ToyFile { version, ..self }
  }

  /// The same file with flags, which a reader ignores.
  #[must_use]
  pub fn with_flags(self, flags: u8) -> ToyFile {
    ToyFile { flags, ..self }
  }

  /// The bytes of the file.
  ///
  /// # Errors
  ///
  /// `BuildError::TooWide` for an element whose body does not fit its 32-bit length or a padding that pushes the
  /// first element's offset beyond its field, and `BuildError::UnknownLabel` or `BuildError::DuplicateLabel` for a
  /// title reference whose label no element has, or two elements of one label.
  pub fn build(&self) -> Result<Vec<u8>, BuildError> {
    let computed = FILE_HEADER_LENGTH
      .checked_add(self.padding)
      .ok_or(BuildError::TooWide {
        value: u64::from(FILE_HEADER_LENGTH).saturating_add(u64::from(self.padding)),
        bits: u32::BITS,
      })?;
    let mut layout = Layout::default();
    layout.raw(&self.signature);
    layout.raw(&[self.version, self.flags]);
    layout.raw(&self.first_element.unwrap_or(computed).to_be_bytes());
    layout.raw(&vec![0; usize::try_from(self.padding).unwrap_or(usize::MAX)]);
    for element in &self.elements {
      layout.element(element)?;
    }
    layout.into_bytes()
  }
}
