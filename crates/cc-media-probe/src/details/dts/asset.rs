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

//! One audio asset of a DTS extension substream: its size and its descriptor (ETSI TS 102 114 V1.6.1, sections 7.5.2
//! and 7.5.3).

use super::DtsAssetValues;

/// One audio asset of a DTS extension substream: its size in the header and the fields of its descriptor that
/// describe it (ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3, tables 7-2, 7-5 and 7-7). A field that the
/// descriptor does not state is absent, and a cut leaves the fields after it absent.
///
/// ```
/// use cc_media_probe::details::DtsDetails;
///
/// fn coding_components(details: &DtsDetails) -> Vec<u16> {
///     details.assets().iter().filter_map(|asset| asset.core_extension_mask()).collect()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DtsAsset {
  values: DtsAssetValues,
}

impl DtsAsset {
  /// `nuAssetFsize`, as stored: one less than the bytes of the asset's data in the frame.
  #[must_use]
  pub fn data_size_minus_one(&self) -> Option<u32> {
    self.values.data_size_minus_one
  }

  /// `nuAssetDescriptFsize`, as stored: one less than the bytes of the asset's descriptor.
  #[must_use]
  pub fn descriptor_size_minus_one(&self) -> Option<u16> {
    self.values.descriptor_size_minus_one
  }

  /// `nuAssetIndex`, the asset's unique index in its extension substream.
  #[must_use]
  pub fn index(&self) -> Option<u8> {
    self.values.index
  }

  /// `nuAssetTypeDescriptor`, the asset's type (table 7-8).
  #[must_use]
  pub fn type_descriptor(&self) -> Option<u8> {
    self.values.type_descriptor
  }

  /// `LanguageDescriptor`, three ISO 8859-1 characters of an ISO 639-2 code, the first in the high byte.
  #[must_use]
  pub fn language(&self) -> Option<u32> {
    self.values.language
  }

  /// `nuBitResolution`, as stored: one less than the source's PCM resolution in bits.
  #[must_use]
  pub fn bit_resolution_minus_one(&self) -> Option<u8> {
    self.values.bit_resolution_minus_one
  }

  /// `nuMaxSampleRate`, the code of the highest sample rate among the asset's channels (table 7-9).
  #[must_use]
  pub fn maximum_sample_rate(&self) -> Option<u8> {
    self.values.maximum_sample_rate
  }

  /// `nuTotalNumChs`, as stored: one less than the channels that might be decoded individually.
  #[must_use]
  pub fn channel_count_minus_one(&self) -> Option<u8> {
    self.values.channel_count_minus_one
  }

  /// `bOne2OneMapChannels2Speakers`: whether each channel feeds a loudspeaker.
  #[must_use]
  pub fn one_to_one(&self) -> Option<bool> {
    self.values.one_to_one
  }

  /// `bEmbeddedStereoFlag`, stated for more than two channels: whether a stereo downmix is embedded.
  #[must_use]
  pub fn embedded_stereo(&self) -> Option<bool> {
    self.values.embedded_stereo
  }

  /// `bEmbeddedSixChFlag`, stated for more than six channels: whether a 5.1 downmix is embedded.
  #[must_use]
  pub fn embedded_six_channels(&self) -> Option<bool> {
    self.values.embedded_six_channels
  }

  /// The code of `nuNumBits4SAMask`, present where `bSpkrMaskEnabled` is 1: the mask takes (code + 1) × 4 bits.
  #[must_use]
  pub fn speaker_mask_size_code(&self) -> Option<u8> {
    self.values.speaker_mask_size_code
  }

  /// `nuSpkrActivityMask`, the loudspeaker positions of the channels by bit (table 7-10).
  #[must_use]
  pub fn speaker_activity_mask(&self) -> Option<u16> {
    self.values.speaker_activity_mask
  }

  /// `nuRepresentationType`, stated where the channels do not feed loudspeakers (table 7-11).
  #[must_use]
  pub fn representation_type(&self) -> Option<u8> {
    self.values.representation_type
  }

  /// `nuCodingMode` (table 7-14).
  #[must_use]
  pub fn coding_mode(&self) -> Option<u8> {
    self.values.coding_mode
  }

  /// `nuCoreExtensionMask`, the coding components of a coding mode of 0 by bit (table 7-15).
  #[must_use]
  pub fn core_extension_mask(&self) -> Option<u16> {
    self.values.core_extension_mask
  }

  /// `nuDTSHDStreamID`, stated with a lossless component.
  #[must_use]
  pub fn stream_identifier(&self) -> Option<u8> {
    self.values.stream_identifier
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: DtsAssetValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> DtsAssetValues {
    self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.6).
#[cfg(feature = "serde")]
impl serde::Serialize for DtsAsset {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for DtsAsset {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    DtsAssetValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for DtsAsset {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The assets of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<DtsAsset> {
  type Form = Vec<DtsAsset>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
