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

//! One target of a presentation's alternative information (ETSI TS 103 190-2 V1.3.1, annex E section E.12).

use super::Ac4TargetValues;

/// One target of a presentation's `alternative_info()`: the decoder compatibility level and the device category that
/// the alternative presentation is meant for (ETSI TS 103 190-2 V1.3.1, annex E section E.12). A field that the
/// target does not state is absent.
///
/// ```
/// use cc_media_probe::details::Ac4Details;
///
/// fn first_category(details: &Ac4Details) -> Option<u8> {
///     details.targets().first().and_then(|target| target.device_category())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ac4Target {
  values: Ac4TargetValues,
}

impl Ac4Target {
  /// `target_md_compat`, the target's decoder compatibility level.
  #[must_use]
  pub fn decoder_compatibility(&self) -> Option<u8> {
    self.values.decoder_compatibility
  }

  /// `target_device_category` (TS 103 190-2 section 6.3.3.1.7).
  #[must_use]
  pub fn device_category(&self) -> Option<u8> {
    self.values.device_category
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: Ac4TargetValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> &Ac4TargetValues {
    &self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.7).
#[cfg(feature = "serde")]
impl serde::Serialize for Ac4Target {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Ac4Target {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    Ac4TargetValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Ac4Target {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The targets of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<Ac4Target> {
  type Form = Vec<Ac4Target>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
