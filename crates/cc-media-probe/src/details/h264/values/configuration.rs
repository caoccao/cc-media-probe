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

//! The fields of an `AVCDecoderConfigurationRecord` (the committed description of ISO/IEC 14496-15, section 2), which
//! the parser fills by value and the public record `H264ConfigurationRecordDetails` holds.

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// The fields of a configuration record, in their order, without its parameter sets, which the details keep in their
  /// own lists. A cut leaves the fields after it absent; a record of a version other than 1 keeps its version alone
  /// where its reader stopped at it, and a newer reader's the fields that it read.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H264ConfigurationRecordValues {
    /// `configurationVersion`, 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) configuration_version: Option<u8>,
    /// `AVCProfileIndication`: the profile "for the configuration".
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_indication: Option<u8>,
    /// `profile_compatibility`: the byte of the constraint set flags and the reserved bits (RFC 6381 section 3.3).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_compatibility: Option<u8>,
    /// `AVCLevelIndication`: the level "for the configuration".
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level_indication: Option<u8>,
    /// The six reserved bits before `lengthSizeMinusOne`, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_length_size: Option<u8>,
    /// `lengthSizeMinusOne`: the bytes, less 1, of the length before each NAL unit of a sample: 0, 1 or 3.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) length_size_minus_one: Option<u8>,
    /// The three reserved bits before `numOfSequenceParameterSets`, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_sequence_parameter_set_count: Option<u8>,
    /// `numOfSequenceParameterSets`, five bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_sequence_parameter_sets: Option<u8>,
    /// `numOfPictureParameterSets`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_picture_parameter_sets: Option<u8>,
    /// The six reserved bits of the High-profile extension before `chroma_format`, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_chroma_format: Option<u8>,
    /// `chroma_format`, two bits: `chroma_format_idc`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_format: Option<u8>,
    /// The five reserved bits before `bit_depth_luma_minus8`, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_bit_depth_luma: Option<u8>,
    /// `bit_depth_luma_minus8`, three bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_luma_minus_eight: Option<u8>,
    /// The five reserved bits before `bit_depth_chroma_minus8`, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_bit_depth_chroma: Option<u8>,
    /// `bit_depth_chroma_minus8`, three bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_chroma_minus_eight: Option<u8>,
    /// `numOfSequenceParameterSetExt`: the sequence parameter set extension NAL units after it, which are passed over.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_sequence_parameter_set_extensions: Option<u8>,
    /// The bytes after the record, passed over unread: a legacy Matroska `mvcC` block, an extension after another
    /// profile, or trailing bytes (the maintainer's choice at plan Phase 4, task 8).
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) unread_bytes: Option<Decimal<u64>>,
  }
  check = super::super::validation::check_configuration;
}
