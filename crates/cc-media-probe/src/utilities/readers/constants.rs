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

//! The constants of the readers.

/// The bytes of a four-character code, such as the box type of ISO/IEC 14496-12:2015, clause 4.2, or a toy element's
/// code.
pub const FOUR_CHARACTER_CODE_LENGTH: usize = 4;

/// `emulation_prevention_three_byte`, "a byte equal to 0x03" (ITU-T H.264 clause 7.4.1; ITU-T H.265 clause 7.4.2.1).
pub const EMULATION_PREVENTION_THREE_BYTE: u8 = 0x03;

/// The largest byte that may follow an emulation prevention byte: "any four-byte sequence that starts with 0x000003
/// other than the following sequences shall not occur at any byte-aligned position: 0x00000300, 0x00000301,
/// 0x00000302, 0x00000303" (ITU-T H.264 clause 7.4.1; ITU-T H.265 clause 7.4.2.1).
pub const LARGEST_ESCAPED_BYTE: u8 = 0x03;

/// The zero bytes in a row before an emulation prevention byte: the `0x0000` of `next_bits( 24 ) = = 0x000003` in the
/// NAL unit syntax (ITU-T H.264 clause 7.3.1; ITU-T H.265 clause 7.3.1.1).
pub const ESCAPING_ZERO_BYTES: u8 = 2;

/// The bytes of the shortest sequences that a NAL unit may not hold: "Within the NAL unit, the following three-byte
/// sequences shall not occur at any byte-aligned position", 0x000000, 0x000001 and 0x000002 (ITU-T H.264 clause
/// 7.4.1; ITU-T H.265 clause 7.4.2.1).
pub const FORBIDDEN_SEQUENCE_LENGTH: u8 = 3;

/// The most leading zero bits of an Exp-Golomb code that a syntax element takes: 31, which give codeNum values up to
/// 2^32 − 2 (ITU-T H.264 equation 9-2), the largest value of an element such as `pan_scan_rect_id`, "in the range of
/// 0 to 2^32 − 2, inclusive" (ITU-T H.264 clause D.2.4).
pub const MAXIMUM_LEADING_ZERO_BITS: u32 = 31;
