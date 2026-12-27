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

//! `H265SequenceParameterSetDetails`, the fields of an H.265 sequence parameter set with its VUI (ITU-T H.265, sections
//! 7.3.2.2.1 and E.2.1).

use super::{H265HypotheticalReferenceDecoderDetails, H265ParameterSetOrigin, H265SequenceParameterSetFields};
use crate::details::parameter_sets::{identifier_accessors, record_form, stored_accessors};

/// The fields of an H.265 sequence parameter set, `seq_parameter_set_rbsp()` with its `profile_tier_level()` and its
/// VUI (ITU-T H.265, sections 7.3.2.2.1, 7.3.3 and E.2.1), each as stored, through the flags of its extensions. A field
/// that the set's branch of the syntax does not read, or that a cut left out, is absent.
///
/// ```
/// use cc_media_probe::details::H265Details;
///
/// fn picture_sizes(details: &H265Details) -> Vec<(u32, u32)> {
///     details
///         .sequence_parameter_sets()
///         .iter()
///         .filter_map(|set| Some((set.picture_width_in_luma_samples()?, set.picture_height_in_luma_samples()?)))
///         .collect()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct H265SequenceParameterSetDetails {
  fields: H265SequenceParameterSetFields<H265ParameterSetOrigin>,
  decoder: Option<H265HypotheticalReferenceDecoderDetails>,
}

impl H265SequenceParameterSetDetails {
  /// Where the set was read.
  #[must_use]
  pub fn origin(&self) -> &H265ParameterSetOrigin {
    &self.fields.origin
  }

  /// The `hrd_parameters()` that `vui_hrd_parameters_present_flag` announces, where its first field was read (section
  /// E.2.2).
  #[must_use]
  pub fn hypothetical_reference_decoder(&self) -> Option<&H265HypotheticalReferenceDecoderDetails> {
    self.decoder.as_ref()
  }

  identifier_accessors! {
    fields;
    /// `sps_video_parameter_set_id`: the video parameter set that the set names.
    video_parameter_set_identifier,
    /// `sps_seq_parameter_set_id`: the identifier of the set, 0 to 15.
    sequence_parameter_set_identifier,
  }

