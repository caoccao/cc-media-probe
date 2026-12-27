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

//! One audio presentation of a DTS extension substream (ETSI TS 102 114 V1.6.1, section 7.5.2).

use super::DtsPresentationValues;

/// One audio presentation of a DTS extension substream: the substreams and assets that it activates, and where its
/// backward-compatible core is (ETSI TS 102 114 V1.6.1, section 7.5.2, table 7-2). A field that the header does not
/// state is absent, and a cut leaves the fields after it absent.
///
/// ```
/// use cc_media_probe::details::DtsDetails;
///
/// fn first_masks(details: &DtsDetails) -> Option<u32> {
///     details.presentations().first().and_then(|presentation| presentation.active_asset_masks())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DtsPresentation {
  values: DtsPresentationValues,
}

impl DtsPresentation {
  /// `nuActiveExSSMask`: the extension substreams whose assets the presentation activates, by bit.
  #[must_use]
  pub fn active_substream_mask(&self) -> Option<u8> {
    self.values.active_substream_mask
  }

  /// The `nuActiveAssetMask` of each extension substream from 0 to `nExtSSIndex`, substream n's in bits 8n to
  /// 8n + 7, 0 for a substream that `nuActiveExSSMask` leaves inactive.
  #[must_use]
  pub fn active_asset_masks(&self) -> Option<u32> {
    self.values.active_asset_masks
  }

  /// `bBcCorePresent`: whether the presentation has a backward-compatible core.
  #[must_use]
  pub fn backward_compatible_core(&self) -> Option<bool> {
    self.values.backward_compatible_core
  }

  /// `nuBcCoreExtSSIndex`: the extension substream that holds the backward-compatible core.
  #[must_use]
  pub fn core_substream_index(&self) -> Option<u8> {
    self.values.core_substream_index
  }

  /// `nuBcCoreAssetIndex`: the asset that holds the backward-compatible core.
  #[must_use]
  pub fn core_asset_index(&self) -> Option<u8> {
    self.values.core_asset_index
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: DtsPresentationValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> DtsPresentationValues {
    self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.6).
#[cfg(feature = "serde")]
impl serde::Serialize for DtsPresentation {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for DtsPresentation {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    DtsPresentationValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for DtsPresentation {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The presentations of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<DtsPresentation> {
  type Form = Vec<DtsPresentation>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
