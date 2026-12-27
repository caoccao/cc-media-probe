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

//! ITU-T H.262, sections 6.2.1 to 6.3.6 and 8.1, with the description of ISO/IEC 11172-2: the start code values, the
//! extension identifiers, the names of the profiles and levels (Tables 8-1 to 8-4) and the code points of an MPEG video sequence header that the reader and the mapping give
//! meaning to, the continuation charge of the reader, and the findings of the mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the MPEG video reader (plan section 7.4): its header's fields and the place of its walk.
pub(super) const CHARGE: usize = 88;
/// The zero bytes of a start code prefix before its 0x01 (section 6.2.1).
pub(super) const PREFIX_ZEROS: u8 = 2;
/// `picture_start_code` (Table 6-1).
pub(super) const PICTURE: u8 = 0x00;
/// The values of `slice_start_code` (Table 6-1).
pub(super) const SLICES: std::ops::RangeInclusive<u8> = 0x01..=0xaf;
/// `user_data_start_code` (Table 6-1).
pub(super) const USER_DATA: u8 = 0xb2;
/// `sequence_header_code` (Table 6-1).
pub(super) const SEQUENCE_HEADER: u8 = 0xb3;
/// `sequence_error_code` (Table 6-1).
pub(super) const SEQUENCE_ERROR: u8 = 0xb4;
/// `extension_start_code` (Table 6-1).
pub(super) const EXTENSION: u8 = 0xb5;
/// `sequence_end_code` (Table 6-1).
pub(super) const SEQUENCE_END: u8 = 0xb7;
/// `group_start_code` (Table 6-1).
pub(super) const GROUP: u8 = 0xb8;
/// The Sequence Extension ID (Table 6-2).
pub(super) const SEQUENCE_EXTENSION: u8 = 1;
/// The Sequence Display Extension ID (Table 6-2).
pub(super) const DISPLAY_EXTENSION: u8 = 2;
/// The Sequence Scalable Extension ID (Table 6-2).
pub(super) const SCALABLE_EXTENSION: u8 = 5;
/// The extension identifiers that Table 6-2 reserves, whose data a decoder discards to the next start code.
pub(super) const RESERVED_EXTENSIONS: [u8; 5] = [0, 6, 13, 14, 15];
/// `scalable_mode` 1, spatial scalability, whose fields after `layer_id` take 49 bits with a marker bit (Table 6-10;
/// section 6.2.2.5).
pub(super) const SPATIAL_SCALABILITY: u8 = 1;
/// The bits of `lower_layer_prediction_horizontal_size` and of `lower_layer_prediction_vertical_size`, each.
pub(super) const LOWER_LAYER_SIZE_BITS: u32 = 14;
/// The bits of the four subsampling factors after `lower_layer_prediction_vertical_size`, 5 each.
pub(super) const SUBSAMPLING_FACTORS_BITS: u32 = 20;
/// `scalable_mode` 3, temporal scalability, whose fields after `layer_id` take 7 bits, 8 with `mux_to_progressive_sequence`
/// (Table 6-10; section 6.2.2.5).
pub(super) const TEMPORAL_SCALABILITY: u8 = 3;
/// The bits of `picture_mux_order` and `picture_mux_factor` together.
pub(super) const TEMPORAL_MUX_BITS: u32 = 6;
/// The bits by which the size extensions stand above the size values (sections 6.3.3 and 6.3.5).
pub(super) const SIZE_EXTENSION_SHIFT: u32 = 12;
/// The luminance samples of a macroblock's side, and the lines of a pair of field macroblocks (section 6.3.3).
pub(super) const MACROBLOCK: u64 = 16;
/// The lines of a pair of field macroblocks, which an interlaced frame's height rounds up to (section 6.3.3).
pub(super) const FIELD_MACROBLOCK_PAIR: u64 = 32;
/// The bit depth of MPEG-1 and MPEG-2 video, whose samples are of 8 bits (section 3.97).
pub(super) const EIGHT_BITS: u64 = 8;
/// The frame rates of `frame_rate_code` 1 to 8, as numerator and denominator (Table 6-4), MPEG-1's `picture_rate`.
pub(super) const FRAME_RATES: [(i64, u64); 8] = [
  (24_000, 1001),
  (24, 1),
  (25, 1),
  (30_000, 1001),
  (30, 1),
  (50, 1),
  (60_000, 1001),
  (60, 1),
];
/// `aspect_ratio_information` 1, square samples (Table 6-3).
pub(super) const SQUARE_SAMPLES: u8 = 1;
/// The display aspect ratios of MPEG-2's `aspect_ratio_information` 2 to 4, width over height, Table 6-3's height over
/// width inverted: 3 ÷ 4, 9 ÷ 16 and 1 ÷ 2.21.
pub(super) const DISPLAY_ASPECT_RATIOS: [(u8, i64, u64); 3] = [(2, 4, 3), (3, 16, 9), (4, 221, 100)];
/// The height over width of MPEG-1's `pel_aspect_ratio` 1 to 14, in ten-thousandths (`iso-iec-11172-2.md` 2, from
/// `nthu-cs6570-compression` table 8.2); the pixel aspect ratio is their inverse, 10000 over each.
pub(super) const PEL_ASPECT_RATIOS: [u64; 14] = [
  10_000, 6735, 7031, 7615, 8055, 8437, 8935, 9157, 9815, 10_255, 10_695, 10_950, 11_575, 12_015,
];
/// The denominator of `PEL_ASPECT_RATIOS`.
pub(super) const TEN_THOUSANDTHS: i64 = 10_000;
/// The chroma formats of `chroma_format` 1 to 3 (Table 6-5).
pub(super) const CHROMA_FORMATS: std::ops::RangeInclusive<u8> = 1..=3;

