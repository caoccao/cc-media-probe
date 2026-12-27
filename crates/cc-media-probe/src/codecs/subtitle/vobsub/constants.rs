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

//! `ietf-draft-cellar-codec`, section 5.1: the continuation charge of the reader of a VobSub index text, and the
//! findings of its mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the VobSub reader (plan section 7.4): the frame size, the palette and the places of the
/// other lines.
pub(super) const CHARGE: usize = 112;

/// A frame size that is no width and height, or that has a dimension of 0.
pub(super) const FRAME_SIZE: CodecFinding = CodecFinding::Warning(
  "vobsub.size",
  "the VobSub index's size is not a width and a height above 0, so it gives no canvas",
);
/// A palette that is not 16 colors.
pub(super) const PALETTE_LINE: CodecFinding = CodecFinding::Warning(
  "vobsub.palette",
  "the VobSub index's palette is not 16 colors of six hexadecimal digits, so it is kept as text",
);
/// A line that is no comment and has no name, or that is not UTF-8.
pub(super) const LINE: CodecFinding = CodecFinding::Warning(
  "vobsub.line",
  "a line of the VobSub index has no name before a colon, or is not UTF-8, so it is left out",
);
