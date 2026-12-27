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

//! The fields of an `HEVCDecoderConfigurationRecord` (the committed description of ISO/IEC 14496-15, section 3), which
//! the parser fills by value and the public record `H265ConfigurationRecordDetails` holds.

use crate::form_record::form_record;

form_record! {
  /// The fields of a configuration record, in their order, without its arrays, which the details list. A cut leaves the
  /// fields after it absent; a record of a version other than 1 keeps its version alone where its reader stopped at it,
  /// and a newer reader's the fields that it read.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265ConfigurationRecordValues {
    /// `configurationVersion`: 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) configuration_version: Option<u8>,
    /// `general_profile_space`: the context of `general_profile_idc`, 0 in this version of the specification.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_space: Option<u8>,
    /// `general_tier_flag`: the High tier where set, the Main tier otherwise.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) tier_flag: Option<bool>,
    /// `general_profile_idc`: the profile.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_indication: Option<u8>,
    /// `general_profile_compatibility_flag[ j ]`: the profiles that the sequence conforms to, the flag of profile 0 the
    /// highest of the 32 bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) profile_compatibility_flags: Option<u32>,
    /// `general_progressive_source_flag`: the 48 bits after the compatibility flags: from the highest,
    /// `general_progressive_source_flag`, `general_interlaced_source_flag`, `general_non_packed_constraint_flag` and
    /// `general_frame_only_constraint_flag`, then the 44 bits whose meaning the profile gives.
    /// The form writes them as a decimal string, as it does every integer that a detail stores at 64 bits
    /// (`json-output.md` section 5.5).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) constraint_indicator_flags: Option<u64>,
    /// `general_level_idc`: 30 times the level.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) level_indication: Option<u8>,
    /// `reserved`: four bits, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_minimum_spatial_segmentation: Option<u8>,
    /// `min_spatial_segmentation_idc`: the bound on the largest spatial segment of a picture: unless the value is 0,
    /// which states no bound, no slice, or no tile, holds more than 4 ÷ (the value + 4) of the picture's luma samples,
    /// or the picture's size keeps the like bound for wavefronts.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) minimum_spatial_segmentation_indication: Option<u16>,
    /// `reserved`: six bits, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_parallelism_type: Option<u8>,
    /// `parallelismType`: the kind of parallel decoding that the stream suits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) parallelism_type: Option<u8>,
    /// `reserved`: six bits, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_chroma_format: Option<u8>,
    /// `chromaFormat`: `chroma_format_idc`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) chroma_format: Option<u8>,
    /// `reserved`: five bits, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_bit_depth_luma: Option<u8>,
    /// `bitDepthLumaMinus8`: the bit depth of the luma samples, less 8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_luma_minus_eight: Option<u8>,
    /// `reserved`: five bits, all ones.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) reserved_before_bit_depth_chroma: Option<u8>,
    /// `bitDepthChromaMinus8`: the bit depth of the chroma samples, less 8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_depth_chroma_minus_eight: Option<u8>,
    /// `avgFrameRate`: the average frame rate, whose unit the committed description does not state.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) average_frame_rate: Option<u16>,
    /// `constantFrameRate`: whether the stream has a constant frame rate, whose values the committed description does
    /// not state.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) constant_frame_rate: Option<u8>,
    /// `numTemporalLayers`: the temporal sub-layers of the stream.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_temporal_layers: Option<u8>,
    /// `temporalIdNested`: `sps_temporal_id_nesting_flag` of every sequence parameter set.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) temporal_identifier_nested: Option<bool>,
    /// `lengthSizeMinusOne`: the bytes, less 1, of the length before each NAL unit of a sample: 0, 1 or 3.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) length_size_minus_one: Option<u8>,
    /// `numOfArrays`: the arrays of NAL units that follow.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) number_of_arrays: Option<u8>,
  }
  check = super::super::validation::check_configuration;
}
