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

//! One operating point of an AV1 sequence header (AV1 Bitstream & Decoding Process Specification, sections 5.5.1,
//! 5.5.5, 6.4.1 and 6.4.5).

use super::Av1OperatingPointValues;

/// One operating point of an AV1 sequence header: the layers that it decodes, its level and tier, its decoder model
/// and its initial display delay (AV1 Bitstream & Decoding Process Specification, sections 5.5.1 and 5.5.5). A field
/// that the header does not read is absent: a reduced still-picture header reads the level alone, and a cut leaves the
/// fields after it absent.
///
/// ```
/// use cc_media_probe::details::Av1Details;
///
/// fn first_level(details: &Av1Details) -> Option<u8> {
///     details.operating_points().first().and_then(|point| point.sequence_level_index())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Av1OperatingPoint {
  values: Av1OperatingPointValues,
}

impl Av1OperatingPoint {
  /// `operating_point_idc`: the temporal layers in bits 0 to 7 and the spatial layers in bits 8 to 11 that the
  /// operating point decodes, 0 where the sequence has no scalability information.
  #[must_use]
  pub fn operating_point_indicator(&self) -> Option<u16> {
    self.values.operating_point_indicator
  }

  /// `seq_level_idx`: 0 to 23 for levels 2.0 to 7.3, 24 to 30 reserved, and 31 for the maximum parameters (annex A.3).
  #[must_use]
  pub fn sequence_level_index(&self) -> Option<u8> {
    self.values.sequence_level_index
  }

  /// `seq_tier`, read for a level above 7: whether the operating point conforms to the High tier.
  #[must_use]
  pub fn sequence_tier(&self) -> Option<bool> {
    self.values.sequence_tier
  }

  /// `decoder_model_present_for_this_op`, read where the header states decoder model information.
  #[must_use]
  pub fn decoder_model_present(&self) -> Option<bool> {
    self.values.decoder_model_present
  }

  /// `decoder_buffer_delay`, in units of 1/90000 second (section 6.4.5).
  #[must_use]
  pub fn decoder_buffer_delay(&self) -> Option<u32> {
    self.values.decoder_buffer_delay
  }

  /// `encoder_buffer_delay`, in units of 1/90000 second (section 6.4.5).
  #[must_use]
  pub fn encoder_buffer_delay(&self) -> Option<u32> {
    self.values.encoder_buffer_delay
  }

  /// `low_delay_mode_flag`: whether the smoothing buffer runs in low-delay mode.
  #[must_use]
  pub fn low_delay_mode_flag(&self) -> Option<bool> {
    self.values.low_delay_mode_flag
  }

  /// `initial_display_delay_present_for_this_op`, read where the header states initial display delays.
  #[must_use]
  pub fn initial_display_delay_present(&self) -> Option<bool> {
    self.values.initial_display_delay_present
  }

  /// `initial_display_delay_minus_1`: the decoded frames, less 1, that the buffer holds before the first is shown.
  #[must_use]
  pub fn initial_display_delay_minus_one(&self) -> Option<u8> {
    self.values.initial_display_delay_minus_one
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: Av1OperatingPointValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> Av1OperatingPointValues {
    self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.8).
#[cfg(feature = "serde")]
impl serde::Serialize for Av1OperatingPoint {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Av1OperatingPoint {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    Av1OperatingPointValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Av1OperatingPoint {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The operating points of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<Av1OperatingPoint> {
  type Form = Vec<Av1OperatingPoint>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
