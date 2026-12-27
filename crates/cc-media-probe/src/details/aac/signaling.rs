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

//! ISO/IEC 14496-3 description sections 2 and 4 and RFC 6416 section 7.4.1.
//! Common decisions for the binary parser, the mapper and the strict JSON reader.

use super::AacValues;
use super::constants::CHANNELS;
use crate::details::audio_specific_configuration::constants::{
  LONG_TERM_PREDICTION, LOW_COMPLEXITY, MAIN, REPLICATION, STEREO,
};

impl AacValues {
  pub(crate) fn channels(&self) -> Option<u8> {
    CHANNELS
      .get(usize::from(self.channel_configuration?.checked_sub(1)?))
      .copied()
  }

  pub(crate) fn hierarchical(&self) -> bool {
    matches!(self.audio_object_type, Some(REPLICATION | STEREO))
  }

  pub(crate) fn core(&self) -> Option<u8> {
    if self.hierarchical() {
      self.core_audio_object_type
    } else {
      self
        .audio_object_type
        .or_else(|| self.profile_object_type?.checked_add(1))
    }
  }

  pub(crate) fn general(&self) -> bool {
    matches!(self.core(), Some(MAIN..=LONG_TERM_PREDICTION))
  }

  pub(crate) fn implicit(&self) -> bool {
    self.core() == Some(LOW_COMPLEXITY)
      && (self.spectral_band_replication.is_none()
        || (self.spectral_band_replication == Some(true)
          && self.parametric_stereo.is_none()
          && matches!(self.channels(), None | Some(1))))
  }

  pub(crate) fn partial(&self) -> bool {
    !self.general()
      || self.implicit()
      || self.channel_configuration == Some(0)
      || self.extension_flag_3 == Some(true)
      || self
        .extension_audio_object_type
        .is_some_and(|object| object != REPLICATION)
  }
}
