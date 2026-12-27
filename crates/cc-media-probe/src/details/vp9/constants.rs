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
pub(crate) const FRAME_MARKER_BITS: u32 = 2;
/// The bits of `Profile`, from `profile_low_bit` and `profile_high_bit`.
pub(crate) const PROFILE_BITS: u32 = 2;
/// The bits of `frame_sync_code`, three bytes.
pub(crate) const SYNCHRONIZATION_CODE_BITS: u32 = 24;
/// The bits of `reset_frame_context`.
pub(crate) const RESET_FRAME_CONTEXT_BITS: u32 = 2;
/// The bits of `color_space`.
pub(crate) const COLOR_SPACE_BITS: u32 = 3;
/// The bits of `refresh_frame_flags`.
pub(crate) const REFRESH_FRAME_FLAGS_BITS: u32 = 8;
/// The bits of each dimension less 1 of `frame_size()` and `render_size()`.
pub(crate) const DIMENSION_BITS: u32 = 16;
/// The profile whose header holds a `reserved_zero` bit after its profile bits, the last of the four.
pub(crate) const RESERVED_PROFILE: u8 = 3;
/// The first profile of 10 or 12 bits, whose color configuration reads `ten_or_twelve_bit`.
pub(crate) const FIRST_HIGH_DEPTH_PROFILE: u8 = 2;
/// `KEY_FRAME`, the `frame_type` of a key frame.
pub(crate) const KEY_FRAME: u8 = 0;
/// `CS_RGB`, the `color_space` of sRGB, which reads no `color_range` and implies the full swing.
pub(crate) const RGB_COLOR_SPACE: u8 = 7;
