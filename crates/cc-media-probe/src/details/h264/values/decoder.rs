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

//! The fields of an H.264 `hrd_parameters()` (ITU-T H.264, sections E.1.2 and E.2.2), which the parser fills by value
//! and the public record `H264HypotheticalReferenceDecoderDetails` holds.

use super::super::constants::MOST_BUFFERS;
use crate::details::parameter_sets::Entries;
use crate::form_record::form_record;

form_record! {
  /// The fields of one `hrd_parameters()`, in their order; the loop over the coded picture buffers gives one value of
  /// each of its three elements for each buffer, in the order of `SchedSelIdx`, and a cut leaves the fields after it
  /// absent, so one array can hold one value more than the next.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H264HypotheticalReferenceDecoderValues {
    /// `cpb_cnt_minus1`: the coded picture buffers, less 1, 0 to 31.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coded_picture_buffer_count_minus_one: Option<u32>,
    /// `bit_rate_scale`, four bits: the scale of every buffer's bit rate.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_rate_scale: Option<u8>,
    /// `cpb_size_scale`, four bits: the scale of every buffer's size.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coded_picture_buffer_size_scale: Option<u8>,
    /// `bit_rate_value_minus1` of each buffer read, a list written when empty (`json-output.md` section 5.2).
    pub(crate) bit_rate_values_minus_one: Entries<u32, MOST_BUFFERS>,
    /// `cpb_size_value_minus1` of each buffer read, a list written when empty.
    pub(crate) coded_picture_buffer_size_values_minus_one: Entries<u32, MOST_BUFFERS>,
    /// `cbr_flag` of each buffer read, whether the buffer runs at a constant bit rate, a list written when empty.
    pub(crate) constant_bit_rate_flags: Entries<bool, MOST_BUFFERS>,
    /// `initial_cpb_removal_delay_length_minus1`, five bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initial_coded_picture_buffer_removal_delay_length_minus_one: Option<u8>,
    /// `cpb_removal_delay_length_minus1`, five bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coded_picture_buffer_removal_delay_length_minus_one: Option<u8>,
    /// `dpb_output_delay_length_minus1`, five bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoded_picture_buffer_output_delay_length_minus_one: Option<u8>,
    /// `time_offset_length`, five bits.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) time_offset_length: Option<u8>,
  }
  check = super::super::validation::check_decoder;
}
