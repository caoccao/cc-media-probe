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

//! What a codec header gave of a record that was read (`api.md` section 5.4, "A header that the report cannot keep"):
//! a value of the provenance `bitstream`, which only a codec header gives (field guide section 1).

use crate::model::Provenance;

/// A record whose values stand beside their provenances.
pub(crate) trait HeaderGiven {
  /// Whether a codec header gave one of the record's own values, those of the records that it holds left out.
  fn header_given(&self) -> bool;
}

/// Whether one of `provenances`, those of a record's values, says that a codec header gave its value.
pub(crate) fn any_header_given<'record>(provenances: impl IntoIterator<Item = &'record Option<Provenance>>) -> bool {
  provenances
    .into_iter()
    .flatten()
    .any(|provenance| matches!(provenance, Provenance::Bitstream))
}

/// A field supplied directly by a declaration or a bitstream, with future origins kept (JSON guide section 7.1).
pub(crate) fn check_direct<'record>(
  origins: impl IntoIterator<Item = &'record Option<Provenance>>,
) -> Result<(), &'static str> {
  if origins
    .into_iter()
    .flatten()
    .any(|origin| matches!(origin, Provenance::Derived))
  {
    return Err(super::constants::ORIGIN_MESSAGE);
  }
  Ok(())
}
