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

//! `H265HypotheticalReferenceDecoderDetails`, the fields of an H.265 `hrd_parameters()`, and `H265SubLayerDetails`,
//! those of one of its temporal sub-layers (ITU-T H.265, section E.2.2).

use super::constants::MOST_SUB_LAYERS;
use super::{H265HypotheticalReferenceDecoderValues, H265SubLayerValues};
use crate::details::parameter_sets::{record_form, stored_accessors, stored_record};

/// The fields of the `hrd_parameters()` of an H.265 sequence parameter set (ITU-T H.265, section E.2.2), each as
/// stored, and its temporal sub-layers. The bit rates and sizes of the coded picture buffers are read past (the
/// maintainer's choice at plan Phase 4, task 9).
///
/// ```
/// use cc_media_probe::details::H265SequenceParameterSetDetails;
///
/// fn sub_layers(set: &H265SequenceParameterSetDetails) -> usize {
///     set.hypothetical_reference_decoder().map_or(0, |decoder| decoder.sub_layers().len())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct H265HypotheticalReferenceDecoderDetails {
  fields: H265HypotheticalReferenceDecoderValues,
  /// The sub-layers, those after the fields' own left at their default.
  sub_layers: [H265SubLayerDetails; MOST_SUB_LAYERS],
}

impl H265HypotheticalReferenceDecoderDetails {
  stored_accessors! {
    fields;
    /// `nal_hrd_parameters_present_flag`: whether each sub-layer states buffers for the NAL units.
    network_abstraction_layer_parameters_present_flag: bool,
    /// `vcl_hrd_parameters_present_flag`: whether each sub-layer states buffers for the VCL NAL units.
    video_coding_layer_parameters_present_flag: bool,
    /// `sub_pic_hrd_params_present_flag`: whether the decoder may run on decoding units.
    sub_picture_parameters_present_flag: bool,
    /// `tick_divisor_minus2`: the parts of a clock tick of a decoding unit, less 2.
    tick_divisor_minus_two: u8,
    /// `du_cpb_removal_delay_increment_length_minus1`: the bits of the delay increments, less 1.
    decoding_unit_coded_picture_buffer_removal_delay_increment_length_minus_one: u8,
    /// `sub_pic_cpb_params_in_pic_timing_sei_flag`: whether picture timing messages carry the delays of decoding units.
    sub_picture_parameters_in_picture_timing_message_flag: bool,
    /// `dpb_output_delay_du_length_minus1`: the bits of `pic_dpb_output_du_delay`, less 1.
    decoded_picture_buffer_output_delay_decoding_unit_length_minus_one: u8,
    /// `bit_rate_scale`: the scale of every buffer's bit rate.
    bit_rate_scale: u8,
    /// `cpb_size_scale`: the scale of every buffer's size.
    coded_picture_buffer_size_scale: u8,
    /// `cpb_size_du_scale`: the scale of every buffer's size for decoding units.
    coded_picture_buffer_size_decoding_unit_scale: u8,
    /// `initial_cpb_removal_delay_length_minus1`: the bits of the buffering period message's delays, less 1.
    initial_coded_picture_buffer_removal_delay_length_minus_one: u8,
    /// `au_cpb_removal_delay_length_minus1`: the bits of the picture timing message's removal delay, less 1.
    access_unit_coded_picture_buffer_removal_delay_length_minus_one: u8,
    /// `dpb_output_delay_length_minus1`: the bits of the picture timing message's output delay, less 1.
    decoded_picture_buffer_output_delay_length_minus_one: u8,
  }

  /// The fields of each temporal sub-layer read, the lowest first; empty where none was read. The highest gives the
  /// frame rate.
  #[must_use]
  pub fn sub_layers(&self) -> &[H265SubLayerDetails] {
    let read = self.fields.sub_layers.as_slice().len();
    self.sub_layers.get(..read).unwrap_or_default()
  }

  /// The record of `fields`, which the parser read or the form gave.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn of(fields: &H265HypotheticalReferenceDecoderValues) -> Self {
    let layers = fields.sub_layers.as_slice();
    Self {
      fields: *fields,
      sub_layers: std::array::from_fn(|index| H265SubLayerDetails::new(layers.get(index).copied().unwrap_or_default())),
    }
  }

  /// The record of `fields`, which the form gave.
  #[cfg(feature = "serde")]
  fn new(fields: H265HypotheticalReferenceDecoderValues) -> Self {
    Self::of(&fields)
  }
}

record_form!(H265HypotheticalReferenceDecoderDetails holds H265HypotheticalReferenceDecoderValues);

stored_record! {
  /// The fields of one temporal sub-layer of an H.265 `hrd_parameters()` (ITU-T H.265, section E.2.2), each as stored.
  /// A field that the sub-layer's branch of the syntax does not read, or that a cut left out, is absent.
  ///
  /// ```
  /// use cc_media_probe::details::H265SubLayerDetails;
  ///
  /// fn ticks_between_pictures(layer: &H265SubLayerDetails) -> Option<u32> {
  ///     layer.elemental_duration_in_ticks_minus_one().map(|ticks| ticks + 1)
  /// }
  /// ```
  H265SubLayerDetails holds H265SubLayerValues;
}

impl H265SubLayerDetails {
  stored_accessors! {
    fields;
    /// `fixed_pic_rate_general_flag[ i ]`: whether the pictures of the sub-layer are output at a fixed rate throughout.
    fixed_picture_rate_general_flag: bool,
    /// `fixed_pic_rate_within_cvs_flag[ i ]`: whether they are within the coded video sequence; read where the general
    /// flag is 0, and 1 otherwise.
    fixed_picture_rate_within_sequence_flag: bool,
    /// `elemental_duration_in_tc_minus1[ i ]`: the clock ticks between two pictures, less 1, 0 to 2047; read where the
    /// rate is fixed within the sequence.
    elemental_duration_in_ticks_minus_one: u32,
    /// `low_delay_hrd_flag[ i ]`: whether a picture may be larger than its buffer allows at its time; read where the
    /// rate is not fixed.
    low_delay_flag: bool,
    /// `cpb_cnt_minus1[ i ]`: the coded picture buffers of the sub-layer, less 1, 0 to 31, whose values are read past;
    /// read where the low delay flag is 0.
    coded_picture_buffer_count_minus_one: u32,
  }
}
