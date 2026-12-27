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
//! One substream of an E-AC-3 stream: a syncframe's header, read in the order of the access unit, or an independent
//! substream of the E-AC-3 specific box (ETSI TS 102 366, annex E sections E.1.2.2 and E.1.3.1, annex F section F.6).

use super::EnhancedAc3SubstreamValues;

/// One substream of an E-AC-3 stream, from its syncframe's header or from the E-AC-3 specific box `dec3` (ETSI
/// TS 102 366, annex E section E.1.2.2, annex F section F.6). A field that its source does not hold is absent, and a
/// cut leaves the fields after it absent.
///
/// ```
/// use cc_media_probe::details::EnhancedAc3Details;
///
/// fn channel_maps(details: &EnhancedAc3Details) -> Vec<u16> {
///     details
///         .substreams()
///         .iter()
///         .filter_map(|substream| substream.channel_map())
///         .collect()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EnhancedAc3Substream {
  values: EnhancedAc3SubstreamValues,
}

impl EnhancedAc3Substream {
  /// The stream type, `strmtyp`, of an E-AC-3 syncframe (section E.1.3.1.1).
  #[must_use]
  pub fn stream_type(&self) -> Option<u8> {
    self.values.stream_type
  }

  /// The substream identification, `substreamid`, of an E-AC-3 syncframe (section E.1.3.1.2), which the form writes as
  /// a decimal string.
  #[must_use]
  pub fn substream_identifier(&self) -> Option<u8> {
    self.values.substream_identifier
  }

  /// One less than the syncframe's size in 16-bit words, `frmsiz`, of an E-AC-3 syncframe (section E.1.3.1.3).
  #[must_use]
  pub fn frame_size(&self) -> Option<u16> {
    self.values.frame_size
  }

  /// The frame size code, `frmsizecod`, of an AC-3 syncframe that serves as independent substream 0 (section 4.4.1.4).
  #[must_use]
  pub fn frame_size_code(&self) -> Option<u8> {
    self.values.frame_size_code
  }

  /// The sample rate code, `fscod` (sections 4.4.1.3, E.1.3.1.4 and F.6.2.4).
  #[must_use]
  pub fn sample_rate_code(&self) -> Option<u8> {
    self.values.sample_rate_code
  }

  /// The code of the number of audio blocks, `numblkscod`, of an E-AC-3 syncframe (section E.1.3.1.5).
  #[must_use]
  pub fn block_count_code(&self) -> Option<u8> {
    self.values.block_count_code
  }

  /// The audio coding mode, `acmod` (sections 4.4.2.3 and F.6.2.9).
  #[must_use]
  pub fn audio_coding_mode(&self) -> Option<u8> {
    self.values.audio_coding_mode
  }

  /// Whether the low frequency effects channel is on, `lfeon` (sections 4.4.2.7 and F.6.2.10).
  #[must_use]
  pub fn low_frequency_effects(&self) -> Option<bool> {
    self.values.low_frequency_effects
  }

  /// The bit stream identification, `bsid` (sections 4.4.2.1, E.1.3.1.6 and F.6.2.5).
  #[must_use]
  pub fn bit_stream_identification(&self) -> Option<u8> {
    self.values.bit_stream_identification
  }

  /// The dialogue normalization, `dialnorm`, of a syncframe (sections 4.4.2.8 and E.1.2.2).
  #[must_use]
  pub fn dialogue_normalization(&self) -> Option<u8> {
    self.values.dialogue_normalization
  }

  /// The dialogue normalization of the second channel in the 1+1 mode, `dialnorm2`, of a syncframe.
  #[must_use]
  pub fn second_dialogue_normalization(&self) -> Option<u8> {
    self.values.second_dialogue_normalization
  }

  /// The custom channel map, `chanmap`, of a dependent substream whose `chanmape` is set (section E.1.3.1.8).
  #[must_use]
  pub fn channel_map(&self) -> Option<u16> {
    self.values.channel_map
  }

  /// The bit stream mode, `bsmod`, from a syncframe's informational metadata or the E-AC-3 specific box (sections
  /// 4.4.2.2 and F.6.2.8).
  #[must_use]
  pub fn bit_stream_mode(&self) -> Option<u8> {
    self.values.bit_stream_mode
  }

  /// Whether the substream carries an associated service, `asvc`, of the E-AC-3 specific box (section F.6.2.7).
  #[must_use]
  pub fn associated_service(&self) -> Option<bool> {
    self.values.associated_service
  }

  /// The `num_dep_sub` of the E-AC-3 specific box, as stored (section F.6.2.12).
  #[must_use]
  pub fn dependent_substreams(&self) -> Option<u8> {
    self.values.dependent_substreams
  }

  /// The channel locations beyond 5.1, `chan_loc`, of the E-AC-3 specific box (section F.6.2.13, table F.6.1).
  #[must_use]
  pub fn channel_locations(&self) -> Option<u16> {
    self.values.channel_locations
  }

  /// The reserved bit before `asvc` in the E-AC-3 specific box, as stored, which must be 0 (section F.6.2.6).
  #[must_use]
  pub fn first_reserved(&self) -> Option<u8> {
    self.values.first_reserved
  }

  /// The three reserved bits before `num_dep_sub` in the E-AC-3 specific box, as stored, which must be 0 (section
  /// F.6.2.11).
  #[must_use]
  pub fn second_reserved(&self) -> Option<u8> {
    self.values.second_reserved
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: EnhancedAc3SubstreamValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> EnhancedAc3SubstreamValues {
    self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.4).
#[cfg(feature = "serde")]
impl serde::Serialize for EnhancedAc3Substream {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for EnhancedAc3Substream {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    EnhancedAc3SubstreamValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for EnhancedAc3Substream {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The substreams of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<EnhancedAc3Substream> {
  type Form = Vec<EnhancedAc3Substream>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
