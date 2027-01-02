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

//! The fields of one operating point of an AV1 sequence header and of the AV1 codec configuration record, which the
//! parser fills by value and the public records `Av1OperatingPoint` and `Av1CodecConfigurationDetails` hold (AV1
//! Bitstream & Decoding Process Specification, sections 5.5.1 and 5.5.5; `aom-av1-isobmff` 2.3). The records of the
//! report model are neither copied nor made by default (`api.md` section 3.3), so these values are private to the
//! crate.

use crate::form_record::form_record;

form_record! {
  /// The fields of one operating point of a sequence header (section 5.5.1), in their order. A field that the header
  /// does not read is absent: a reduced still-picture header reads `seq_level_idx` alone, and a cut leaves the fields
  /// after it absent.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct Av1OperatingPointValues {
    /// `operating_point_idc`: the temporal layers in bits 0 to 7 and the spatial layers in bits 8 to 11 that the
    /// operating point decodes, 0 where the sequence has no scalability information.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) operating_point_indicator: Option<u16>,
    /// `seq_level_idx`, the level: 0 to 23 for levels 2.0 to 7.3, 24 to 30 reserved, 31 for the maximum parameters.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_level_index: Option<u8>,
    /// `seq_tier`, read for a level above 7: whether the operating point conforms to the High tier.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_tier: Option<bool>,
    /// `decoder_model_present_for_this_op`, read where the header states decoder model information.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoder_model_present: Option<bool>,
    /// `decoder_buffer_delay` of `operating_parameters_info()`, in units of 1/90000 second (section 6.4.5).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoder_buffer_delay: Option<u32>,
    /// `encoder_buffer_delay`, in units of 1/90000 second.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) encoder_buffer_delay: Option<u32>,
    /// `low_delay_mode_flag`: whether the smoothing buffer runs in low-delay mode.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) low_delay_mode_flag: Option<bool>,
    /// `initial_display_delay_present_for_this_op`, read where the header states initial display delays.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initial_display_delay_present: Option<bool>,
    /// `initial_display_delay_minus_1`: the decoded frames, less 1, in the buffer before the first is shown.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initial_display_delay_minus_one: Option<u8>,
  }
  check = Av1OperatingPointValues::check_form;
}

form_record! {
  /// The fields of an `AV1CodecConfigurationRecord` before its `configOBUs` (`aom-av1-isobmff` 2.3.3), in their
  /// order. A cut leaves the fields after it absent, and a record of a version other than 1 keeps its marker and its
  /// version alone.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct Av1CodecConfigurationValues {
    /// `marker`, which the binding sets to 1, so that the record's first byte is no OBU header.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) marker: Option<bool>,
    /// `version`, seven bits: 1, which the binding defines, or another kept with the marker alone.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) version: Option<u8>,
    /// `seq_profile`, three bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_profile: Option<u8>,
    /// `seq_level_idx_0`, five bits: the first operating point's level.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_level_index: Option<u8>,
    /// `seq_tier_0`: the first operating point's tier.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_tier: Option<bool>,
    /// `high_bitdepth`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) high_bit_depth: Option<bool>,
    /// `twelve_bit`, 0 where the sequence header reads none.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) twelve_bit: Option<bool>,
    /// `monochrome`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) monochrome: Option<bool>,
    /// `chroma_subsampling_x`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_subsampling_x: Option<bool>,
    /// `chroma_subsampling_y`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_subsampling_y: Option<bool>,
    /// `chroma_sample_position`, two bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_sample_position: Option<u8>,
    /// The three `reserved` bits after `chroma_sample_position`, which the binding sets to 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved: Option<u8>,
    /// `initial_presentation_delay_present`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initial_presentation_delay_present: Option<bool>,
    /// `initial_presentation_delay_minus_one`, four bits: the samples, less 1, decoded before the first is presented.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initial_presentation_delay_minus_one: Option<u8>,
    /// The four `reserved` bits in place of the delay, which the binding sets to 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) presentation_delay_reserved: Option<u8>,
  }
  check = Av1CodecConfigurationValues::check_form;
}

impl Av1OperatingPointValues {
  /// Whether each field fits its syntax element, in the record alone as inside its details (`json-output.md` sections 2
  /// and 8.9).
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::operating_point_fits(self);
    fits.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
  }
}

impl Av1CodecConfigurationValues {
  /// Whether each field fits its syntax element, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::configuration_fits(self);
    fits.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
  }
}
