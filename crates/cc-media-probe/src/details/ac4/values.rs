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

//! The fields of one presentation, substream group, substream and alternative target of the AC-4 decoder specific
//! information, which the parser fills and the public records `Ac4Presentation`, `Ac4SubstreamGroup`, `Ac4Substream`
//! and `Ac4Target` hold (ETSI TS 103 190-2 V1.3.1, annex E sections E.6, E.8, E.10 to E.12; ETSI TS 103 190-1 V1.4.1,
//! annex E sections E.4a and E.4b). The records of the report model are neither copied nor made by default (`api.md`
//! section 3.3), so these values are private to the crate.

use crate::form_record::form_record;

form_record! {
  /// The fields of one presentation (TS 103 190-2 sections E.6 and E.10.1; TS 103 190-1 section E.4a.1). A field that
  /// the presentation does not state is absent, and a cut leaves the fields after it absent.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct Ac4PresentationValues {
    /// `presentation_version`: 0 for TS 103 190-1's syntax, 1 for TS 103 190-2's, a later version skipped whole.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) version: Option<u8>,
    /// `pres_bytes`, with `add_pres_bytes` where it is 255: the presentation's bytes in `ac4_dsi_v1()`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) size: Option<u32>,
    /// `b_single_substream`, stated in `ac4_dsi_version` 0: whether the presentation holds one substream.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) single_substream: Option<bool>,
    /// `presentation_config` or `presentation_config_v1`: the number and types of the substreams or substream groups.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) configuration: Option<u8>,
    /// `md_compat`, the decoder compatibility level.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoder_compatibility: Option<u8>,
    /// `b_presentation_id`: whether `presentation_id` follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) identifier_present: Option<bool>,
    /// `presentation_id`, an identifier, which the form writes as a decimal string (R24).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) identifier: Option<u8>,
    /// `dsi_frame_rate_multiply_info` (TS 103 190-2 table E.12).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_rate_multiplier: Option<u8>,
    /// `dsi_frame_rate_fraction_info`, of a presentation of version 1 (TS 103 190-2 table E.13).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_rate_fraction: Option<u8>,
    /// `b_presentation_channel_coded`: whether the presentation is channel coded.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_coded: Option<bool>,
    /// `dsi_presentation_ch_mode`, the presentation's channel mode (TS 103 190-2 table A.28).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_mode: Option<u8>,
    /// `pres_b_4_back_channels_present`: whether four back channels rather than two hold signals.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) four_back_channels: Option<bool>,
    /// `pres_top_channel_pairs`, the pairs of the four top channels that hold signals.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) top_channel_pairs: Option<u8>,
    /// `presentation_v1_channel_groups`, or `presentation_v0_channel_groups` in `ac4_dsi_v1()`: the channel groups of
    /// the presentation by bit, group n at bit n (TS 103 190-2 table A.27).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_groups: Option<u32>,
    /// `b_presentation_core_differs`: whether the presentation's core decoding mode differs from its full one.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) core_differs: Option<bool>,
    /// `b_presentation_core_channel_coded`: whether the core decoding mode is channel coded.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) core_channel_coded: Option<bool>,
    /// `dsi_presentation_channel_mode_core`, the core decoding mode's channels (TS 103 190-2 table E.14).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) core_channel_mode: Option<u8>,
    /// `b_presentation_filter`: whether `b_enable_presentation` follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) filtered: Option<bool>,
    /// `b_enable_presentation`: whether the presentation is enabled for playback.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) enabled: Option<bool>,
    /// `b_multi_pid`: whether the presentation is split over more than one elementary stream.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) multiple_streams: Option<bool>,
    /// `b_hsf_ext` of a presentation of version 0 that holds more than one substream: whether spectral data for high
    /// sampling frequencies are available.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) high_sampling_frequency: Option<bool>,
    /// `n_substream_groups_minus2`, as stored: two less than the substream groups of `presentation_config_v1` 5.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) substream_group_count_minus_two: Option<u8>,
    /// `b_pre_virtualized`: whether the content was rendered for headphones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) pre_virtualized: Option<bool>,
    /// `b_presentation_bitrate_info`: whether the presentation states its bit rate.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_rate_present: Option<bool>,
    /// The presentation's `bit_rate_mode` (TS 103 190-2 table E.8).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_rate_mode: Option<u8>,
    /// The presentation's `bit_rate`, in bits per second, 0 where unknown.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_rate: Option<u32>,
    /// The presentation's `bit_rate_precision`, in bits per second, 0xFFFFFFFF where unknown.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_rate_precision: Option<u32>,
    /// `b_alternative`: whether `alternative_info()` follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) alternative: Option<bool>,
    /// `presentation_name`, where its bytes are UTF-8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) name: Option<String>,
    /// The bytes of `presentation_name`, where they are not UTF-8 (`json-output.md` section 5.3).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_bytes",
        deserialize_with = "crate::form::read_optional_bytes"
      )
    )]
    pub(crate) undecoded_name: Option<Vec<u8>>,
    /// `n_targets`, the alternative's targets.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) target_count: Option<u8>,
    /// `de_indicator`: whether the presentation provides dialogue enhancement.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) dialogue_enhancement: Option<bool>,
    /// `immersive_audio_indicator`: whether the presentation holds immersive audio, which is informative alone.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) immersive: Option<bool>,
    /// `b_extended_presentation_id`: whether `extended_presentation_id` follows.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) extended_identifier_present: Option<bool>,
    /// `extended_presentation_id`, which overrides `presentation_id`, an identifier.
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) extended_identifier: Option<u16>,
  }
  check = Ac4PresentationValues::check_form;
}

