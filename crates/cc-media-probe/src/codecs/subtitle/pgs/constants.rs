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

//! `thescorpius-pgs`: the segments of a PGS stream and the values of a presentation composition segment, the
//! continuation charge of its reader, and the findings of its mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the PGS reader (plan section 7.4): its fields and the place of its walk.
pub(super) const CHARGE: usize = 56;
/// The `Magic Number` that begins each segment of a file, "PG" (the introduction's table of the segment header).
pub(super) const MAGIC: &[u8] = b"PG";
/// The bytes of `PTS` and `DTS` after it, which the reader does not keep.
pub(super) const TIMESTAMPS: usize = 8;
/// The `Segment Type` of a palette definition, an object definition, a presentation composition, a window definition
/// and an end of display set segment, the five of the description.
pub(super) const SEGMENT_TYPES: [u8; 5] = [0x14, 0x15, PRESENTATION_COMPOSITION, 0x17, END_OF_DISPLAY_SET];
/// The `Segment Type` of the presentation composition segment, PCS.
pub(super) const PRESENTATION_COMPOSITION: u8 = 0x16;
/// The `Segment Type` of the end of display set segment, which "always has a segment size of zero" ("End Segment").
pub(super) const END_OF_DISPLAY_SET: u8 = 0x80;
/// The bytes of a presentation composition segment before its composition objects.
pub(super) const COMPOSITION_LENGTH: usize = 11;
/// The bytes of a composition object that is not cropped: its identifiers, its flag and its position.
pub(super) const OBJECT_LENGTH: usize = 8;
/// The bytes of a cropped composition object, whose cropping rectangle follows.
pub(super) const CROPPED_OBJECT_LENGTH: usize = 16;
/// The allowed values of `Composition State`: normal, acquisition point and epoch start.
pub(super) const COMPOSITION_STATES: [u8; 3] = [0x00, 0x40, 0x80];
/// The allowed values of `Palette Update Flag`, false and true.
pub(super) const PALETTE_UPDATE_FLAGS: [u8; 2] = [0x00, 0x80];

/// A video of no width or no height.
pub(super) const VIDEO_SIZE: CodecFinding = CodecFinding::Warning(
  "pgs.video_size",
  "the PGS composition's video width or height is 0, so it gives no canvas",
);
/// A composition state that the description does not list.
pub(super) const COMPOSITION_STATE: CodecFinding = CodecFinding::Warning(
  "pgs.composition_state",
  "the PGS composition state is not normal, an acquisition point or an epoch start",
);
/// A palette update flag that is neither false nor true.
pub(super) const PALETTE_UPDATE_FLAG: CodecFinding = CodecFinding::Warning(
  "pgs.palette_update_flag",
  "the PGS palette update flag is neither 0x00 nor 0x80",
);
