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

//! `TrackEntry` flags and their meaning for a stream (RFC 9559 sections 5.1.4.1.4 to 5.1.4.1.12 and 18.1 to 18.7;
//! WebM Container Guidelines, `FlagForced`).

use super::MatroskaTrackDetails;
use crate::details::StoredValue;
use crate::model::{Disposition, StreamKind};

pub(super) fn normalized(flag: Option<&StoredValue<u64>>) -> Option<bool> {
  match *flag?.value() {
    0 => Some(false),
    1 => Some(true),
    _ => None,
  }
}

impl MatroskaTrackDetails {
  /// `FlagEnabled`: whether the track is usable. Defaults to 1, including in version 1.
  #[must_use]
  pub fn flag_enabled(&self) -> Option<&StoredValue<u64>> {
    self.flag_enabled.as_ref()
  }

  /// `FlagDefault`: eligibility for automatic selection. Defaults to 1.
  #[must_use]
  pub fn flag_default(&self) -> Option<&StoredValue<u64>> {
    self.flag_default.as_ref()
  }

  /// `FlagForced`, including on track kinds where it has no selection meaning. Defaults to 0.
  #[must_use]
  pub fn flag_forced(&self) -> Option<&StoredValue<u64>> {
    self.flag_forced.as_ref()
  }

  /// `FlagHearingImpaired`: suitability for users with hearing impairments.
  #[must_use]
  pub fn flag_hearing_impaired(&self) -> Option<&StoredValue<u64>> {
    self.flag_hearing_impaired.as_ref()
  }

  /// `FlagVisualImpaired`: suitability for users with visual impairments.
  #[must_use]
  pub fn flag_visual_impaired(&self) -> Option<&StoredValue<u64>> {
    self.flag_visual_impaired.as_ref()
  }

  /// `FlagTextDescriptions`: whether the track contains textual descriptions of video.
  #[must_use]
  pub fn flag_text_descriptions(&self) -> Option<&StoredValue<u64>> {
    self.flag_text_descriptions.as_ref()
  }

  /// `FlagOriginal`: whether the track is in the original language.
  #[must_use]
  pub fn flag_original(&self) -> Option<&StoredValue<u64>> {
    self.flag_original.as_ref()
  }

  /// `FlagCommentary`: whether the track contains commentary.
  #[must_use]
  pub fn flag_commentary(&self) -> Option<&StoredValue<u64>> {
    self.flag_commentary.as_ref()
  }

  /// `FlagLacing`: whether blocks may use lacing. Defaults to 1. Not a playback disposition.
  #[must_use]
  pub fn flag_lacing(&self) -> Option<&StoredValue<u64>> {
    self.flag_lacing.as_ref()
  }

  pub(crate) fn disposition(&self, kind: &StreamKind, web: bool) -> Disposition {
    let selectable = matches!(kind, StreamKind::Audio | StreamKind::Video | StreamKind::Subtitle);
    let forced = self
      .flag_forced()
      .filter(|flag| *kind == StreamKind::Subtitle || (web && selectable && flag.is_stored()));
    Disposition {
      enabled: normalized(self.flag_enabled()),
      default: normalized(self.flag_default().filter(|_| selectable)),
      forced: normalized(forced),
      hearing_impaired: normalized(self.flag_hearing_impaired()),
      visually_impaired: normalized(self.flag_visual_impaired()),
      text_descriptions: normalized(self.flag_text_descriptions()),
      original_language: normalized(self.flag_original()),
      commentary: normalized(self.flag_commentary()),
    }
  }
}

/// What a flag can establish in a serialized entry (RFC 9559 sections 5.1.4.1.4 to 5.1.4.1.12).
#[cfg(feature = "serde")]
pub(super) struct Flag<'track> {
  pub(super) identifier: u32,
  pub(super) octets: u64,
  pub(super) default: Option<u64>,
  pub(super) field: Option<&'track StoredValue<u64>>,
  pub(super) since: u8,
}

#[cfg(feature = "serde")]
impl Flag<'_> {
  /// Bytes of a stored value. An optional flag can state zero with no data (RFC 8794 section 7.2).
  pub(super) fn bytes(&self) -> Option<u64> {
    let field = self.field.filter(|flag| flag.is_stored())?;
    let data = super::content::number(*field.value()).max(u64::from(self.default.is_some()));
    Some(super::content::element(self.octets, data))
  }
}

#[cfg(feature = "serde")]
impl MatroskaTrackDetails {
  pub(super) fn flags(&self) -> impl Iterator<Item = Flag<'_>> {
    use crate::constants::{ENABLED_FLAG_VERSION, OPTIONAL_FLAG_VERSION};
    use crate::containers::matroska::schema::constants::{
      FLAG_COMMENTARY, FLAG_DEFAULT, FLAG_ENABLED, FLAG_FORCED, FLAG_HEARING_IMPAIRED, FLAG_LACING, FLAG_ORIGINAL,
      FLAG_TEXT_DESCRIPTIONS, FLAG_VISUAL_IMPAIRED,
    };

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
      octets: super::content::number(u64::from(identifier)),
      default,
      field,
      since,
    })
  }

  pub(super) fn has_valid_defaults(&self) -> bool {
    self.flags().all(|flag| {
      flag
        .field
        .is_none_or(|field| field.is_stored() || Some(*field.value()) == flag.default)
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