/// The bit of `profile_and_level_indication` that escapes to Table 8-4 (Table 8-1).
pub(super) const ESCAPE: u8 = 0x80;
/// The bits by which the profile identification stands above the level identification (Table 8-1).
pub(super) const PROFILE_SHIFT: u32 = 4;
/// The bits of the profile identification after the escape bit (Table 8-1).
pub(super) const PROFILE_MASK: u8 = 0x07;
/// The bits of the level identification (Table 8-1).
pub(super) const LEVEL_MASK: u8 = 0x0f;
/// The profiles of the profile identifications without the escape bit (Table 8-2).
pub(super) const PROFILES: [(u8, &str); 5] = [
  (0b101, "Simple"),
  (0b100, "Main"),
  (0b011, "SNR Scalable"),
  (0b010, "Spatially Scalable"),
  (0b001, "High"),
];
/// The levels of the level identifications without the escape bit (Table 8-3).
pub(super) const LEVELS: [(u8, &str); 5] = [
  (0b1010, "Low"),
  (0b1000, "Main"),
  (0b0110, "High 1440"),
  (0b0100, "High"),
  (0b0010, "HighP"),
];
/// The profiles and levels of the indications with the escape bit (Table 8-4).
pub(super) const ESCAPED: [(u8, &str, &str); 6] = [
  (0b1000_1110, "Multi-view", "Low"),
  (0b1000_1101, "Multi-view", "Main"),
  (0b1000_1011, "Multi-view", "High 1440"),
  (0b1000_1010, "Multi-view", "High"),
  (0b1000_0101, "4:2:2", "Main"),
  (0b1000_0010, "4:2:2", "High"),
];

/// A stream whose codec the bitstream tells otherwise than the container named it.
pub(super) const CODEC: CodecFinding = CodecFinding::Warning(
  "mpeg_video.codec",
  "the container names the other of MPEG-1 and MPEG-2 video than the bitstream, whose syntax names the codec",
);
/// A `horizontal_size_value` or `vertical_size_value` of 0, which "shall not be zero" (section 6.3.3).
pub(super) const SIZE: CodecFinding = CodecFinding::Warning(
  "mpeg_video.size",
  "the MPEG video sequence header's horizontal or vertical size value is 0, so it gives no size",
);
/// A forbidden or reserved `aspect_ratio_information` (Table 6-3), or MPEG-1's `pel_aspect_ratio`.
pub(super) const ASPECT_RATIO_INFORMATION: CodecFinding = CodecFinding::Warning(
  "mpeg_video.aspect_ratio_information",
  "the MPEG video aspect_ratio_information is forbidden or reserved, so it gives no aspect ratio",
);
/// A forbidden or reserved `frame_rate_code` (Table 6-4).
pub(super) const FRAME_RATE_CODE: CodecFinding = CodecFinding::Warning(
  "mpeg_video.frame_rate_code",
  "the MPEG video frame_rate_code is forbidden or reserved, so it gives no frame rate",
);
/// A bit rate of 0, which section 6.3.3 forbids.
pub(super) const BIT_RATE: CodecFinding = CodecFinding::Warning(
  "mpeg_video.bit_rate",
  "the MPEG video sequence's bit rate is 0, which is forbidden",
);
/// MPEG-2's `constrained_parameters_flag` set, which "shall have the value '0'" (section 6.3.3).
pub(super) const CONSTRAINED_PARAMETERS: CodecFinding = CodecFinding::Warning(
  "mpeg_video.constrained_parameters_flag",
  "the MPEG-2 video sequence header sets constrained_parameters_flag, which shall be 0",
);
/// A reserved profile or level (Tables 8-2 to 8-4).
pub(super) const PROFILE_AND_LEVEL: CodecFinding = CodecFinding::Warning(
  "mpeg_video.profile_and_level_indication",
  "the MPEG-2 video profile_and_level_indication names a reserved profile or level",
);
/// The reserved `chroma_format` 0 (Table 6-5).
pub(super) const CHROMA_FORMAT: CodecFinding = CodecFinding::Warning(
  "mpeg_video.chroma_format",
  "the MPEG-2 video chroma_format is reserved, so it gives no chroma format",
);
/// A color code point of 0, which Tables 6-7 to 6-9 forbid.
pub(super) const COLOR: CodecFinding = CodecFinding::Warning(
  "mpeg_video.color",
  "an MPEG-2 video color code point is forbidden or reserved, so it gives no such component",
);
/// The `colour_primaries` that Table 6-7 defines, 2 "Unspecified" among them; 0 is forbidden and the others reserved.
pub(super) const PRIMARIES: [u8; 6] = [1, 2, 4, 5, 6, 7];
/// The `transfer_characteristics` that Table 6-8 defines; 0 is forbidden, and 3 and 13 to 255 reserved.
pub(super) const TRANSFER_CHARACTERISTICS: [u8; 11] = [1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12];
/// The `matrix_coefficients` that Table 6-9 defines; 0 is forbidden, and 3 and 9 to 255 reserved.
pub(super) const MATRIX_COEFFICIENTS: [u8; 7] = [1, 2, 4, 5, 6, 7, 8];
