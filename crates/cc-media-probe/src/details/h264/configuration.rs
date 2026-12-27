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

//! `H264ConfigurationRecordDetails`, the fields of an `AVCDecoderConfigurationRecord`, which the details of H.264 hold
//! (the committed description of ISO/IEC 14496-15, section 2).

use super::H264ConfigurationRecordValues;
use crate::details::parameter_sets::stored_accessors;

/// The fields of an `AVCDecoderConfigurationRecord`, the body of an ISO sample entry's `avcC` box, Matroska's
/// `V_MPEG4/ISO/AVC` private data and an FLV sequence header (the committed description of ISO/IEC 14496-15, section
/// 2), without its parameter sets, which `H264Details` lists beside the stream's own. Each field is kept as stored; one
/// that the record does not reach is absent, and a record of a version other than 1, at which this version's reader
/// stops, keeps its version alone, while a newer reader may keep the fields of such a record that it read. No public
/// source says how its profile, compatibility byte and level relate to the parameter sets, so a set that states others
/// is no conflict (`api.md` section 11.5).
///
/// ```
/// use cc_media_probe::details::{CodecDetails, H264ConfigurationRecordDetails};
///
/// fn record(details: &CodecDetails) -> Option<&H264ConfigurationRecordDetails> {
///     match details {
///         CodecDetails::H264(header) => header.configuration_record(),
///         _ => None,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct H264ConfigurationRecordDetails {
  values: H264ConfigurationRecordValues,
}

impl H264ConfigurationRecordDetails {
  stored_accessors! {
    values;
    /// `configurationVersion`, which the record sets to 1.
    configuration_version: u8,
    /// `AVCProfileIndication`: the profile "for the configuration".
    profile_indication: u8,
    /// `profile_compatibility`: the byte of the constraint set flags and the reserved bits (RFC 6381 section 3.3).
    profile_compatibility: u8,
    /// `AVCLevelIndication`: the level "for the configuration".
    level_indication: u8,
    /// The six reserved bits before `lengthSizeMinusOne`, which the record sets to ones.
    reserved_before_length_size: u8,
    /// `lengthSizeMinusOne`: the bytes, less 1, of the length before each NAL unit of a sample: 0, 1 or 3.
    length_size_minus_one: u8,
    /// The three reserved bits before `numOfSequenceParameterSets`, which the record sets to ones.
    reserved_before_sequence_parameter_set_count: u8,
    /// `numOfSequenceParameterSets`.
    number_of_sequence_parameter_sets: u8,
    /// `numOfPictureParameterSets`.
    number_of_picture_parameter_sets: u8,
    /// The six reserved bits of the High-profile extension before `chroma_format`, which the record sets to ones.
    reserved_before_chroma_format: u8,
    /// The extension's `chroma_format`: `chroma_format_idc`.
    chroma_format: u8,
    /// The five reserved bits before `bit_depth_luma_minus8`, which the record sets to ones.
    reserved_before_bit_depth_luma: u8,
    /// The extension's `bit_depth_luma_minus8`.
    bit_depth_luma_minus_eight: u8,
    /// The five reserved bits before `bit_depth_chroma_minus8`, which the record sets to ones.
    reserved_before_bit_depth_chroma: u8,
    /// The extension's `bit_depth_chroma_minus8`.
    bit_depth_chroma_minus_eight: u8,
    /// `numOfSequenceParameterSetExt`: the sequence parameter set extension NAL units, which are passed over.
    number_of_sequence_parameter_set_extensions: u8,
  }

  /// The bytes after the record that were passed over unread: a legacy Matroska `mvcC` block, an extension after a
  /// profile that the public notes do not give one, or trailing bytes (the maintainer's choice at plan Phase 4, task 8).
  #[must_use]
  pub fn unread_bytes(&self) -> Option<u64> {
    self.values.unread_bytes.map(|count| count.0)
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: H264ConfigurationRecordValues) -> Self {
    Self { values }
  }

  /// The fields of `record`, where one was read, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn values_of(record: Option<&Self>) -> Option<&H264ConfigurationRecordValues> {
    record.map(|record| &record.values)
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.11).
#[cfg(feature = "serde")]
impl serde::Serialize for H264ConfigurationRecordDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values.serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for H264ConfigurationRecordDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    H264ConfigurationRecordValues::read_members(deserializer).map(Self::new)
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for H264ConfigurationRecordDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}

/// The record of the details, in its own form.
#[cfg(feature = "serde")]
impl crate::details::DetailValue for H264ConfigurationRecordDetails {
  type Form = H264ConfigurationRecordDetails;

  fn to_form(&self) -> Self::Form {
    self.clone()
  }

  fn from_form(form: Self::Form) -> Option<Self> {
    Some(form)
  }
}
