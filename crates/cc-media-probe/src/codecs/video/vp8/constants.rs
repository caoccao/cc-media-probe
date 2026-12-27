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

//! RFC 6386 sections 9.1 and 19.1: the lengths and values of a VP8 frame's uncompressed data chunk, the continuation
//! charge of its reader, and the findings of its mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the VP8 reader (plan section 7.4): its header's fields with those of a `vpcC` box.
pub(crate) const CONTINUATION_SIZE: usize = 80;
/// The bytes of the frame tag, a 24-bit little-endian word.
pub(super) const TAG_LENGTH: usize = 3;
/// The bytes of a key frame's uncompressed data chunk: the frame tag, the start code and the two size codes.
pub(super) const KEY_FRAME_CHUNK_LENGTH: usize = 10;
/// The start code of a key frame, "0x9d012a", as the bytes 0x9D, 0x01, 0x2A in that order (section 9.1).
pub(super) const START_CODE: &[u8] = &[0x9d, 0x01, 0x2a];
/// The bytes of each of a key frame's size codes, a 16-bit little-endian word of a dimension and its scale.
pub(super) const SIZE_CODE_LENGTH: usize = 2;
/// The bits of `show_frame`.
pub(super) const SHOW_FRAME_BITS: u32 = 1;

/// A key frame of width 0, which holds no picture.
pub(super) const WIDTH: CodecFinding =
  CodecFinding::Warning("vp8.width", "the VP8 key frame's width is 0, so it gives no size");
/// A key frame of height 0.
pub(super) const HEIGHT: CodecFinding =
  CodecFinding::Warning("vp8.height", "the VP8 key frame's height is 0, so it gives no size");
