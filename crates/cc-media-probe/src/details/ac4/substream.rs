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

//! One substream: of a substream group of a presentation of version 1, or of a presentation of version 0 (ETSI TS
//! 103 190-2 V1.3.1, annex E section E.11; ETSI TS 103 190-1 V1.4.1, annex E section E.4b).

use super::Ac4SubstreamValues;

/// One substream: of a substream group of a presentation of version 1, with its sampling frequency multiplier and its
/// channel groups or the objects that it holds, or `ac4_substream_dsi()` of a presentation of version 0, with its
/// channel mode, content classifier and language (ETSI TS 103 190-2 V1.3.1, annex E section E.11; ETSI TS 103 190-1
/// V1.4.1, annex E section E.4b). A field that the substream does not state is absent, and a cut leaves the fields
/// after it absent.
///
/// ```
/// use cc_media_probe::details::Ac4Details;
///
/// fn first_multiplier(details: &Ac4Details) -> Option<u8> {
///     details.substreams().first().and_then(|substream| substream.sampling_frequency_multiplier())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ac4Substream {
  values: Ac4SubstreamValues,
}

impl Ac4Substream {
  /// `channel_mode` of a substream of a presentation of version 0, its `ch_mode` (TS 103 190-1 table 88).
  #[must_use]
  pub fn channel_mode(&self) -> Option<u8> {
    self.values.channel_mode
  }

  /// `dsi_sf_multiplier`: 0 for the base sampling frequency, 1 and 2 for 96 and 192 kHz from a 48 kHz base (TS 103
  /// 190-1 table E.5d).
  #[must_use]
  pub fn sampling_frequency_multiplier(&self) -> Option<u8> {
    self.values.sampling_frequency_multiplier
  }

  /// `dsi_substream_channel_groups` of a substream of a channel-coded group: its channel groups by bit, group n at
  /// bit n (TS 103 190-2 table A.27).
  #[must_use]
  pub fn channel_groups(&self) -> Option<u32> {
    self.values.channel_groups
  }

  /// `b_ajoc` of a substream of a group of objects: whether it is coded with A-JOC.
  #[must_use]
  pub fn advanced_joint_object_coding(&self) -> Option<bool> {
    self.values.advanced_joint_object_coding
  }

  /// `b_substream_contains_bed_objects`: whether the substream holds bed objects.
  #[must_use]
  pub fn bed_objects(&self) -> Option<bool> {
    self.values.bed_objects
  }

  /// `b_substream_contains_dynamic_objects`: whether the substream holds dynamic objects.
  #[must_use]
  pub fn dynamic_objects(&self) -> Option<bool> {
    self.values.dynamic_objects
  }

  /// `b_substream_contains_ISF_objects`: whether the substream holds intermediate spatial format objects.
  #[must_use]
  pub fn intermediate_spatial_format_objects(&self) -> Option<bool> {
    self.values.intermediate_spatial_format_objects
  }

  /// `content_classifier` of a substream of a presentation of version 0 (TS 103 190-1 section 4.3.3.8.1).
  #[must_use]
  pub fn content_classifier(&self) -> Option<u8> {
    self.values.content_classifier
  }

  /// `language_tag_bytes` of a substream of a presentation of version 0, a BCP 47 language tag, where its bytes are
  /// UTF-8.
  #[must_use]
  pub fn language_tag(&self) -> Option<&str> {
    self.values.language_tag.as_deref()
  }

  /// The bytes of `language_tag_bytes`, where they are not UTF-8.
  #[must_use]
  pub fn undecoded_language_tag(&self) -> Option<&[u8]> {
    self.values.undecoded_language_tag.as_deref()
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: Ac4SubstreamValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> &Ac4SubstreamValues {
    &self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.7).
#[cfg(feature = "serde")]
impl serde::Serialize for Ac4Substream {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Ac4Substream {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    Ac4SubstreamValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Ac4Substream {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The substreams of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<Ac4Substream> {
  type Form = Vec<Ac4Substream>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
