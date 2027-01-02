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

//! Version decisions for individual track elements (RFC 9559 sections 7 and 18.10,
//! RFC 8794 sections 11.1.6.13, 11.1.6.14 and 15.2).

#[cfg(feature = "serde")]
use crate::containers::matroska::ebml::ElementHeader;
use crate::containers::matroska::schema::{Definition, Standing};
use crate::form_record::form_record;
use crate::source::SourceOffset;

form_record! {
  /// One element whose version lies outside the document's declared version.
  /// The enclosing track identifies the stream. The position distinguishes repetitions,
  /// but for elements that the file holds compressed, which share one.
  ///
  /// ```
  /// use cc_media_probe::details::ElementVersionNote;
  ///
  /// fn introduced_later(note: &ElementVersionNote) -> Option<(u32, u8)> {
  ///     (!note.is_discarded()).then(|| (note.element_identifier(), note.version_bound()))
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ElementVersionNote {
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::form::write_decimal", deserialize_with = "crate::form::read_decimal"))]
    element_identifier: u32,
    position: SourceOffset,
    version_bound: u8,
    discarded: bool,
  }
  check = ElementVersionNote::check_form;
}

impl ElementVersionNote {
  /// What every writer of the form keeps: an Element ID with its marker, a place in the primary input behind its first
  /// byte, and a bound that the decision can have. Which element has which bound is the table's of the version that
  /// wrote the note, which a later one can correct (JSON guide section 9). Each note is judged by itself: their order
  /// and the places that they share are for the consistency check (the review of plan revision 364).
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let place = self.position();
    (ElementHeader::is_identifier(self.element_identifier())
      && (self.is_discarded() || self.version_bound() > 1)
      && place.offset() > 0
      && *place == SourceOffset::of_primary(place.offset()))
    .then_some(())
    .ok_or(super::constants::NOTE_MESSAGE)
  }

  pub(crate) fn at(element: &Definition, position: u64, standing: Standing) -> Option<Self> {
    let version_bound = match standing {
      Standing::Newer => element.first_version,
      Standing::Obsolete => element.last_version?,
      _ => return None,
    };
    Some(Self {
      element_identifier: element.identifier,
      position: SourceOffset::of_primary(position),
      version_bound,
      discarded: standing == Standing::Obsolete,
    })
  }

  /// The EBML Element ID including its length marker.
  #[must_use]
  pub fn element_identifier(&self) -> u32 {
    self.element_identifier
  }

  /// The first byte of this occurrence's ID in the primary input. An element of settings
  /// that another content encoding compresses has no ID there. Its place is that of the
  /// `ContentCompression` or `ContentEncryption` that holds the settings.
  #[must_use]
  pub fn position(&self) -> &SourceOffset {
    &self.position
  }

  /// The last supported document version for a discarded element, or the first
  /// supported version for one read despite its introduction in a later version.
  #[must_use]
  pub fn version_bound(&self) -> u8 {
    self.version_bound
  }

  /// Whether the version rule discarded this element. A decision to read it
  /// does not guarantee that the payload was complete or its value usable.
  #[must_use]
  pub fn is_discarded(&self) -> bool {
    self.discarded
  }
}