form_record! {
  /// The fields of one substream group of a presentation of version 1 (TS 103 190-2 section E.11.1). A field that the
  /// group does not state is absent, and a cut leaves the fields after it absent.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct Ac4SubstreamGroupValues {
    /// `b_substreams_present`: whether the group's substreams are stored in the track.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) substreams_present: Option<bool>,
    /// `b_hsf_ext`: whether spectral data for high sampling frequencies are available.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) high_sampling_frequency: Option<bool>,
    /// `b_channel_coded`: whether the group's substreams are channel coded.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_coded: Option<bool>,
    /// `n_substreams`, the group's substreams.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) substream_count: Option<u8>,
    /// `content_classifier` (TS 103 190-1 section 4.3.3.8.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) content_classifier: Option<u8>,
    /// `language_tag_bytes`, a BCP 47 language tag, where its bytes are UTF-8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) language_tag: Option<String>,
    /// The bytes of `language_tag_bytes`, where they are not UTF-8 (`json-output.md` section 5.3).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_bytes",
        deserialize_with = "crate::form::read_optional_bytes"
      )
    )]
    pub(crate) undecoded_language_tag: Option<Vec<u8>>,
  }
  check = Ac4SubstreamGroupValues::check_form;
}

form_record! {
  /// The fields of one substream: of a substream group of a presentation of version 1 (TS 103 190-2 section E.11.1),
  /// or `ac4_substream_dsi()` of a presentation of version 0 (TS 103 190-1 section E.4b.1). A field that the substream
  /// does not state is absent, and a cut leaves the fields after it absent.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct Ac4SubstreamValues {
    /// `channel_mode` of a presentation of version 0, its `ch_mode` (TS 103 190-1 table 88).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_mode: Option<u8>,
    /// `dsi_sf_multiplier`, the multiplier of a 48 kHz base sampling frequency (TS 103 190-1 table E.5d).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sampling_frequency_multiplier: Option<u8>,
    /// `dsi_substream_channel_groups` of a channel-coded group: the substream's channel groups by bit, group n at bit
    /// n (TS 103 190-2 table A.27).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_groups: Option<u32>,
    /// `b_ajoc` of a group of objects: whether the substream is coded with A-JOC.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) advanced_joint_object_coding: Option<bool>,
    /// `b_substream_contains_bed_objects`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bed_objects: Option<bool>,
    /// `b_substream_contains_dynamic_objects`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) dynamic_objects: Option<bool>,
    /// `b_substream_contains_ISF_objects`: whether intermediate spatial format objects are contained.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) intermediate_spatial_format_objects: Option<bool>,
    /// `content_classifier` of a substream of a presentation of version 0 (TS 103 190-1 section 4.3.3.8.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) content_classifier: Option<u8>,
    /// `language_tag_bytes` of a substream of a presentation of version 0, where its bytes are UTF-8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) language_tag: Option<String>,
    /// The bytes of `language_tag_bytes`, where they are not UTF-8 (`json-output.md` section 5.3).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_bytes",
        deserialize_with = "crate::form::read_optional_bytes"
      )
    )]
    pub(crate) undecoded_language_tag: Option<Vec<u8>>,
  }
  check = Ac4SubstreamValues::check_form;
}

form_record! {
  /// The fields of one target of a presentation's `alternative_info()` (TS 103 190-2 section E.12.1).
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct Ac4TargetValues {
    /// `target_md_compat`, the target's decoder compatibility level.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoder_compatibility: Option<u8>,
    /// `target_device_category`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) device_category: Option<u8>,
  }
  check = Ac4TargetValues::check_form;
}

impl Ac4PresentationValues {
  /// Whether each field fits its syntax element, in the record alone as inside its details (`json-output.md` sections 2
  /// and 8.7).
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::presentation_fits(self);
    fits.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
  }
}

impl Ac4SubstreamGroupValues {
  /// Whether each field fits its syntax element, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::group_fits(self);
    fits.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
  }
}

impl Ac4SubstreamValues {
  /// Whether each field fits its syntax element, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::substream_fits(self);
    fits.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
  }
}

impl Ac4TargetValues {
  /// Whether each field fits its syntax element, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::target_fits(self);
    fits.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
  }
}
