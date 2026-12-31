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
//! The fields of one substream of an E-AC-3 stream, which the parser fills by value and the public record
//! `EnhancedAc3Substream` holds: a syncframe's header, read in the order of the access unit, or an independent
//! substream of the E-AC-3 specific box (ETSI TS 102 366, annex E sections E.1.2.2 and E.1.3.1, annex F section
//! F.6). The record of the report model is neither copied nor made by default (`api.md` section 3.3), as the review
//! of revision 181 asked, so these values are private to the crate.

use crate::form_record::form_record;

form_record! {
  /// The fields of one substream, from its syncframe's header or from the E-AC-3 specific box. A field that its source
  /// does not hold is absent, and a cut leaves the fields after it absent.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct EnhancedAc3SubstreamValues {
    /// The stream type, `strmtyp`, of an E-AC-3 syncframe (section E.1.3.1.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) stream_type: Option<u8>,
    /// The substream identification, `substreamid`, of an E-AC-3 syncframe (section E.1.3.1.2), an identity, which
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
    pub(crate) substream_identifier: Option<u8>,
    /// One less than the syncframe's size in 16-bit words, `frmsiz`, of an E-AC-3 syncframe (section E.1.3.1.3).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_size: Option<u16>,
    /// The frame size code, `frmsizecod`, of an AC-3 syncframe that serves as independent substream 0 (section
    /// 4.4.1.4).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) frame_size_code: Option<u8>,
    /// The sample rate code, `fscod` (sections 4.4.1.3, E.1.3.1.4 and F.6.2.4).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sample_rate_code: Option<u8>,
    /// The code of the number of audio blocks, `numblkscod`, of an E-AC-3 syncframe (section E.1.3.1.5).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) block_count_code: Option<u8>,
    /// The audio coding mode, `acmod` (sections 4.4.2.3 and F.6.2.9).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) audio_coding_mode: Option<u8>,
    /// Whether the low frequency effects channel is on, `lfeon` (sections 4.4.2.7 and F.6.2.10).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) low_frequency_effects: Option<bool>,
    /// The bit stream identification, `bsid` (sections 4.4.2.1, E.1.3.1.6 and F.6.2.5).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_stream_identification: Option<u8>,
    /// The dialogue normalization, `dialnorm`, of a syncframe (sections 4.4.2.8 and E.1.2.2).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) dialogue_normalization: Option<u8>,
    /// The dialogue normalization of the second channel in the 1+1 mode, `dialnorm2`, of a syncframe.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) second_dialogue_normalization: Option<u8>,
    /// The custom channel map, `chanmap`, of a dependent substream whose `chanmape` is set (section E.1.3.1.8).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_map: Option<u16>,
    /// The bit stream mode, `bsmod`, from a syncframe's informational metadata or the E-AC-3 specific box
    /// (sections 4.4.2.2 and F.6.2.8).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_stream_mode: Option<u8>,
    /// Whether the substream carries an associated service, `asvc`, of the E-AC-3 specific box (section F.6.2.7).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) associated_service: Option<bool>,
    /// The `num_dep_sub` of the E-AC-3 specific box, as stored (section F.6.2.12).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) dependent_substreams: Option<u8>,
    /// The channel locations beyond 5.1, `chan_loc`, of the E-AC-3 specific box (section F.6.2.13, table F.6.1).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) channel_locations: Option<u16>,
    /// The reserved bit before `asvc` in the E-AC-3 specific box, which must be 0 (section F.6.2.6).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) first_reserved: Option<u8>,
    /// The three reserved bits before `num_dep_sub` in the E-AC-3 specific box, which must be 0 (section F.6.2.11).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) second_reserved: Option<u8>,
  }
  check = EnhancedAc3SubstreamValues::check_form;
}

impl EnhancedAc3SubstreamValues {
  /// A `bsid` above 16 names a layout this reader does not know (ETSI TS 102 366 E.1.3.1 and F.6.2.5).
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn newer(&self) -> bool {
    self
      .bit_stream_identification
      .is_some_and(|bsid| u32::from(bsid) > crate::utilities::ac3::constants::LARGEST_ENHANCED_BSID)
  }

  /// Whether the record follows the rules of its own members, alone as inside its details (`json-output.md` sections
  /// 2 and 8.4): each field fits the width of its syntax element, and they make a syncframe's header or an entry of the
  /// box, in order.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if super::alone::holds(self) {
      Ok(())
    } else {
      Err(super::constants::RECORD_MESSAGE)
    }
  }
}
