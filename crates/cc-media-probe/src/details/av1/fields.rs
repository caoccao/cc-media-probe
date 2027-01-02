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

//! The stored fields of an AV1 sequence header OBU (AV1 Bitstream & Decoding Process Specification, version 1.0.0 with
//! Errata 1, sections 5.3 and 5.5), with its operating points and the AV1 codec configuration record that an ISO
//! sample entry or Matroska's private data holds before it (`aom-av1-isobmff` 2.3). Each completed field survives
//! truncation.

use super::{Av1CodecConfigurationDetails, Av1OperatingPoint};
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of an AV1 sequence header OBU, its OBU header with `obu_size` and its `sequence_header_obu()` through
  /// `film_grain_params_present` (AV1 Bitstream & Decoding Process Specification, sections 5.3 and 5.5), and the AV1
  /// codec configuration record before it (AV1 Codec ISO Media File Format Binding v1.3.0, section 2.3). Each field is
  /// kept as stored, and one that the header's branch of the syntax does not read is absent; a cut leaves the fields
  /// after it absent. A `seq_profile` of 3 to 7, which the specification reserves, is kept alone.
  ///
  /// ```
  /// use cc_media_probe::details::{Av1Details, CodecDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&Av1Details> {
  ///     match details {
  ///         CodecDetails::Av1(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  Av1Details, Av1Values {
    /// The OBU header's `obu_extension_flag`: whether `obu_extension_header()` follows.
    obu_extension_flag: bool,
    /// The OBU header's `obu_has_size_field`: whether `obu_size` follows; a packet's last OBU may leave it out.
    obu_has_size_field: bool,
    /// The OBU header's `obu_reserved_1bit`, which the specification sets to 0.
    obu_reserved_bit: bool,
    /// `temporal_id` of the OBU extension header, an identifier.
    temporal_identifier: u8 => DecimalIdentifier,
    /// `spatial_id` of the OBU extension header, an identifier.
    spatial_identifier: u8 => DecimalIdentifier,
    /// `extension_header_reserved_3bits`, which the specification sets to 0.
    extension_header_reserved_bits: u8,
    /// `obu_size`: the bytes of the sequence header after its OBU header and `obu_size`.
    obu_size: u32,
    /// `seq_profile`: 0 Main, 1 High and 2 Professional; 3 to 7 are reserved.
    sequence_profile: u8,
    /// `still_picture`: whether the coded video sequence holds one coded frame.
    still_picture: bool,
    /// `reduced_still_picture_header`: whether the fields that a still picture does not need are left out.
    reduced_still_picture_header: bool,
    /// `timing_info_present_flag`.
    timing_information_present_flag: bool,
    /// `num_units_in_display_tick` of `timing_info()`: the units of `time_scale` in a display clock tick.
    number_of_units_in_display_tick: u32,
    /// `time_scale`: the units in a second.
    time_scale: u32,
    /// `equal_picture_interval`: whether pictures are shown at a constant interval.
    equal_picture_interval: bool,
    /// `num_ticks_per_picture_minus_1`, a `uvlc()`: the display clock ticks, less 1, between two pictures.
    number_of_ticks_per_picture_minus_one: u32,
    /// `decoder_model_info_present_flag`.
    decoder_model_information_present_flag: bool,
    /// `buffer_delay_length_minus_1` of `decoder_model_info()`: the bits, less 1, of each operating point's buffer
    /// delays.
    buffer_delay_length_minus_one: u8,
    /// `num_units_in_decoding_tick`: the units of `time_scale` in a decoding clock tick.
    number_of_units_in_decoding_tick: u32,
    /// `buffer_removal_time_length_minus_1`.
    buffer_removal_time_length_minus_one: u8,
    /// `frame_presentation_time_length_minus_1`.
    frame_presentation_time_length_minus_one: u8,
    /// `initial_display_delay_present_flag`.
    initial_display_delay_present_flag: bool,
    /// `operating_points_cnt_minus_1`: the operating points, less 1.
    operating_points_count_minus_one: u8,
    /// `frame_width_bits_minus_1`: the bits, less 1, of `max_frame_width_minus_1`.
    frame_width_bits_minus_one: u8,
    /// `frame_height_bits_minus_1`: the bits, less 1, of `max_frame_height_minus_1`.
    frame_height_bits_minus_one: u8,
    /// `max_frame_width_minus_1`: the largest frame width of the sequence, in pixels, less 1.
    maximum_frame_width_minus_one: u16,
    /// `max_frame_height_minus_1`: the largest frame height of the sequence, in pixels, less 1.
    maximum_frame_height_minus_one: u16,
    /// `frame_id_numbers_present_flag`.
    frame_identifier_numbers_present_flag: bool,
    /// `delta_frame_id_length_minus_2`.
    delta_frame_identifier_length_minus_two: u8,
    /// `additional_frame_id_length_minus_1`.
    additional_frame_identifier_length_minus_one: u8,
    /// `use_128x128_superblock`: whether superblocks hold 128 by 128 luma samples rather than 64 by 64.
    use_128_by_128_superblock: bool,
    /// `enable_filter_intra`.
    enable_filter_intra: bool,
    /// `enable_intra_edge_filter`.
    enable_intra_edge_filter: bool,
    /// `enable_interintra_compound`.
    enable_inter_intra_compound: bool,
    /// `enable_masked_compound`.
    enable_masked_compound: bool,
    /// `enable_warped_motion`.
    enable_warped_motion: bool,
    /// `enable_dual_filter`.
    enable_dual_filter: bool,
    /// `enable_order_hint`.
    enable_order_hint: bool,
    /// `enable_jnt_comp`, the distance weights of compound prediction.
    enable_joint_compound: bool,
    /// `enable_ref_frame_mvs`, the motion vectors of reference frames.
    enable_reference_frame_motion_vectors: bool,
    /// `seq_choose_screen_content_tools`.
    sequence_choose_screen_content_tools: bool,
    /// `seq_force_screen_content_tools`, read where the tools are not chosen per frame.
    sequence_force_screen_content_tools: bool,
    /// `seq_choose_integer_mv`.
    sequence_choose_integer_motion_vector: bool,
    /// `seq_force_integer_mv`, read where integer motion vectors are not chosen per frame.
    sequence_force_integer_motion_vector: bool,
    /// `order_hint_bits_minus_1`.
    order_hint_bits_minus_one: u8,
    /// `enable_superres`, super-resolution.
    enable_super_resolution: bool,
    /// `enable_cdef`, the constrained directional enhancement filter.
    enable_constrained_directional_enhancement_filter: bool,
    /// `enable_restoration`, loop restoration.
    enable_restoration: bool,
    /// `high_bitdepth` of `color_config()`.
    high_bit_depth: bool,
    /// `twelve_bit`, read for the Professional profile at a high bit depth: 12 bits where set, 10 otherwise.
    twelve_bit: bool,
    /// `mono_chrome`, read outside the High profile.
    monochrome: bool,
    /// `color_description_present_flag`.
    color_description_present_flag: bool,
    /// `color_primaries`, an ITU-T H.273 code point.
    color_primaries: u8,
    /// `transfer_characteristics`, an ITU-T H.273 code point.
    transfer_characteristics: u8,
    /// `matrix_coefficients`, an ITU-T H.273 code point.
    matrix_coefficients: u8,
    /// `color_range`: the full swing where set; not read for sRGB, which implies it.
    color_range: bool,
    /// `subsampling_x`, read for the Professional profile at 12 bits outside sRGB and monochrome.
    subsampling_x: bool,
    /// `subsampling_y`, read after a set `subsampling_x` there.
    subsampling_y: bool,
    /// `chroma_sample_position`, read for 4:2:0: 0 unknown, 1 vertical, 2 colocated, 3 reserved.
    chroma_sample_position: u8,
    /// `separate_uv_delta_q`: whether the U and V planes may have their own delta quantizers.
    separate_chroma_delta_quantizers: bool,
    /// `film_grain_params_present`.
    film_grain_parameters_present: bool,
  }
  owned {
    /// The AV1 codec configuration record before the sequence header, where the header came from one.
    configuration: Av1CodecConfigurationDetails => Av1CodecConfigurationDetails,
  }
  lists {
    /// The operating points of the sequence header, in order, each that it began to read: one alone for a reduced
    /// still-picture header. Empty where none was read.
    operating_points: Av1OperatingPoint,
  }
  fits = Av1Details::fits;
}

#[cfg(feature = "serde")]
impl Av1Details {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Av1Details {
  fn shape(&self) -> crate::details::Shape {
    #[cfg(feature = "serde")]
    if !super::validation::exact_frame_rate(&self.kept.values, self.exact_values()) {
      return crate::details::Shape::Invalid;
    }
    let points: Vec<_> = self.operating_points().iter().map(Av1OperatingPoint::values).collect();
    super::validation::shape(&self.kept.values, &points, self.configuration())
  }
}
