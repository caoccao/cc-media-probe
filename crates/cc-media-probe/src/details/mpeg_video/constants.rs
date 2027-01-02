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

//! The widths of the fields of an MPEG video sequence header and of its extensions (ITU-T H.262, sections 6.2.2.1 to
//! 6.2.2.5) that the details' rules and the reader check, each extension's identifier and marker bit with the field
//! that follows it.

/// The bits of `horizontal_size_value` and `vertical_size_value`.
pub(crate) const SIZE_VALUE_BITS: u32 = 12;
/// The bits of `aspect_ratio_information` and `frame_rate_code`.
pub(crate) const CODE_BITS: u32 = 4;
/// The bits of `bit_rate_value`.
pub(crate) const BIT_RATE_VALUE_BITS: u32 = 18;
/// The bits of `vbv_buffer_size_value`.
pub(crate) const BUFFER_SIZE_VALUE_BITS: u32 = 10;
/// The bits of each quantizer matrix, 64 entries of 8 bits.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MATRIX_BITS: u32 = 512;
/// The bits of `extension_start_code_identifier`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const IDENTIFIER_BITS: u32 = 4;
/// The bits of `profile_and_level_indication`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const PROFILE_AND_LEVEL_BITS: u32 = 8;
/// The bits of `chroma_format`, `horizontal_size_extension`, `vertical_size_extension`, `frame_rate_extension_n` and
/// `scalable_mode`.
pub(crate) const PAIR_BITS: u32 = 2;
/// The bits of `bit_rate_extension`.
pub(crate) const BIT_RATE_EXTENSION_BITS: u32 = 12;
/// The bits of `vbv_buffer_size_extension`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BUFFER_SIZE_EXTENSION_BITS: u32 = 8;
/// The bits of `frame_rate_extension_d`.
pub(crate) const FRAME_RATE_DENOMINATOR_BITS: u32 = 5;
/// The bits of `video_format`.
pub(crate) const VIDEO_FORMAT_BITS: u32 = 3;
/// The bits of `colour_primaries`, `transfer_characteristics` and `matrix_coefficients`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CODE_POINT_BITS: u32 = 8;
/// The bits of `display_horizontal_size` and `display_vertical_size`.
pub(crate) const DISPLAY_SIZE_BITS: u32 = 14;
/// The bits of `layer_id`.
pub(crate) const LAYER_BITS: u32 = 4;
