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

//! The fields of one audio presentation and of one audio asset of a DTS extension substream, which the parser fills
//! by value and the public records `DtsPresentation` and `DtsAsset` hold (ETSI TS 102 114 V1.6.1, sections 7.5.2 and
//! 7.5.3). The records of the report model are neither copied nor made by default (`api.md` section 3.3), so these
//! values are private to the crate.

use crate::form_record::form_record;

form_record! {
  /// The fields of one audio presentation of an extension substream (section 7.5.2, table 7-2). A field that the
  /// header does not state is absent, and a cut leaves the fields after it absent.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct DtsPresentationValues {
    /// `nuActiveExSSMask`: the extension substreams whose assets the presentation activates, by bit.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) active_substream_mask: Option<u8>,
    /// The `nuActiveAssetMask` of each extension substream from 0 to `nExtSSIndex`, substream n's in bits 8n to
    /// 8n + 7, 0 for a substream that `nuActiveExSSMask` leaves inactive.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) active_asset_masks: Option<u32>,
    /// `bBcCorePresent`: whether the presentation has a backward-compatible core.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) backward_compatible_core: Option<bool>,
    /// `nuBcCoreExtSSIndex`: the extension substream that holds the backward-compatible core, an identifier, which
    /// the form writes as a decimal string (R24).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) core_substream_index: Option<u8>,
    /// `nuBcCoreAssetIndex`: the asset that holds the backward-compatible core, an identifier.
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) core_asset_index: Option<u8>,
  }
  check = DtsPresentationValues::check_form;
}

form_record! {
  /// The fields of one audio asset of an extension substream: its size in the header and its descriptor (sections
  /// 7.5.2 and 7.5.3, tables 7-2, 7-5 and 7-7). A field that the descriptor does not state is absent, and a cut
  /// leaves the fields after it absent.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct DtsAssetValues {
    /// `nuAssetFsize`, as stored: one less than the bytes of the asset's data in the frame.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) data_size_minus_one: Option<u32>,
    /// `nuAssetDescriptFsize`, as stored: one less than the bytes of the asset's descriptor.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) descriptor_size_minus_one: Option<u16>,
    /// `nuAssetIndex`, the asset's unique index, an identifier, which the form writes as a decimal string (R24).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) index: Option<u8>,
    /// `nuAssetTypeDescriptor`, the asset's type (table 7-8).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) type_descriptor: Option<u8>,
    /// `LanguageDescriptor`, three ISO 8859-1 characters of an ISO 639-2 code, the first in the high byte, an
    /// identifier.
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) language: Option<u32>,
    /// `nuBitResolution`, as stored: one less than the source's PCM resolution in bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_resolution_minus_one: Option<u8>,
    /// `nuMaxSampleRate`, the code of the highest sample rate among the asset's channels (table 7-9).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_sample_rate: Option<u8>,
    /// `nuTotalNumChs`, as stored: one less than the channels that might be decoded individually.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_count_minus_one: Option<u8>,
    /// `bOne2OneMapChannels2Speakers`: whether each channel feeds a loudspeaker.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) one_to_one: Option<bool>,
    /// `bEmbeddedStereoFlag`, stated for more than two channels: whether a stereo downmix is embedded.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) embedded_stereo: Option<bool>,
    /// `bEmbeddedSixChFlag`, stated for more than six channels: whether a 5.1 downmix is embedded.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) embedded_six_channels: Option<bool>,
    /// The code of `nuNumBits4SAMask`, present where `bSpkrMaskEnabled` is 1: the mask takes (code + 1) × 4 bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) speaker_mask_size_code: Option<u8>,
    /// `nuSpkrActivityMask`, the loudspeaker positions of the channels by bit (table 7-10).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) speaker_activity_mask: Option<u16>,
    /// `nuRepresentationType`, stated where the channels do not feed loudspeakers (table 7-11).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) representation_type: Option<u8>,
    /// `nuCodingMode` (table 7-14).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coding_mode: Option<u8>,
    /// `nuCoreExtensionMask`, the coding components of a coding mode of 0 by bit (table 7-15).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) core_extension_mask: Option<u16>,
    /// `nuDTSHDStreamID`, stated with a lossless component, an identifier.
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) stream_identifier: Option<u8>,
  }
  check = DtsAssetValues::check_form;
}

impl DtsPresentationValues {
  /// Whether the record follows the rules of its own members, alone as inside its details (`json-output.md`
  /// sections 2 and 8.6): each field fits its syntax element, and they come in order.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    super::alone::form(super::alone::presentation_holds(self))
  }
}

impl DtsAssetValues {
  /// Whether the record follows the rules of its own members, alone as inside its details (`json-output.md`
  /// sections 2 and 8.6): each field fits its syntax element, and they come in order.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    super::alone::form(super::alone::asset_holds(self))
  }
}
