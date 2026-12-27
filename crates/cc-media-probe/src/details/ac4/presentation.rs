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

//! One presentation of the AC-4 decoder specific information (ETSI TS 103 190-2 V1.3.1, annex E sections E.6, E.8,
//! E.10 and E.12; ETSI TS 103 190-1 V1.4.1, annex E section E.4a).

use super::Ac4PresentationValues;

/// One presentation of the AC-4 decoder specific information: its version, configuration and decoder compatibility,
/// its channels, and the fields that a decoder selects it by (ETSI TS 103 190-2 V1.3.1, annex E sections E.6, E.8 and
/// E.10 to E.12; ETSI TS 103 190-1 V1.4.1, annex E section E.4a). Its substream groups, substreams and targets are
/// records of their own in the details' lists. A field that the presentation does not state is absent, and a cut
/// leaves the fields after it absent.
///
/// ```
/// use cc_media_probe::details::Ac4Details;
///
/// fn first_compatibility(details: &Ac4Details) -> Option<u8> {
///     details.presentations().first().and_then(|presentation| presentation.decoder_compatibility())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ac4Presentation {
  values: Ac4PresentationValues,
}

impl Ac4Presentation {
  /// `presentation_version`: 0 for TS 103 190-1's syntax, 1 for TS 103 190-2's; a later version is skipped whole.
  #[must_use]
  pub fn version(&self) -> Option<u8> {
    self.values.version
  }

  /// `pres_bytes`, with `add_pres_bytes` where it is 255: the bytes of the presentation in `ac4_dsi_v1()`.
  #[must_use]
  pub fn size(&self) -> Option<u32> {
    self.values.size
  }

  /// `b_single_substream`, stated in TS 103 190-1's `ac4_dsi()`: whether the presentation holds one substream.
  #[must_use]
  pub fn single_substream(&self) -> Option<bool> {
    self.values.single_substream
  }

  /// `presentation_config` or `presentation_config_v1`: the number and types of its substreams or substream groups
  /// (TS 103 190-1 table 85; TS 103 190-2 table 53), 31 for a single one.
  #[must_use]
  pub fn configuration(&self) -> Option<u8> {
    self.values.configuration
  }

  /// `md_compat`, the decoder compatibility level that the presentation needs.
  #[must_use]
  pub fn decoder_compatibility(&self) -> Option<u8> {
    self.values.decoder_compatibility
  }

  /// `b_presentation_id`: whether `presentation_id` is stated.
  #[must_use]
  pub fn identifier_present(&self) -> Option<bool> {
    self.values.identifier_present
  }

  /// `presentation_id`, which matches the presentation in a frame's table of contents.
  #[must_use]
  pub fn identifier(&self) -> Option<u8> {
    self.values.identifier
  }

  /// `dsi_frame_rate_multiply_info` (TS 103 190-2 table E.12).
  #[must_use]
  pub fn frame_rate_multiplier(&self) -> Option<u8> {
    self.values.frame_rate_multiplier
  }

  /// `dsi_frame_rate_fraction_info` of a presentation of version 1 (TS 103 190-2 table E.13).
  #[must_use]
  pub fn frame_rate_fraction(&self) -> Option<u8> {
    self.values.frame_rate_fraction
  }

  /// `b_presentation_channel_coded`: whether the presentation is channel coded.
  #[must_use]
  pub fn channel_coded(&self) -> Option<bool> {
    self.values.channel_coded
  }

  /// `dsi_presentation_ch_mode`, the presentation's channel mode (TS 103 190-2 table A.28).
  #[must_use]
  pub fn channel_mode(&self) -> Option<u8> {
    self.values.channel_mode
  }

  /// `pres_b_4_back_channels_present`: whether four back channels rather than two hold signals.
  #[must_use]
  pub fn four_back_channels(&self) -> Option<bool> {
    self.values.four_back_channels
  }

  /// `pres_top_channel_pairs`: the pairs of the four top channels that hold signals.
  #[must_use]
  pub fn top_channel_pairs(&self) -> Option<u8> {
    self.values.top_channel_pairs
  }

  /// The presentation's channel groups by bit, group n at bit n (TS 103 190-2 table A.27):
  /// `presentation_v1_channel_groups`, or `presentation_v0_channel_groups` of a presentation of version 0.
  #[must_use]
  pub fn channel_groups(&self) -> Option<u32> {
    self.values.channel_groups
  }

  /// `b_presentation_core_differs`: whether the core decoding mode differs from the full one.
  #[must_use]
  pub fn core_differs(&self) -> Option<bool> {
    self.values.core_differs
  }

