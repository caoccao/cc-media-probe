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

//! The values and findings that the video codecs' mappings share.

use crate::codecs::CodecFinding;

pub(super) use crate::details::vp9::constants::{EIGHT_BITS, TEN_BITS, TWELVE_BITS};

/// The first value that a field of the VP and AV1 codecs strings, "double-digit decimals", cannot express (VP Codec
/// ISO Media File Format Binding v1.0, "Codecs Parameter String"; `aom-av1-isobmff` 5).
pub(super) const TWO_DIGIT_LIMIT: u8 = 100;
/// The ITU-T H.273 `MatrixCoefficients` of the identity matrix, 0, which allows no chroma subsampling (`itu-t-h-273`
/// Table 4; VP Codec ISO Media File Format Binding v1.0, "0 (RGB)"; AV1 specification, section 6.4.2).
pub(super) const IDENTITY_MATRIX: u8 = 0;

/// An ITU-T H.273 code point that its table reserves "for future use", kept as stated (plan Phase 3, task 10).
pub(super) const RESERVED_CODE_POINT: CodecFinding = CodecFinding::Warning(
  "color.reserved_code_point",
  "a color code point is reserved by ITU-T H.273 and kept as stated",
);
