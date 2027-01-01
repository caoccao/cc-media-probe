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
