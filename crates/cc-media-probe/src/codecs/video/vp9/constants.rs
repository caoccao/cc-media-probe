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

//! VP9 Bitstream & Decoding Process Specification v0.7, sections 6.2 and 7.2: the values of a frame's uncompressed
//! header that its reader checks, the color spaces' matrices, the continuation charge of its reader, and the findings
//! of its mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the VP9 reader (plan section 7.4): its header's fields with those of a `vpcC` box.
pub(crate) const CONTINUATION_SIZE: usize = 88;
/// `frame_marker`, which "shall be equal to 2".
pub(super) const FRAME_MARKER: u32 = 2;
/// `frame_sync_code`: `frame_sync_byte_0` to `frame_sync_byte_2`, 0x49, 0x83 and 0x42 (section 7.2.1).
pub(super) const FRAME_SYNCHRONIZATION_CODE: u32 = 0x49_83_42;
/// `CS_RESERVED`, the `color_space` that section 7.2.2 reserves.
pub(super) const RESERVED_COLOR_SPACE: u8 = 6;
/// The ITU-T H.273 `MatrixCoefficients` of each `color_space` that names one standard's matrix, the maintainer's
/// choice at plan Phase 4, task 6: `CS_BT_601` and `CS_SMPTE_170` give 6, `CS_BT_709` 1, `CS_SMPTE_240` 7 and `CS_RGB`
/// the identity matrix 0. `CS_UNKNOWN`, `CS_RESERVED` and `CS_BT_2020`, whose constant or nonconstant luminance VP9
/// leaves open, give none.
pub(super) const COLOR_SPACE_MATRICES: &[(u8, u8)] = &[(1, 6), (2, 1), (3, 6), (4, 7), (7, 0)];
/// `CS_BT_601`, which an intra-only frame of profile 0 implies without a color configuration.
pub(super) const IMPLIED_COLOR_SPACE: u8 = 1;
/// The bits of a profile of 12 bits where `ten_or_twelve_bit` is set.
pub(super) const TWELVE_BITS: u64 = 12;
/// The bits of a profile of 10 bits where `ten_or_twelve_bit` is clear.
pub(super) const TEN_BITS: u64 = 10;

/// A `reserved_zero` bit that is not 0.
pub(super) const RESERVED: CodecFinding = CodecFinding::Warning(
  "vp9.reserved_zero",
  "reserved bits of the VP9 uncompressed header are not 0",
);
/// `CS_RESERVED`.
pub(super) const COLOR_SPACE: CodecFinding =
  CodecFinding::Warning("vp9.color_space", "the VP9 color space is reserved");
/// `CS_RGB` in profile 0 or 2, which section 7.2.2 forbids.
pub(super) const COLOR_SPACE_PROFILE: CodecFinding = CodecFinding::Warning(
  "vp9.color_space_profile",
  "the VP9 color space sRGB is not allowed in profiles 0 and 2, so it gives no color or chroma format",
);
/// 4:2:0 in profile 1 or 3, which section 7.2.2 forbids.
pub(super) const SUBSAMPLING: CodecFinding = CodecFinding::Warning(
  "vp9.subsampling",
  "the VP9 profiles 1 and 3 do not allow 4:2:0 chroma, so the subsampling gives no chroma format",
);
