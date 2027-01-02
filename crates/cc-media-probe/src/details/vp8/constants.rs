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

//! The widths and values of a VP8 key frame's uncompressed data chunk (RFC 6386 section 9.1) that its details' rules
//! and its reader check.

/// The frame type of a key frame (RFC 6386 section 9.1: "0 for key frames, 1 for interframes").
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const KEY_FRAME: u8 = 0;
/// The largest `version` that RFC 6386 section 9.1 defines; later ones "may be defined for future variants".
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_VERSION: u8 = 3;
/// The bits of the frame type.
pub(crate) const FRAME_TYPE_BITS: u32 = 1;
/// The bits of `version`.
pub(crate) const VERSION_BITS: u32 = 3;
/// The bits of `first_part_size`.
pub(crate) const FIRST_PARTITION_SIZE_BITS: u32 = 19;
/// The bits of the key frame's `width` and `height`.
pub(crate) const DIMENSION_BITS: u32 = 14;
/// The bits of `horizontal_scale` and `vertical_scale`.
pub(crate) const SCALE_BITS: u32 = 2;
