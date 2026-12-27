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

//! `H265ConfigurationRecordDetails`, the fields of an `HEVCDecoderConfigurationRecord`, and
//! `H265ConfigurationArrayDetails`, the header of one of its arrays (the committed description of ISO/IEC 14496-15,
//! section 3).

use super::{H265ConfigurationArrayValues, H265ConfigurationRecordValues};
use crate::details::parameter_sets::{stored_accessors, stored_record};

stored_record! {
  /// The fields of an `HEVCDecoderConfigurationRecord`, the body of an ISO sample entry's `hvcC` box, Matroska's
  /// `V_MPEGH/ISO/HEVC` private data and an FLV sequence header (the committed description of ISO/IEC 14496-15, section
  /// 3), without its arrays, which `H265Details` lists beside their parameter sets. Each field is kept as stored; one
  /// that the record does not reach is absent, and a record of a version other than 1, at which this version's reader
  /// stops, keeps its version alone. No public source says how its fields relate to those of the parameter sets, so a
  /// set that states others is no conflict.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, H265ConfigurationRecordDetails};
  ///
  /// fn record(details: &CodecDetails) -> Option<&H265ConfigurationRecordDetails> {
  ///     match details {
  ///         CodecDetails::H265(header) => header.configuration_record(),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  H265ConfigurationRecordDetails holds H265ConfigurationRecordValues;
}

impl H265ConfigurationRecordDetails {
  stored_accessors! {
    fields;
    /// `configurationVersion`: 1.
    configuration_version: u8,
    /// `general_profile_space`: the context of `general_profile_idc`, 0 in this version of the specification.
    profile_space: u8,
    /// `general_tier_flag`: the High tier where set, the Main tier otherwise; at level 8.5, which has no
    /// tier, decoders ignore it.
    tier_flag: bool,
    /// `general_profile_idc`: the profile.
    profile_indication: u8,
    /// `general_profile_compatibility_flag[ j ]`: the profiles that the sequence conforms to, the flag of profile 0 the
    /// highest of the 32 bits.
    profile_compatibility_flags: u32,
    /// `general_progressive_source_flag`: the 48 bits after the compatibility flags: from the highest,
    /// `general_progressive_source_flag`, `general_interlaced_source_flag`, `general_non_packed_constraint_flag` and
    /// `general_frame_only_constraint_flag`, then the 44 bits whose meaning the profile gives.
    constraint_indicator_flags: u64,
    /// `general_level_idc`: 30 times the level.
    level_indication: u8,
    /// `reserved`: four bits, all ones.
    reserved_before_minimum_spatial_segmentation: u8,
    /// `min_spatial_segmentation_idc`: the bound on the largest spatial segment of a picture: unless the value is 0,
    /// which states no bound, no slice, or no tile, holds more than 4 ÷ (the value + 4) of the picture's luma samples,
    /// or the picture's size keeps the like bound for wavefronts.
    minimum_spatial_segmentation_indication: u16,
    /// `reserved`: six bits, all ones.
    reserved_before_parallelism_type: u8,
    /// `parallelismType`: the kind of parallel decoding that the stream suits.
    parallelism_type: u8,
    /// `reserved`: six bits, all ones.
    reserved_before_chroma_format: u8,
    /// `chromaFormat`: `chroma_format_idc`.
    chroma_format: u8,
    /// `reserved`: five bits, all ones.
    reserved_before_bit_depth_luma: u8,
    /// `bitDepthLumaMinus8`: the bit depth of the luma samples, less 8.
    bit_depth_luma_minus_eight: u8,
    /// `reserved`: five bits, all ones.
    reserved_before_bit_depth_chroma: u8,
    /// `bitDepthChromaMinus8`: the bit depth of the chroma samples, less 8.
    bit_depth_chroma_minus_eight: u8,
    /// `avgFrameRate`: the average frame rate, whose unit the committed description does not state.
    average_frame_rate: u16,
    /// `constantFrameRate`: whether the stream has a constant frame rate, whose values the committed description does
    /// not state.
    constant_frame_rate: u8,
    /// `numTemporalLayers`: the temporal sub-layers of the stream.
    number_of_temporal_layers: u8,
    /// `temporalIdNested`: `sps_temporal_id_nesting_flag` of every sequence parameter set.
    temporal_identifier_nested: bool,
    /// `lengthSizeMinusOne`: the bytes, less 1, of the length before each NAL unit of a sample: 0, 1 or 3.
    length_size_minus_one: u8,
    /// `numOfArrays`: the arrays of NAL units that follow.
    number_of_arrays: u8,
  }

  /// The fields of `record`, where one was read, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields_of(record: Option<&Self>) -> Option<&H265ConfigurationRecordValues> {
    record.map(|record| &record.fields)
  }
}

stored_record! {
  /// The header of one array of NAL units of an `HEVCDecoderConfigurationRecord` (the committed description of ISO/IEC
  /// 14496-15, section 3).
  ///
  /// ```
  /// use cc_media_probe::details::H265Details;
  ///
  /// fn units(details: &H265Details) -> u32 {
  ///     details.configuration_arrays().iter().map(|array| u32::from(array.number_of_units())).sum()
  /// }
  /// ```
  H265ConfigurationArrayDetails holds H265ConfigurationArrayValues;
}

impl H265ConfigurationArrayDetails {
  /// `array_completeness`, whose meaning the committed description does not state.
  #[must_use]
  pub fn array_completeness(&self) -> bool {
    self.fields.array_completeness
  }

  /// The reserved bit after `array_completeness`, which the record sets to 0.
  #[must_use]
  pub fn reserved_zero_bit(&self) -> bool {
    self.fields.reserved_zero_bit
  }

  /// `NAL_unit_type`: the type of each NAL unit of the array (ITU-T H.265, Table 7-1).
  #[must_use]
  pub fn network_abstraction_layer_unit_type(&self) -> u8 {
    self.fields.network_abstraction_layer_unit_type
  }

  /// `numNalus`: the NAL units of the array.
  #[must_use]
  pub fn number_of_units(&self) -> u16 {
    self.fields.number_of_units
  }
}
