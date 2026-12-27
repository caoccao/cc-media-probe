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

//! One `hrd_parameters()` of an H.264 sequence parameter set's VUI (ITU-T H.264, sections E.1.2 and E.2.2).

use super::H264HypotheticalReferenceDecoderValues;
use crate::details::parameter_sets::entries_accessors;

/// The parameters of one hypothetical reference decoder that a sequence parameter set's VUI states, for the NAL or the
/// VCL conformance point (ITU-T H.264, sections E.1.2 and E.2.2): its coded picture buffers, each with its bit rate, its
/// size and whether it runs at a constant bit rate, and the lengths of the delays that the timing messages carry. A
/// cut leaves the fields after it absent, so one of the three lists can hold one value more than the next.
///
/// ```
/// use cc_media_probe::details::H264SequenceParameterSetDetails;
///
/// fn coded_picture_buffers(set: &H264SequenceParameterSetDetails) -> usize {
///     set.network_abstraction_layer_hypothetical_reference_decoder()
///         .map_or(0, |decoder| decoder.bit_rate_values_minus_one().len())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct H264HypotheticalReferenceDecoderDetails {
  values: H264HypotheticalReferenceDecoderValues,
}

impl H264HypotheticalReferenceDecoderDetails {
  /// `cpb_cnt_minus1`: the coded picture buffers, less 1, 0 to 31.
  #[must_use]
  pub fn coded_picture_buffer_count_minus_one(&self) -> Option<u32> {
    self.values.coded_picture_buffer_count_minus_one
  }

  /// `bit_rate_scale`: the scale of every buffer's bit rate, which is (`bit_rate_value_minus1` + 1) × 2 ^ (6 +
  /// `bit_rate_scale`) bits a second.
  #[must_use]
  pub fn bit_rate_scale(&self) -> Option<u8> {
    self.values.bit_rate_scale
  }

  /// `cpb_size_scale`: the scale of every buffer's size, which is (`cpb_size_value_minus1` + 1) × 2 ^ (4 +
  /// `cpb_size_scale`) bits.
  #[must_use]
  pub fn coded_picture_buffer_size_scale(&self) -> Option<u8> {
    self.values.coded_picture_buffer_size_scale
  }

  entries_accessors! {
    values;
    /// `bit_rate_value_minus1` of each buffer read, in the order of `SchedSelIdx`; empty where none was read.
    bit_rate_values_minus_one: u32,
    /// `cpb_size_value_minus1` of each buffer read; empty where none was read.
    coded_picture_buffer_size_values_minus_one: u32,
    /// `cbr_flag` of each buffer read: whether it runs at a constant bit rate; empty where none was read.
    constant_bit_rate_flags: bool,
  }

  /// `initial_cpb_removal_delay_length_minus1`: the bits, less 1, of the buffering-period message's delays.
  #[must_use]
  pub fn initial_coded_picture_buffer_removal_delay_length_minus_one(&self) -> Option<u8> {
    self.values.initial_coded_picture_buffer_removal_delay_length_minus_one
  }

  /// `cpb_removal_delay_length_minus1`: the bits, less 1, of the picture timing message's `cpb_removal_delay`.
  #[must_use]
  pub fn coded_picture_buffer_removal_delay_length_minus_one(&self) -> Option<u8> {
    self.values.coded_picture_buffer_removal_delay_length_minus_one
  }

  /// `dpb_output_delay_length_minus1`: the bits, less 1, of the picture timing message's `dpb_output_delay`.
  #[must_use]
  pub fn decoded_picture_buffer_output_delay_length_minus_one(&self) -> Option<u8> {
    self.values.decoded_picture_buffer_output_delay_length_minus_one
  }

  /// `time_offset_length`: the bits of the picture timing message's `time_offset`.
  #[must_use]
  pub fn time_offset_length(&self) -> Option<u8> {
    self.values.time_offset_length
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(feature = "serde")]
  fn values(&self) -> &H264HypotheticalReferenceDecoderValues {
    &self.values
  }

  /// The record of `values`, which the parser read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(values: &H264HypotheticalReferenceDecoderValues) -> Self {
    Self { values: *values }
  }
}

/// The record writes the form of its fields (`json-output.md` section 8.11).
#[cfg(feature = "serde")]
impl serde::Serialize for H264HypotheticalReferenceDecoderDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    self.values().serialize(serializer)
  }
}

/// The record reads the form of its fields, whose own rules hold alone as inside its set (`api.md` section 3.3).
#[cfg(feature = "serde")]
impl<'input> crate::form::ReadAlone<'input> for H264HypotheticalReferenceDecoderDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    H264HypotheticalReferenceDecoderValues::read_members(deserializer).map(|values| Self::new(&values))
  }
}

#[cfg(feature = "serde")]
impl<'input> serde::Deserialize<'input> for H264HypotheticalReferenceDecoderDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}
