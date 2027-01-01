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

//! `Av1CodecConfigurationDetails`, the fields of the AV1 codec configuration record, which the details of AV1 hold
//! (`aom-av1-isobmff` 2.3; the maintainer's choices at plan Phase 4, task 6).

use super::Av1CodecConfigurationValues;

/// The fields of an `AV1CodecConfigurationRecord` before its `configOBUs`, the body of an ISO sample entry's `av1C` box
/// and Matroska's `V_AV1` private data (AV1 Codec ISO Media File Format Binding v1.3.0, section 2.3). Each field is
/// kept as stored; one that the record does not reach is absent, and a record of a version other than 1 keeps its
/// marker and its version alone. The sequence header of its `configOBUs` gives the fields of `Av1Details`, beside
/// which `Av1Details::configuration` gives this record.
///
/// ```
/// use cc_media_probe::details::{Av1CodecConfigurationDetails, CodecDetails};
///
/// fn configuration(details: &CodecDetails) -> Option<&Av1CodecConfigurationDetails> {
///     match details {
///         CodecDetails::Av1(header) => header.configuration(),
///         _ => None,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Av1CodecConfigurationDetails {
  values: Av1CodecConfigurationValues,
}

impl Av1CodecConfigurationDetails {
  /// `marker`, which the binding sets to 1 so that the record's first byte is no OBU header.
  #[must_use]
  pub fn marker(&self) -> Option<bool> {
    self.values.marker
  }

  /// `version`: 1, which the binding defines, or another kept with the marker alone.
  #[must_use]
  pub fn version(&self) -> Option<u8> {
    self.values.version
  }

  /// `seq_profile`, which the binding sets to its sequence header's.
  #[must_use]
  pub fn sequence_profile(&self) -> Option<u8> {
    self.values.sequence_profile
  }

  /// `seq_level_idx_0`: the first operating point's level.
  #[must_use]
  pub fn sequence_level_index(&self) -> Option<u8> {
    self.values.sequence_level_index
  }

  /// `seq_tier_0`: the first operating point's tier.
  #[must_use]
  pub fn sequence_tier(&self) -> Option<bool> {
    self.values.sequence_tier
  }

  /// `high_bitdepth`.
  #[must_use]
  pub fn high_bit_depth(&self) -> Option<bool> {
    self.values.high_bit_depth
  }

  /// `twelve_bit`, 0 where the sequence header reads none.
  #[must_use]
  pub fn twelve_bit(&self) -> Option<bool> {
    self.values.twelve_bit
  }

  /// `monochrome`.
  #[must_use]
  pub fn monochrome(&self) -> Option<bool> {
    self.values.monochrome
  }

  /// `chroma_subsampling_x`.
  #[must_use]
  pub fn chroma_subsampling_x(&self) -> Option<bool> {
    self.values.chroma_subsampling_x
  }

  /// `chroma_subsampling_y`.
  #[must_use]
  pub fn chroma_subsampling_y(&self) -> Option<bool> {
    self.values.chroma_subsampling_y
  }

  /// `chroma_sample_position`: 0 unknown, 1 vertical, 2 colocated, 3 reserved (AV1 specification, section 6.4.2).
  #[must_use]
  pub fn chroma_sample_position(&self) -> Option<u8> {
    self.values.chroma_sample_position
  }

  /// The three `reserved` bits after `chroma_sample_position`, which the binding sets to 0.
  #[must_use]
  pub fn reserved(&self) -> Option<u8> {
    self.values.reserved
  }

  /// `initial_presentation_delay_present`.
  #[must_use]
  pub fn initial_presentation_delay_present(&self) -> Option<bool> {
    self.values.initial_presentation_delay_present
  }

  /// `initial_presentation_delay_minus_one`: the samples, less 1, decoded before the first is presented.
  #[must_use]
  pub fn initial_presentation_delay_minus_one(&self) -> Option<u8> {
    self.values.initial_presentation_delay_minus_one
  }

  /// The four `reserved` bits in place of the presentation delay, which the binding sets to 0.
  #[must_use]
  pub fn presentation_delay_reserved(&self) -> Option<u8> {
    self.values.presentation_delay_reserved
  }

  /// The version and profile of the record keep their meaning even if a later sequence header is cut.
  #[cfg(all(feature = "serde", cc_media_probe_repository))]
  pub(in crate::details) fn understood(&self) -> bool {
    super::validation::configuration_shape(&self.values).understood()
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: Av1CodecConfigurationValues) -> Self {
    Self { values }
  }

  /// The fields of `record`, where one was read, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values_of(record: Option<&Self>) -> Option<&Av1CodecConfigurationValues> {
    record.map(|record| &record.values)
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.8).
#[cfg(feature = "serde")]
impl serde::Serialize for Av1CodecConfigurationDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Av1CodecConfigurationDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    Av1CodecConfigurationValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Av1CodecConfigurationDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The record of the details, in its own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Av1CodecConfigurationDetails {
  type Form = Av1CodecConfigurationDetails;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
