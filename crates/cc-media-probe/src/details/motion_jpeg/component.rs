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

//! One component specification of a JPEG frame header (ITU-T T.81, section B.2.2).

use super::MotionJpegComponentValues;

/// One component specification of a JPEG frame header: the component's identifier, its sampling factors and the
/// quantization table that its samples take (ITU-T T.81, section B.2.2). Its four fields are read together.
///
/// ```
/// use cc_media_probe::details::MotionJpegDetails;
///
/// fn first_factors(details: &MotionJpegDetails) -> Option<(u8, u8)> {
///     let component = details.components().first()?;
///     component.horizontal_sampling_factor().zip(component.vertical_sampling_factor())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MotionJpegComponent {
  values: MotionJpegComponentValues,
}

impl MotionJpegComponent {
  /// `Ci`: the component's identifier, which the scan headers name.
  #[must_use]
  pub fn identifier(&self) -> Option<u8> {
    self.values.identifier
  }

  /// `Hi`: the component's horizontal sampling factor, 1 to 4.
  #[must_use]
  pub fn horizontal_sampling_factor(&self) -> Option<u8> {
    self.values.horizontal_sampling_factor
  }

  /// `Vi`: the component's vertical sampling factor, 1 to 4.
  #[must_use]
  pub fn vertical_sampling_factor(&self) -> Option<u8> {
    self.values.vertical_sampling_factor
  }

  /// `Tqi`: the quantization table destination that the component's samples take.
  #[must_use]
  pub fn quantization_table_selector(&self) -> Option<u8> {
    self.values.quantization_table_selector
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: MotionJpegComponentValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> MotionJpegComponentValues {
    self.values.clone()
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.10).
#[cfg(feature = "serde")]
impl serde::Serialize for MotionJpegComponent {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for MotionJpegComponent {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    MotionJpegComponentValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for MotionJpegComponent {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The components of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<MotionJpegComponent> {
  type Form = Vec<MotionJpegComponent>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
