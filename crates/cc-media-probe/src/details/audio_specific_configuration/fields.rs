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

//! ISO/IEC 14496-3 description section 2. A cut retains the completed fields.

#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The common MPEG-4 audio configuration of an unknown object type.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, AudioSpecificConfigurationDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&AudioSpecificConfigurationDetails> {
  ///     match details {
  ///         CodecDetails::AudioSpecificConfiguration(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  AudioSpecificConfigurationDetails, AudioSpecificConfigurationValues {
    /// The decoded `audioObjectType`, including the escape extension.
    audio_object_type: u8 => DecimalIdentifier,
    /// The four-bit sampling frequency index.
    sampling_frequency_index: u8,
    /// The explicit 24-bit frequency in hertz when the index is 15.
    sampling_frequency: u32,
    /// The channel configuration code. Zero refers to a program configuration element.
    channel_configuration: u8,
  }
  fits = AudioSpecificConfigurationDetails::fits;
}

#[cfg(feature = "serde")]
impl AudioSpecificConfigurationDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl AudioSpecificConfigurationDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}