  /// `b_presentation_core_channel_coded`: whether the core decoding mode is channel coded.
  #[must_use]
  pub fn core_channel_coded(&self) -> Option<bool> {
    self.values.core_channel_coded
  }

  /// `dsi_presentation_channel_mode_core`, the channels of the core decoding mode (TS 103 190-2 table E.14).
  #[must_use]
  pub fn core_channel_mode(&self) -> Option<u8> {
    self.values.core_channel_mode
  }

  /// `b_presentation_filter`: whether `b_enable_presentation` is stated.
  #[must_use]
  pub fn filtered(&self) -> Option<bool> {
    self.values.filtered
  }

  /// `b_enable_presentation`: whether the presentation is enabled for playback; a decoder selects no disabled one.
  #[must_use]
  pub fn enabled(&self) -> Option<bool> {
    self.values.enabled
  }

  /// `b_multi_pid`: whether the presentation is split over more than one elementary stream.
  #[must_use]
  pub fn multiple_streams(&self) -> Option<bool> {
    self.values.multiple_streams
  }

  /// `b_hsf_ext` of a presentation of version 0 that holds more than one substream: whether spectral data for high
  /// sampling frequencies are available.
  #[must_use]
  pub fn high_sampling_frequency(&self) -> Option<bool> {
    self.values.high_sampling_frequency
  }

  /// `n_substream_groups_minus2`, as stored: two less than the substream groups of `presentation_config_v1` 5.
  #[must_use]
  pub fn substream_group_count_minus_two(&self) -> Option<u8> {
    self.values.substream_group_count_minus_two
  }

  /// `b_pre_virtualized`: whether the content was rendered for headphones.
  #[must_use]
  pub fn pre_virtualized(&self) -> Option<bool> {
    self.values.pre_virtualized
  }

  /// `b_presentation_bitrate_info`: whether the presentation states its bit rate.
  #[must_use]
  pub fn bit_rate_present(&self) -> Option<bool> {
    self.values.bit_rate_present
  }

  /// The presentation's `bit_rate_mode` (TS 103 190-2 table E.8).
  #[must_use]
  pub fn bit_rate_mode(&self) -> Option<u8> {
    self.values.bit_rate_mode
  }

  /// The presentation's `bit_rate`, in bits per second, 0 where unknown.
  #[must_use]
  pub fn bit_rate(&self) -> Option<u32> {
    self.values.bit_rate
  }

  /// The presentation's `bit_rate_precision`, in bits per second, 0xFFFFFFFF where unknown.
  #[must_use]
  pub fn bit_rate_precision(&self) -> Option<u32> {
    self.values.bit_rate_precision
  }

  /// `b_alternative`: whether the presentation states `alternative_info()`.
  #[must_use]
  pub fn alternative(&self) -> Option<bool> {
    self.values.alternative
  }

  /// `presentation_name` of `alternative_info()`, where its bytes are UTF-8.
  #[must_use]
  pub fn name(&self) -> Option<&str> {
    self.values.name.as_deref()
  }

  /// The bytes of `presentation_name`, where they are not UTF-8.
  #[must_use]
  pub fn undecoded_name(&self) -> Option<&[u8]> {
    self.values.undecoded_name.as_deref()
  }

  /// `n_targets`, the targets of `alternative_info()`.
  #[must_use]
  pub fn target_count(&self) -> Option<u8> {
    self.values.target_count
  }

  /// `de_indicator`: whether the presentation provides dialogue enhancement.
  #[must_use]
  pub fn dialogue_enhancement(&self) -> Option<bool> {
    self.values.dialogue_enhancement
  }

  /// `immersive_audio_indicator`: whether the presentation holds immersive audio, which informs alone.
  #[must_use]
  pub fn immersive(&self) -> Option<bool> {
    self.values.immersive
  }

  /// `b_extended_presentation_id`: whether `extended_presentation_id` is stated.
  #[must_use]
  pub fn extended_identifier_present(&self) -> Option<bool> {
    self.values.extended_identifier_present
  }

  /// `extended_presentation_id`, which overrides `presentation_id`.
  #[must_use]
  pub fn extended_identifier(&self) -> Option<u16> {
    self.values.extended_identifier
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: Ac4PresentationValues) -> Self {
    Self { values }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values(&self) -> &Ac4PresentationValues {
    &self.values
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.7).
#[cfg(feature = "serde")]
impl serde::Serialize for Ac4Presentation {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for Ac4Presentation {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    Ac4PresentationValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for Ac4Presentation {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The presentations of the details, in their own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for Vec<Ac4Presentation> {
  type Form = Vec<Ac4Presentation>;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
