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

//! `VpCodecConfigurationDetails`, the fields of the VP codec configuration box `vpcC`, which the details of VP8 and of
//! VP9 hold (`webm-vp-codec-isobmff`, "VP Codec Configuration Box"; the maintainer's choice at plan Phase 4, task 6).

use super::VpCodecConfigurationValues;

/// The fields of a VP codec configuration box `vpcC`: the version and flags of its full box, then its
/// `VPCodecConfigurationRecord` (VP Codec ISO Media File Format Binding v1.0, "VP Codec Configuration Box"). Each field
/// is kept as stored; one that the box does not reach is absent, and a box of a version other than 1 keeps its version
/// alone. `Vp8Details::configuration` and `Vp9Details::configuration` give it.
///
/// ```
/// use cc_media_probe::details::{CodecDetails, VpCodecConfigurationDetails};
///
/// fn configuration(details: &CodecDetails) -> Option<&VpCodecConfigurationDetails> {
///     match details {
///         CodecDetails::Vp8(header) => header.configuration(),
///         CodecDetails::Vp9(header) => header.configuration(),
///         _ => None,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VpCodecConfigurationDetails {
  values: VpCodecConfigurationValues,
}

impl VpCodecConfigurationDetails {
  /// The full box's `version`: 1, which the binding defines, or another kept alone.
  #[must_use]
  pub fn version(&self) -> Option<u8> {
    self.values.version
  }

  /// The full box's 24 bits of `flags`, which the binding sets to 0.
  #[must_use]
  pub fn flags(&self) -> Option<u32> {
    self.values.flags
  }

  /// `profile`, the VP codec profile: 0 to 3 for VP9, and 0 alone for VP8.
  #[must_use]
  pub fn profile(&self) -> Option<u8> {
    self.values.profile
  }

  /// `level`, ten times the VP codec level, such as 41 for level 4.1, or 0 where it is undefined.
  #[must_use]
  pub fn level(&self) -> Option<u8> {
    self.values.level
  }

  /// `bitDepth`, the bits of the luma and chroma components: 8, 10 or 12.
  #[must_use]
  pub fn bit_depth(&self) -> Option<u8> {
    self.values.bit_depth
  }

  /// `chromaSubsampling`: 0 for 4:2:0 with vertical chroma, 1 for 4:2:0 colocated with luma, 2 for 4:2:2 and 3 for
  /// 4:4:4; 4 to 7 are reserved.
  #[must_use]
  pub fn chroma_subsampling(&self) -> Option<u8> {
    self.values.chroma_subsampling
  }

  /// `videoFullRangeFlag`: whether the samples take the full range rather than the legal one.
  #[must_use]
  pub fn video_full_range_flag(&self) -> Option<bool> {
    self.values.video_full_range_flag
  }

  /// `colourPrimaries`, an ITU-T H.273 code point.
  #[must_use]
  pub fn color_primaries(&self) -> Option<u8> {
    self.values.color_primaries
  }

  /// `transferCharacteristics`, an ITU-T H.273 code point.
  #[must_use]
  pub fn transfer_characteristics(&self) -> Option<u8> {
    self.values.transfer_characteristics
  }

  /// `matrixCoefficients`, an ITU-T H.273 code point.
  #[must_use]
  pub fn matrix_coefficients(&self) -> Option<u8> {
    self.values.matrix_coefficients
  }

  /// `codecInitializationDataSize`, which the binding sets to 0 for VP8 and VP9; the data that it counts are not kept.
  #[must_use]
  pub fn initialization_data_size(&self) -> Option<u16> {
    self.values.initialization_data_size
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: VpCodecConfigurationValues) -> Self {
    Self { values }
  }

  /// The fields of `record`, where a box was read, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values_of(record: Option<&Self>) -> Option<&VpCodecConfigurationValues> {
    record.map(|record| &record.values)
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.8).
#[cfg(feature = "serde")]
impl serde::Serialize for VpCodecConfigurationDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for VpCodecConfigurationDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    VpCodecConfigurationValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for VpCodecConfigurationDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The record of the details, in its own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for VpCodecConfigurationDetails {
  type Form = VpCodecConfigurationDetails;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}

#[cfg(all(feature = "serde", cc_media_probe_repository))]
impl VpCodecConfigurationDetails {
  /// Only a supported vpcC layout can supply evidence against a normalized field.
  pub(crate) fn understood(&self) -> bool {
    self.version() == Some(super::constants::SUPPORTED_VERSION)
  }
}
