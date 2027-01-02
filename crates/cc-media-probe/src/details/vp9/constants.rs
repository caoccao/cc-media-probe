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

//! The widths and values of a VP9 frame's uncompressed header (VP9 Bitstream & Decoding Process Specification v0.7,
//! sections 6.2 and 7.2) that its details' rules and its reader check.

/// The bits of `frame_marker`, which precede every kept field.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FRAME_MARKER_BITS: u32 = 2;
/// The bits of `Profile`, from `profile_low_bit` and `profile_high_bit`.
pub(crate) const PROFILE_BITS: u32 = 2;
/// The bits of `frame_sync_code`, three bytes.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SYNCHRONIZATION_CODE_BITS: u32 = 24;
/// The bits of `reset_frame_context`.
pub(crate) const RESET_FRAME_CONTEXT_BITS: u32 = 2;
/// The bits of `color_space`.
pub(crate) const COLOR_SPACE_BITS: u32 = 3;
/// The bits of `refresh_frame_flags`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const REFRESH_FRAME_FLAGS_BITS: u32 = 8;
/// The bits of each dimension less 1 of `frame_size()` and `render_size()`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const DIMENSION_BITS: u32 = 16;
/// The profile whose header holds a `reserved_zero` bit after its profile bits, the last of the four.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RESERVED_PROFILE: u8 = 3;
/// The first profile of 10 or 12 bits, whose color configuration reads `ten_or_twelve_bit`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FIRST_HIGH_DEPTH_PROFILE: u8 = 2;
/// `KEY_FRAME`, the `frame_type` of a key frame.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const KEY_FRAME: u8 = 0;
/// `CS_RGB`, the `color_space` of sRGB, which reads no `color_range` and implies the full swing.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RGB_COLOR_SPACE: u8 = 7;

/// The ITU-T H.273 `MatrixCoefficients` of each `color_space` that names one standard's matrix, the maintainer's
/// choice at plan Phase 4, task 6: `CS_BT_601` and `CS_SMPTE_170` give 6, `CS_BT_709` 1, `CS_SMPTE_240` 7 and `CS_RGB`
/// the identity matrix 0. `CS_UNKNOWN`, `CS_RESERVED` and `CS_BT_2020`, whose constant or nonconstant luminance VP9
/// leaves open, give none.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const COLOR_SPACE_MATRICES: &[(u8, u8)] = &[(1, 6), (2, 1), (3, 6), (4, 7), (7, 0)];
/// `CS_BT_601`, which an intra-only frame of profile 0 implies without a color configuration.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const IMPLIED_COLOR_SPACE: u8 = 1;
/// `CS_BT_2020` leaves the choice of luminance mode open (section 7.2.2).
#[cfg(all(feature = "serde", cc_media_probe_repository))]
pub(in crate::details) const BT_2020_COLOR_SPACE: u8 = 5;
/// The nonconstant and constant luminance matrices of BT.2020 (ITU-T H.273 Table 4).
#[cfg(all(feature = "serde", cc_media_probe_repository))]
pub(super) const BT_2020_MATRICES: [u8; 2] = [9, 10];

/// The bit depth of every VP8 stream (RFC 6386 section 2), of VP9's profiles 0 and 1 (VP9 section 7.2) and of AV1
/// without `high_bitdepth` (AV1 specification, section 5.5.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EIGHT_BITS: u8 = 8;
/// The bit depth of VP9 without `ten_or_twelve_bit` and of AV1 with `high_bitdepth` and without `twelve_bit`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TEN_BITS: u8 = 10;
/// The bit depth of VP9 with `ten_or_twelve_bit` and of AV1 with `twelve_bit`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TWELVE_BITS: u8 = 12;
