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

//! SMPTE RDD 36, sections 5.1, 5.1.1 and 6.1.1: the values of a ProRes frame's header that its reader and its mapping
//! give meaning to, the continuation charge of its reader, and the findings of its mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the ProRes reader (plan section 7.4): its header's fields.
pub(super) const CHARGE: usize = 48;
/// `frame_identifier`, "icpf" (0x69637066), which identifies the bitstream as a ProRes frame (section 6.1).
pub(super) const FRAME_IDENTIFIER: &[u8] = b"icpf";
/// The reserved bits after `chroma_format`, and those after `interlace_mode`.
pub(super) const RESERVED_PAIR_BITS: u32 = 2;
/// The reserved bits before `alpha_channel_type`.
pub(super) const RESERVED_BEFORE_ALPHA_BITS: u32 = 4;
/// The reserved bits before the flags of the quantization matrices.
pub(super) const RESERVED_BEFORE_FLAGS_BITS: u32 = 14;

/// The value of `aspect_ratio_information`, `frame_rate_code`, `color_primaries`, `transfer_characteristic` and
/// `matrix_coefficients` that means "Unknown/unspecified" (Tables 3 to 6).
pub(super) const UNKNOWN: u8 = 0;
/// The `color_primaries` that Table 5 defines, 0 and 2 "Unknown/unspecified" among them; the others are reserved.
pub(super) const PRIMARIES: [u8; 8] = [0, 1, 2, 5, 6, 9, 11, 12];
/// The `transfer_characteristic` values that section 5.1.1 defines, 0 and 2 "unknown/unspecified" among them; "All
/// other values are reserved".
pub(super) const TRANSFER_CHARACTERISTICS: [u8; 5] = [0, 1, 2, 16, 18];
/// The `matrix_coefficients` that Table 6 defines, 0 and 2 "Unknown/unspecified" among them; the others are reserved.
pub(super) const MATRIX_COEFFICIENTS: [u8; 5] = [0, 1, 2, 6, 9];
/// The `bitstream_version` 0, whose frames are 4:2:2 without alpha (section 6.1.1).
pub(super) const FIRST_VERSION: u8 = 0;
/// `chroma_format` 2, 4:2:2 sampling (Table 1).
pub(super) const CHROMA_422: u8 = 2;
/// `chroma_format` 3, 4:4:4 sampling (Table 1).
pub(super) const CHROMA_444: u8 = 3;
/// `interlace_mode` 0, a progressive frame (Table 2).
pub(super) const PROGRESSIVE: u8 = 0;
/// `interlace_mode` 1, an interlaced frame whose first picture is the top field (Table 2).
pub(super) const TOP_FIELD_FIRST: u8 = 1;
/// `interlace_mode` 2, an interlaced frame whose second picture is the top field (Table 2).
pub(super) const BOTTOM_FIELD_FIRST: u8 = 2;
/// `aspect_ratio_information` 1, square pixels (Table 3).
pub(super) const SQUARE_PIXELS: u8 = 1;
/// The image aspect ratios of `aspect_ratio_information` 2 and 3, width over height (Table 3).
pub(super) const IMAGE_ASPECT_RATIOS: [(u8, i64, u64); 2] = [(2, 4, 3), (3, 16, 9)];
/// The frame rates of `frame_rate_code` 1 to 11, in frames per second as numerator and denominator (Table 4).
pub(super) const FRAME_RATES: [(i64, u64); 11] = [
  (24_000, 1001),
  (24, 1),
  (25, 1),
  (30_000, 1001),
  (30, 1),
  (50, 1),
  (60_000, 1001),
  (60, 1),
  (100, 1),
  (120_000, 1001),
  (120, 1),
];
/// `alpha_channel_type` 0, no alpha; 1 and 2, the largest defined, are 8-bit and 16-bit integral alpha (Table 7).
pub(super) const NO_ALPHA: u8 = 0;
/// The largest `alpha_channel_type` that Table 7 defines.
pub(super) const LARGEST_ALPHA: u8 = 2;

/// A frame whose width or height is 0, which holds no picture.
pub(super) const SIZE: CodecFinding = CodecFinding::Warning(
  "prores.size",
  "the ProRes frame's width or height is 0, so it gives no size",
);
/// A reserved `chroma_format`, or 4:4:4 in a frame of `bitstream_version` 0, which "will be 2" there (section 6.1.1).
pub(super) const CHROMA_FORMAT: CodecFinding = CodecFinding::Warning(
  "prores.chroma_format",
  "the ProRes chroma_format is reserved, or not 4:2:2 in a frame of version 0, so it gives no chroma format",
);
/// The reserved `interlace_mode` 3.
pub(super) const INTERLACE_MODE: CodecFinding = CodecFinding::Warning(
  "prores.interlace_mode",
  "the ProRes interlace_mode is reserved, so it gives no scan type",
);
/// A reserved `aspect_ratio_information`, 4 to 15.
pub(super) const ASPECT_RATIO_INFORMATION: CodecFinding = CodecFinding::Warning(
  "prores.aspect_ratio_information",
  "the ProRes aspect_ratio_information is reserved, so it gives no aspect ratio",
);
/// A reserved `frame_rate_code`, 12 to 15.
pub(super) const FRAME_RATE_CODE: CodecFinding = CodecFinding::Warning(
  "prores.frame_rate_code",
  "the ProRes frame_rate_code is reserved, so it gives no frame rate",
);
/// A color code point that RDD 36 reserves: Tables 5 and 6 and section 5.1.1's `transfer_characteristic`.
pub(super) const COLOR: CodecFinding = CodecFinding::Warning(
  "prores.color",
  "a ProRes color code point is reserved, so it gives no such component",
);
/// A reserved `alpha_channel_type`, or alpha in a frame of `bitstream_version` 0, whose value "will be 0" there
/// (section 6.1.1).
pub(super) const ALPHA_CHANNEL_TYPE: CodecFinding = CodecFinding::Warning(
  "prores.alpha_channel_type",
  "the ProRes alpha_channel_type is reserved, or not 0 in a frame of version 0, so it gives no alpha",
);
