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

//! The fields of an H.265 `hrd_parameters()` (ITU-T H.265, sections E.2.2 and E.3.2), which the parser fills by value
//! and the public record `H265HypotheticalReferenceDecoderDetails` holds.

use super::H265SubLayerValues;
use crate::details::h265::constants::MOST_SUB_LAYERS;
use crate::details::parameter_sets::Entries;
use crate::form_record::form_record;

form_record! {
  /// The fields of one `hrd_parameters()`, in their order, then its sub-layers' (the maintainer's choice at plan Phase
  /// 4, task 9): a field that its branch of the syntax does not read is absent, and a cut leaves the fields after it
  /// absent.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265HypotheticalReferenceDecoderValues {
    /// `nal_hrd_parameters_present_flag`: whether each sub-layer states buffers for the NAL units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) network_abstraction_layer_parameters_present_flag: Option<bool>,
    /// `vcl_hrd_parameters_present_flag`: whether each sub-layer states buffers for the VCL NAL units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_coding_layer_parameters_present_flag: Option<bool>,
    /// `sub_pic_hrd_params_present_flag`: whether the decoder may run on decoding units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_picture_parameters_present_flag: Option<bool>,
    /// `tick_divisor_minus2`: the parts of a clock tick of a decoding unit, less 2.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) tick_divisor_minus_two: Option<u8>,
    /// `du_cpb_removal_delay_increment_length_minus1`: the bits of the delay increments, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoding_unit_coded_picture_buffer_removal_delay_increment_length_minus_one: Option<u8>,
    /// `sub_pic_cpb_params_in_pic_timing_sei_flag`: whether picture timing messages carry the delays of decoding units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sub_picture_parameters_in_picture_timing_message_flag: Option<bool>,
    /// `dpb_output_delay_du_length_minus1`: the bits of `pic_dpb_output_du_delay`, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoded_picture_buffer_output_delay_decoding_unit_length_minus_one: Option<u8>,
    /// `bit_rate_scale`: the scale of every buffer's bit rate.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) bit_rate_scale: Option<u8>,
    /// `cpb_size_scale`: the scale of every buffer's size.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coded_picture_buffer_size_scale: Option<u8>,
    /// `cpb_size_du_scale`: the scale of every buffer's size for decoding units.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coded_picture_buffer_size_decoding_unit_scale: Option<u8>,
    /// `initial_cpb_removal_delay_length_minus1`: the bits of the buffering period message's delays, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) initial_coded_picture_buffer_removal_delay_length_minus_one: Option<u8>,
    /// `au_cpb_removal_delay_length_minus1`: the bits of the picture timing message's removal delay, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) access_unit_coded_picture_buffer_removal_delay_length_minus_one: Option<u8>,
    /// `dpb_output_delay_length_minus1`: the bits of the picture timing message's output delay, less 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) decoded_picture_buffer_output_delay_length_minus_one: Option<u8>,
    /// The fields of each temporal sub-layer read, the lowest first, a list written when empty (`json-output.md`
    /// section 5.2).
    pub(crate) sub_layers: Entries<H265SubLayerValues, MOST_SUB_LAYERS>,
  }
  check = super::super::validation::check_decoder;
}
