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

//! The stored fields of an MPEG-1 or MPEG-2 video sequence header with its extensions (ITU-T H.262, sections 6.2.2.1 to
//! 6.2.2.5). Each completed field survives truncation.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of an MPEG-1 or MPEG-2 video sequence header (ITU-T H.262, section 6.2.2.1), with the sequence
  /// extension that makes the sequence MPEG-2 (6.2.2.3) and the sequence display and scalable extensions after it
  /// (6.2.2.4, 6.2.2.5). Each field is kept as stored; a cut leaves the fields after it absent. The quantizer matrices,
  /// the user data and the extensions that this version does not read are passed over.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, MpegVideoDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&MpegVideoDetails> {
  ///     match details {
  ///         CodecDetails::MpegVideo(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  MpegVideoDetails, MpegVideoValues {
    /// `horizontal_size_value`: the lower 12 bits of the displayable width, in samples.
    horizontal_size_value: u16,
    /// `vertical_size_value`: the lower 12 bits of the displayable height, in lines.
    vertical_size_value: u16,
    /// `aspect_ratio_information`: MPEG-2's sample or display aspect ratio of Table 6-3, or MPEG-1's
    /// `pel_aspect_ratio`.
    aspect_ratio_information: u8,
    /// `frame_rate_code`: the frame rate of Table 6-4, MPEG-1's `picture_rate`.
    frame_rate_code: u8,
    /// `bit_rate_value`: the lower 18 bits of the bit rate, in units of 400 bits a second.
    bit_rate_value: u32,
    /// `vbv_buffer_size_value`: the lower 10 bits of the video buffering verifier's size, in units of 16,384 bits.
    video_buffering_verifier_buffer_size_value: u16,
    /// `constrained_parameters_flag`, which MPEG-1 uses and MPEG-2 sets to 0.
    constrained_parameters_flag: bool,
    /// `load_intra_quantiser_matrix`: whether an intra quantizer matrix follows.
    load_intra_quantizer_matrix: bool,
    /// `load_non_intra_quantiser_matrix`: whether a non-intra quantizer matrix follows.
    load_non_intra_quantizer_matrix: bool,
    /// The sequence extension's `profile_and_level_indication`: an escape bit, a profile and a level (Tables 8-1 to
    /// 8-4).
    profile_and_level_indication: u8,
    /// `progressive_sequence`: whether the sequence holds progressive frames alone.
    progressive_sequence: bool,
    /// `chroma_format`: 1 for 4:2:0, 2 for 4:2:2, 3 for 4:4:4, 0 reserved (Table 6-5).
    chroma_format: u8,
    /// `horizontal_size_extension`: the upper 2 bits of the displayable width.
    horizontal_size_extension: u8,
    /// `vertical_size_extension`: the upper 2 bits of the displayable height.
    vertical_size_extension: u8,
    /// `bit_rate_extension`: the upper 12 bits of the bit rate.
    bit_rate_extension: u16,
    /// `vbv_buffer_size_extension`: the upper 8 bits of the video buffering verifier's size.
    video_buffering_verifier_buffer_size_extension: u8,
    /// `low_delay`: whether the sequence holds no B-pictures and may hold big pictures.
    low_delay: bool,
    /// `frame_rate_extension_n`: the frame rate's multiplier, less 1.
    frame_rate_extension_numerator: u8,
    /// `frame_rate_extension_d`: the frame rate's divisor, less 1.
    frame_rate_extension_denominator: u8,
    /// The sequence display extension's `video_format`: component, PAL, NTSC, SECAM, MAC or unspecified (Table 6-6).
    video_format: u8,
    /// `colour_description`: whether the three color code points follow.
    color_description: bool,
    /// `colour_primaries` (Table 6-7), 0 forbidden.
    color_primaries: u8,
    /// `transfer_characteristics` (Table 6-8), 0 forbidden.
    transfer_characteristics: u8,
    /// `matrix_coefficients` (Table 6-9), 0 forbidden.
    matrix_coefficients: u8,
    /// `display_horizontal_size`: the width of the display's active region, in samples.
    display_horizontal_size: u16,
    /// `display_vertical_size`: the height of the display's active region, in lines.
    display_vertical_size: u16,
    /// The sequence scalable extension's `scalable_mode`: data partitioning, spatial, SNR or temporal scalability
    /// (Table 6-10).
    scalable_mode: u8,
    /// `layer_id`: the layer's number, an identifier, which the form writes as a decimal string (R24).
    layer_identifier: u8 => DecimalIdentifier,
  }
  fits = MpegVideoDetails::fits;
}

#[cfg(feature = "serde")]
impl MpegVideoDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl MpegVideoDetails {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values)
  }
}
