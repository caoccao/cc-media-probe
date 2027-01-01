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

//! The flags of a `TrackEntry` with their IDs, defaults and first versions (RFC 9559 sections 5.1.4.1.4 to 5.1.4.1.12).

use super::content::{element, number};
use crate::constants::{ENABLED_FLAG_VERSION, OPTIONAL_FLAG_VERSION};
use crate::containers::matroska::schema::constants::{
  FLAG_COMMENTARY, FLAG_DEFAULT, FLAG_ENABLED, FLAG_FORCED, FLAG_HEARING_IMPAIRED, FLAG_LACING, FLAG_ORIGINAL,
  FLAG_TEXT_DESCRIPTIONS, FLAG_VISUAL_IMPAIRED,
};
use crate::details::{MatroskaTrackDetails, StoredValue};

/// What a flag can establish in a serialized entry (RFC 9559 sections 5.1.4.1.4 to 5.1.4.1.12).
pub(super) struct Flag<'track> {
  pub(super) identifier: u32,
  pub(super) octets: u64,
  pub(super) default: Option<u64>,
  pub(super) field: Option<&'track StoredValue<u64>>,
  pub(super) since: u8,
}

impl Flag<'_> {
  /// Bytes of a stored value. An optional flag can state zero with no data (RFC 8794 section 7.2).
  pub(super) fn bytes(&self) -> Option<u64> {
    let field = self.field.filter(|flag| flag.is_stored())?;
    let data = number(*field.value()).max(u64::from(self.default.is_some()));
    Some(element(self.octets, data))
  }
}

impl MatroskaTrackDetails {
  pub(super) fn flags(&self) -> impl Iterator<Item = Flag<'_>> {
    let optional = |identifier, field| (identifier, None, field, OPTIONAL_FLAG_VERSION);
    [
      (FLAG_ENABLED, Some(1), self.flag_enabled(), ENABLED_FLAG_VERSION),
      (FLAG_DEFAULT, Some(1), self.flag_default(), 1),
      (FLAG_FORCED, Some(0), self.flag_forced(), 1),
      (FLAG_LACING, Some(1), self.flag_lacing(), 1),
      optional(FLAG_HEARING_IMPAIRED, self.flag_hearing_impaired()),
      optional(FLAG_VISUAL_IMPAIRED, self.flag_visual_impaired()),
      optional(FLAG_TEXT_DESCRIPTIONS, self.flag_text_descriptions()),
      optional(FLAG_ORIGINAL, self.flag_original()),
      optional(FLAG_COMMENTARY, self.flag_commentary()),
    ]
    .into_iter()
    .map(|(identifier, default, field, since)| Flag {
      identifier,
      octets: number(u64::from(identifier)),
      default,
      field,
      since,
    })
  }

  /// A whole entry can lack a mandatory flag only if its length ruled out any integer.
  /// A noted flag can still be awaiting its body only where the walk stopped.
  pub(super) fn has_bad_flag(&self, whole: bool, unfinished: Option<u32>) -> bool {
    self.flags().any(|flag| {
      flag.field.map_or_else(
        || (whole && flag.default.is_some()) || (unfinished != Some(flag.identifier) && self.has_note(flag.identifier)),
        |field| *field.value() > 1,
      )
    })
  }
}
