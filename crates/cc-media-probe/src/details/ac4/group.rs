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

//! One substream group of a presentation of version 1 (ETSI TS 103 190-2 V1.3.1, annex E section E.11).

use super::Ac4SubstreamGroupValues;

/// One substream group of a presentation of version 1: whether its substreams are stored in the track and channel
/// coded, how many it has, and its content classifier and language (ETSI TS 103 190-2 V1.3.1, annex E section E.11).
/// Its substreams are records of their own in the details' list. A field that the group does not state is absent,
/// and a cut leaves the fields after it absent.
///
/// ```
/// use cc_media_probe::details::Ac4Details;
///
/// fn first_language(details: &Ac4Details) -> Option<&str> {
///     details.substream_groups().first().and_then(|group| group.language_tag())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ac4SubstreamGroup {
  values: Ac4SubstreamGroupValues,
}

impl Ac4SubstreamGroup {
  /// `b_substreams_present`: whether the group's substreams are stored in the track.
  #[must_use]
  pub fn substreams_present(&self) -> Option<bool> {
    self.values.substreams_present
  }

  /// `b_hsf_ext`: whether spectral data for high sampling frequencies are available.
  #[must_use]
  pub fn high_sampling_frequency(&self) -> Option<bool> {
    self.values.high_sampling_frequency
  }

  /// `b_channel_coded`: whether the group's substreams are channel coded rather than objects.
  #[must_use]
  pub fn channel_coded(&self) -> Option<bool> {
    self.values.channel_coded
  }

  /// `n_substreams`, the group's substreams.
  #[must_use]
  pub fn substream_count(&self) -> Option<u8> {
    self.values.substream_count
  }

  /// `content_classifier` (TS 103 190-1 section 4.3.3.8.1).
  #[must_use]
  pub fn content_classifier(&self) -> Option<u8> {
    self.values.content_classifier
  }

  /// `language_tag_bytes`, a BCP 47 language tag, where its bytes are UTF-8.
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
  pub(crate) fn new(values: Ac4SubstreamGroupValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> &Ac4SubstreamGroupValues {
    &self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.7).
#[cfg(feature = "serde")]
impl serde::Serialize for Ac4SubstreamGroup {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Ac4SubstreamGroup {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    Ac4SubstreamGroupValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Ac4SubstreamGroup {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The substream groups of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<Ac4SubstreamGroup> {
  type Form = Vec<Ac4SubstreamGroup>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
