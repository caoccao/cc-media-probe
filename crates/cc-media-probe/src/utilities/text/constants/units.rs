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

//! The widths of the code units of the Unicode encoding schemes and the half of a byte's values that a single-byte
//! index maps, which the decoders read by (plan D22).

/// The bytes of a UTF-16 code unit, 16 bits (the Unicode Standard 18.0.0, section 3.9, D91).
pub const UTF16_UNIT_LENGTH: usize = 2;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
/// The bytes of a UTF-32 code unit, 32 bits (the Unicode Standard 18.0.0, section 3.9, D90).
pub const UTF32_UNIT_LENGTH: usize = 4;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
/// The first byte that a single-byte encoding's index maps: the decoder takes "the index code point for byte − 0x80"
/// of every byte that is not ASCII (the WHATWG Encoding Standard, section 9.1).
pub const UPPER_HALF_START: u8 = 0x80;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
/// The bytes from 0x80 to 0xFF, the entries of a single-byte encoding's index (the WHATWG Encoding Standard, sections 9
/// and 9.1, "index single-byte").
pub const UPPER_HALF_LENGTH: usize = 128;
