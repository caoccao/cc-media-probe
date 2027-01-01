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

//! The values of elements that the file does not store, or stores without data (RFC 8794 sections 6.1 and 11.1.19). Each
//! is the default that the schema table gives the element, and an element without one is stored or absent. A later
//! table can correct a default, so the reader takes any value (JSON guide section 9; the review of plan revision 359).

use crate::consistency::DEFAULT_MESSAGE;
use crate::containers::matroska::ebml::constants::{DOCUMENT_TYPE_READ_VERSION, DOCUMENT_TYPE_VERSION};
use crate::containers::matroska::schema::constants::TIMESTAMP_SCALE;
use crate::containers::matroska::schema::{DefaultValue, find};
use crate::details::{MatroskaDetails, MatroskaTrackDetails, StoredValue};

/// Checks that each field is stored or the default of the element with the ID beside it.
fn check<'details>(
  fields: impl IntoIterator<Item = (u32, Option<&'details StoredValue<u64>>)>,
) -> Result<(), &'static str> {
  let is_possible = |(identifier, field): (u32, Option<&StoredValue<u64>>)| {
    let default = || find(identifier).and_then(|entry| entry.definition.default);
    field.is_none_or(|own| own.is_stored() || default() == Some(DefaultValue::Unsigned(*own.value())))
  };
  if fields.into_iter().all(is_possible) {
    Ok(())
  } else {
    Err(DEFAULT_MESSAGE)
  }
}

impl MatroskaTrackDetails {
  /// Checks what the entry alone says: its flags and its version notes.
  pub(crate) fn check_alone(&self) -> Result<(), &'static str> {
    self.check_defaults()?;
    self.check_notes()
  }

  fn check_defaults(&self) -> Result<(), &'static str> {
    check(self.flags().map(|flag| (flag.identifier, flag.field)))
  }
}

impl MatroskaDetails {
  /// Checks what the details alone say: the defaults of the document, of the segment and of each entry, and the version
  /// notes.
  pub(crate) fn check_alone(&self) -> Result<(), &'static str> {
    check([
      (DOCUMENT_TYPE_VERSION, self.document_type_version()),
      (DOCUMENT_TYPE_READ_VERSION, self.document_type_read_version()),
      (TIMESTAMP_SCALE, self.timestamp_scale()),
    ])?;
    self
      .tracks()
      .iter()
      .try_for_each(MatroskaTrackDetails::check_defaults)?;
    self.check_notes()
  }
}
