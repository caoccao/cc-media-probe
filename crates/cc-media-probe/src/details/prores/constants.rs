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

//! The lengths, widths and values of a ProRes frame's header (SMPTE RDD 36, sections 5.1, 5.1.1 and 6.1.1) that its
//! details' rules and its reader check.

/// The bytes of `encoder_identifier`, a four-character code (section 5.1.1).
pub(crate) const ENCODER_IDENTIFIER_LENGTH: usize = 4;
/// The bytes of a frame before its frame header: `frame_size` and `frame_identifier`, 32 bits each (section 5.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FRAME_PREFIX_LENGTH: u32 = 8;
/// The bytes of a frame header through `bitstream_version`, which every version's header holds: `frame_header_size`,
/// a reserved byte and the version (section 5.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const VERSION_END: u16 = 4;
/// The fewest bytes of a frame: its prefix and its header through the version.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SHORTEST_FRAME: u32 = 12;
/// The bytes of a frame header of version 0 or 1 through the flags of its quantization matrices (section 5.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FIXED_HEADER_LENGTH: u16 = 20;
/// The bytes of each quantization matrix, 8 by 8 entries of 8 bits (section 5.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MATRIX_LENGTH: u16 = 64;
/// The largest `bitstream_version` that RDD 36 defines; "A decoder shall abort if it encounters a bitstream with an
/// unsupported `bitstream_version` value" (section 6.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_VERSION: u8 = 1;
/// The bits of `chroma_format`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CHROMA_FORMAT_BITS: u32 = 2;
/// The bits of `interlace_mode`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const INTERLACE_MODE_BITS: u32 = 2;
/// The bits of `aspect_ratio_information` and of `frame_rate_code`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CODE_BITS: u32 = 4;
/// The bits of `alpha_channel_type`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const ALPHA_CHANNEL_TYPE_BITS: u32 = 4;

/// The `bitstream_version` 0, whose frames are 4:2:2 without alpha (section 6.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const FIRST_VERSION: u8 = 0;
/// `chroma_format` 2, 4:2:2 sampling (Table 1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const CHROMA_422: u8 = 2;
/// `chroma_format` 3, 4:4:4 sampling (Table 1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const CHROMA_444: u8 = 3;
/// `interlace_mode` 0, a progressive frame (Table 2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const PROGRESSIVE: u8 = 0;
/// `interlace_mode` 1, an interlaced frame whose first picture is the top field (Table 2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const TOP_FIELD_FIRST: u8 = 1;
/// `interlace_mode` 2, an interlaced frame whose second picture is the top field (Table 2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const BOTTOM_FIELD_FIRST: u8 = 2;
/// `alpha_channel_type` 0, no alpha; 1 and 2, the largest defined, are 8-bit and 16-bit integral alpha (Table 7).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const NO_ALPHA: u8 = 0;
/// The largest `alpha_channel_type` that Table 7 defines.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const LARGEST_ALPHA: u8 = 2;
