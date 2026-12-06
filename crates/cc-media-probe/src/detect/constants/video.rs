/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The constants of the video rules, each with the section of its source.

/// `sequence_header_code` (H.262, section 6.3.3).
pub(crate) const MPEG_VIDEO_SEQUENCE_HEADER: &[u8] = &[0x00, 0x00, 0x01, 0xB3];
/// The bytes of the sequence header after its code, to the marker bit.
pub(crate) const MPEG_VIDEO_HEADER_LENGTH: usize = 7;
/// The bits of `horizontal_size_value` and of `vertical_size_value`.
pub(crate) const SIZE_BITS: u32 = 12;
/// The bits of `aspect_ratio_information`.
pub(crate) const ASPECT_BITS: u32 = 4;
/// The largest aspect code that one of the two standards defines: MPEG-1's 14 (`iso-iec-11172-2.md`, section 2).
pub(crate) const LARGEST_ASPECT: u32 = 14;
/// The bits of `frame_rate_code`.
pub(crate) const FRAME_RATE_BITS: u32 = 4;
/// The largest defined `frame_rate_code` (table 6-4).
pub(crate) const LARGEST_FRAME_RATE: u32 = 8;
/// The bits of `bit_rate_value`.
pub(crate) const BIT_RATE_BITS: u32 = 18;

/// The start code and suffix of a VC-1 sequence header (SMPTE ST 421, annex E.5, table 256).
pub(crate) const VC1_SEQUENCE_HEADER: &[u8] = &[0x00, 0x00, 0x01, 0x0F];
/// The bytes of the sequence header's first fields.
pub(crate) const VC1_HEADER_LENGTH: usize = 1;
/// The bits of `PROFILE` (section 6.1.1).
pub(crate) const PROFILE_BITS: u32 = 2;
/// The advanced profile.
pub(crate) const VC1_ADVANCED_PROFILE: u32 = 3;
/// The bits of `LEVEL` (section 6.1.2).
pub(crate) const LEVEL_BITS: u32 = 3;
/// The largest level that is not reserved (table 4).
pub(crate) const LARGEST_LEVEL: u32 = 4;
/// The bits of `COLORDIFF_FORMAT` (section 6.1.3).
pub(crate) const COLOR_FORMAT_BITS: u32 = 2;
/// The 4:2:0 format, the only one permitted (table 5).
pub(crate) const VC1_COLOR_FORMAT: u32 = 1;

/// The parse info prefix "BBCD" (SMPTE ST 2042-1, section 10.5.1).
pub(crate) const DIRAC_PREFIX: &[u8] = b"BBCD";
/// The parse code of a sequence header (section 10.5.2).
pub(crate) const DIRAC_SEQUENCE_HEADER: &[u8] = &[0x00];