  stored_accessors! {
    fields;
    /// `sps_max_sub_layers_minus1`: the most temporal sub-layers, less 1, 0 to 6.
    maximum_sub_layers_minus_one: u8,
    /// `sps_temporal_id_nesting_flag`: whether inter prediction is restricted so that a decoder can switch up between
    /// sub-layers.
    temporal_identifier_nesting_flag: bool,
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
    /// `sub_layer_profile_present_flag[ i ]`: the sub-layers whose profile the set states, bit `i` for sub-layer `i`;
    /// the profiles are read past.
    sub_layer_profile_present_flags: u8,
    /// `sub_layer_level_present_flag[ i ]`: the sub-layers whose level the set states, bit `i` for sub-layer `i`; the
    /// levels are read past.
    sub_layer_level_present_flags: u8,
    /// `reserved_zero_2bits[ i ]`: the bits in the places of the sub-layers that the set does not have, two for each, those
    /// of the lowest the highest, up to place 7; read where the set has more than one sub-layer: 0 in this version of the
    /// specification.
    sub_layer_reserved_bits: u16,
    /// `chroma_format_idc`: monochrome, 4:2:0, 4:2:2 or 4:4:4 for 0 to 3 (Table 6-1).
    chroma_format_indication: u32,
    /// `separate_colour_plane_flag`: read for 4:4:4: whether the three components are coded apart.
    separate_color_plane_flag: bool,
    /// `pic_width_in_luma_samples`: the width of each decoded picture.
    picture_width_in_luma_samples: u32,
    /// `pic_height_in_luma_samples`: the height of each decoded picture.
    picture_height_in_luma_samples: u32,
    /// `conformance_window_flag`: whether the conformance window follows.
    conformance_window_flag: bool,
    /// `conf_win_left_offset`: in chroma samples, `SubWidthC` luma samples each.
    conformance_window_left_offset: u32,
    /// `conf_win_right_offset`: in chroma samples, `SubWidthC` luma samples each.
    conformance_window_right_offset: u32,
    /// `conf_win_top_offset`: in chroma samples, `SubHeightC` luma samples each.
    conformance_window_top_offset: u32,
    /// `conf_win_bottom_offset`: in chroma samples, `SubHeightC` luma samples each.
    conformance_window_bottom_offset: u32,
    /// `bit_depth_luma_minus8`: the bit depth of the luma samples, less 8, 0 to 8.
    bit_depth_luma_minus_eight: u32,
    /// `bit_depth_chroma_minus8`: the bit depth of the chroma samples, less 8, 0 to 8.
    bit_depth_chroma_minus_eight: u32,
    /// `log2_max_pic_order_cnt_lsb_minus4`: the bits of `slice_pic_order_cnt_lsb`, less 4, 0 to 12.
    log2_maximum_picture_order_count_least_significant_bits_minus_four: u32,
    /// `sps_sub_layer_ordering_info_present_flag`: whether the set states the picture buffering of every sub-layer; the
    /// values are read past.
    sub_layer_ordering_information_present_flag: bool,
    /// `log2_min_luma_coding_block_size_minus3`: the smallest coding block.
    log2_minimum_luma_coding_block_size_minus_three: u32,
    /// `log2_diff_max_min_luma_coding_block_size`: the coding tree block, above the smallest coding block.
    log2_difference_maximum_minimum_luma_coding_block_size: u32,
    /// `log2_min_luma_transform_block_size_minus2`: the smallest transform block.
    log2_minimum_luma_transform_block_size_minus_two: u32,
    /// `log2_diff_max_min_luma_transform_block_size`: the largest transform block, above the smallest.
    log2_difference_maximum_minimum_luma_transform_block_size: u32,
    /// `max_transform_hierarchy_depth_inter`: the depth of the transform tree of inter-coded units.
    maximum_transform_hierarchy_depth_inter: u32,
    /// `max_transform_hierarchy_depth_intra`: the depth of the transform tree of intra-coded units.
    maximum_transform_hierarchy_depth_intra: u32,
    /// `scaling_list_enabled_flag`: whether scaling lists apply.
    scaling_list_enabled_flag: bool,
    /// `sps_scaling_list_data_present_flag`: whether the set states its scaling lists, which are read past.
    scaling_list_data_present_flag: bool,
    /// `amp_enabled_flag`: whether asymmetric motion partitions may occur.
    asymmetric_motion_partitions_enabled_flag: bool,
    /// `sample_adaptive_offset_enabled_flag`: whether the sample adaptive offset filter applies.
    sample_adaptive_offset_enabled_flag: bool,
    /// `pcm_enabled_flag`: whether PCM coding blocks may occur.
    pulse_code_modulation_enabled_flag: bool,
    /// `pcm_sample_bit_depth_luma_minus1`: the bits of a PCM luma sample, less 1.
    pulse_code_modulation_sample_bit_depth_luma_minus_one: u8,
    /// `pcm_sample_bit_depth_chroma_minus1`: the bits of a PCM chroma sample, less 1.
    pulse_code_modulation_sample_bit_depth_chroma_minus_one: u8,
    /// `log2_min_pcm_luma_coding_block_size_minus3`: the smallest PCM coding block.
    log2_minimum_pulse_code_modulation_luma_coding_block_size_minus_three: u32,
    /// `log2_diff_max_min_pcm_luma_coding_block_size`: the largest PCM coding block, above the smallest.
    log2_difference_maximum_minimum_pulse_code_modulation_luma_coding_block_size: u32,
    /// `pcm_loop_filter_disabled_flag`: whether the loop filter passes PCM blocks over.
    pulse_code_modulation_loop_filter_disabled_flag: bool,
    /// `num_short_term_ref_pic_sets`: the short-term reference picture sets, 0 to 64, which are read past.
    number_of_short_term_reference_picture_sets: u32,
    /// `long_term_ref_pics_present_flag`: whether long-term reference pictures may occur.
    long_term_reference_pictures_present_flag: bool,
    /// `num_long_term_ref_pics_sps`: the candidate long-term reference pictures, 0 to 32, which are read past.
    number_of_long_term_reference_pictures: u32,
    /// `sps_temporal_mvp_enabled_flag`: whether temporal motion vector prediction may occur.
    temporal_motion_vector_prediction_enabled_flag: bool,
    /// `strong_intra_smoothing_enabled_flag`: whether bi-linear smoothing may occur.
    strong_intra_smoothing_enabled_flag: bool,
    /// `vui_parameters_present_flag`: whether the fields of the VUI follow (section E.2.1).
    video_usability_information_present_flag: bool,
    /// `aspect_ratio_info_present_flag`: whether the sample aspect ratio follows.
    aspect_ratio_information_present_flag: bool,
    /// `aspect_ratio_idc`: a sample aspect ratio of Table E.1, 0 unspecified, or 255, `EXTENDED_SAR`.
    aspect_ratio_indication: u8,
    /// `sar_width`: read for `EXTENDED_SAR`.
    sample_aspect_ratio_width: u16,
    /// `sar_height`: read for `EXTENDED_SAR`.
    sample_aspect_ratio_height: u16,
    /// `overscan_info_present_flag`: whether `overscan_appropriate_flag` follows.
    overscan_information_present_flag: bool,
    /// `overscan_appropriate_flag`: whether the pictures suit a display with overscan.
    overscan_appropriate_flag: bool,
    /// `video_signal_type_present_flag`: whether the video signal type follows.
    video_signal_type_present_flag: bool,
    /// `video_format`: component, PAL, NTSC, SECAM, MAC or unspecified (Table E.2).
    video_format: u8,
    /// `video_full_range_flag`: whether the samples take the full range.
    video_full_range_flag: bool,
    /// `colour_description_present_flag`: whether the color code points follow.
    color_description_present_flag: bool,
    /// `colour_primaries`: the primaries, whose values ITU-T H.273 shares (Table E.3).
    color_primaries: u8,
    /// `transfer_characteristics`: the transfer characteristics (Table E.4).
    transfer_characteristics: u8,
    /// `matrix_coeffs`: the matrix coefficients (Table E.5).
    matrix_coefficients: u8,
    /// `chroma_loc_info_present_flag`: whether the chroma sample locations follow.
    chroma_location_information_present_flag: bool,
    /// `chroma_sample_loc_type_top_field`: the location of the chroma samples of a top field or a frame.
    chroma_sample_location_type_top_field: u32,
    /// `chroma_sample_loc_type_bottom_field`: the location of the chroma samples of a bottom field.
    chroma_sample_location_type_bottom_field: u32,
    /// `neutral_chroma_indication_flag`: whether every chroma sample is neutral.
    neutral_chroma_indication_flag: bool,
    /// `field_seq_flag`: whether each picture is one field.
    field_sequence_flag: bool,
    /// `frame_field_info_present_flag`: whether picture timing messages carry `pic_struct`.
    frame_field_information_present_flag: bool,
    /// `default_display_window_flag`: whether the default display window follows.
    default_display_window_flag: bool,
    /// `def_disp_win_left_offset`: within the conformance window, in chroma samples.
    default_display_window_left_offset: u32,
    /// `def_disp_win_right_offset`: within the conformance window, in chroma samples.
    default_display_window_right_offset: u32,
    /// `def_disp_win_top_offset`: within the conformance window, in chroma samples.
    default_display_window_top_offset: u32,
    /// `def_disp_win_bottom_offset`: within the conformance window, in chroma samples.
    default_display_window_bottom_offset: u32,
    /// `vui_timing_info_present_flag`: whether the timing follows.
    timing_information_present_flag: bool,
    /// `vui_num_units_in_tick`: the units of `vui_time_scale` in a clock tick.
    number_of_units_in_tick: u32,
    /// `vui_time_scale`: the units in a second.
    time_scale: u32,
    /// `vui_poc_proportional_to_timing_flag`: whether the picture order count follows the output times.
    picture_order_count_proportional_to_timing_flag: bool,
    /// `vui_num_ticks_poc_diff_one_minus1`: the clock ticks of a difference of 1 in picture order count, less 1.
    number_of_ticks_picture_order_count_difference_one_minus_one: u32,
    /// `vui_hrd_parameters_present_flag`: whether `hrd_parameters()` follow.
    hypothetical_reference_decoder_parameters_present_flag: bool,
    /// `bitstream_restriction_flag`: whether the restrictions follow.
    bitstream_restriction_flag: bool,
    /// `tiles_fixed_structure_flag`: whether every picture has the same tiles.
    tiles_fixed_structure_flag: bool,
    /// `motion_vectors_over_pic_boundaries_flag`: whether motion vectors may refer outside the picture.
    motion_vectors_over_picture_boundaries_flag: bool,
    /// `restricted_ref_pic_lists_flag`: whether the slices of a picture share their reference picture lists.
    restricted_reference_picture_lists_flag: bool,
    /// `min_spatial_segmentation_idc`: the bound on the largest spatial segment of a picture: unless the value is 0,
    /// which states no bound, no slice, or no tile, holds more than 4 ÷ (the value + 4) of the picture's luma samples,
    /// or the picture's size keeps the like bound for wavefronts; 0 to 4095.
    minimum_spatial_segmentation_indication: u32,
    /// `max_bytes_per_pic_denom`: the most bytes of a picture, as a share of its raw size.
    maximum_bytes_per_picture_denominator: u32,
    /// `max_bits_per_min_cu_denom`: the most bits of a smallest coding unit, as a share of its raw size.
    maximum_bits_per_minimum_coding_unit_denominator: u32,
    /// `log2_max_mv_length_horizontal`: the longest horizontal motion vector.
    log2_maximum_motion_vector_length_horizontal: u32,
    /// `log2_max_mv_length_vertical`: the longest vertical motion vector.
    log2_maximum_motion_vector_length_vertical: u32,
    /// `sps_extension_present_flag`: whether the extension flags follow.
    extension_present_flag: bool,
    /// `sps_range_extension_flag`: whether the range extension follows, which is read past.
    range_extension_flag: bool,
    /// `sps_multilayer_extension_flag`: whether the multilayer extension follows, which is read past.
    multilayer_extension_flag: bool,
    /// `sps_3d_extension_flag`: whether the 3D extension follows, which is not read.
    three_dimensional_extension_flag: bool,
    /// `sps_scc_extension_flag`: whether the screen content coding extension follows, which is not read.
    screen_content_coding_extension_flag: bool,
    /// `sps_extension_4bits`: the extensions that this version of the specification reserves, which are not read.
    extension_reserved_bits: u8,
  }

  /// The record of `fields`, which the parser read or the form gave.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn new(fields: H265SequenceParameterSetFields<H265ParameterSetOrigin>) -> Self {
    let decoder = fields
      .hypothetical_reference_decoder
      .as_ref()
      .map(H265HypotheticalReferenceDecoderDetails::of);
    Self { fields, decoder }
  }

  /// The fields of the record, which the rules of the details read.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn fields(&self) -> &H265SequenceParameterSetFields<H265ParameterSetOrigin> {
    &self.fields
  }
}

record_form!(H265SequenceParameterSetDetails holds H265SequenceParameterSetFields<H265ParameterSetOrigin>);
