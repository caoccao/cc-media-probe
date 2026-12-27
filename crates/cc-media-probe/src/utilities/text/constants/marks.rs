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

//! The byte-order marks of the Unicode encoding schemes, which a format looks for where its rules allow one (plan
//! Phase 3, task 12).

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
use crate::model::TextEncoding;

/// The byte-order mark of the UTF-8 encoding scheme, U+FEFF serialized: "its presence does not affect conformance to
/// the UTF-8 encoding scheme" (the Unicode Standard 18.0.0, section 3.10, D95; RFC 3629 section 6). A format whose
/// rules allow one asks for it, as the WHATWG Encoding Standard's "UTF-8 decode" reads three bytes `EF BB BF` and does
/// "nothing with those bytes" before it decodes the rest (section 6); the decoder itself keeps U+FEFF as a character.
pub const UTF8_BYTE_ORDER_MARK: [u8; 3] = [0xef, 0xbb, 0xbf];
/// The byte-order mark of big-endian UTF-16, `<FE FF>` (the Unicode Standard 18.0.0, section 3.10, D98; RFC 2781
/// section 3.2).
pub const UTF16_BIG_ENDIAN_BYTE_ORDER_MARK: [u8; 2] = [0xfe, 0xff];
/// The byte-order mark of little-endian UTF-16, `<FF FE>` (the Unicode Standard 18.0.0, section 3.10, D98; RFC 2781
/// section 3.2).
pub const UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK: [u8; 2] = [0xff, 0xfe];
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
/// The byte-order mark of big-endian UTF-32, `<00 00 FE FF>` (the Unicode Standard 18.0.0, section 3.10, D101).
pub const UTF32_BIG_ENDIAN_BYTE_ORDER_MARK: [u8; 4] = [0x00, 0x00, 0xfe, 0xff];
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
/// The byte-order mark of little-endian UTF-32, `<FF FE 00 00>` (the Unicode Standard 18.0.0, section 3.10, D101),
/// which begins with the little-endian mark of UTF-16, so it is looked for first where a field allows both.
pub const UTF32_LITTLE_ENDIAN_BYTE_ORDER_MARK: [u8; 4] = [0xff, 0xfe, 0x00, 0x00];

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
/// The five byte-order marks with the encodings that they name, the marks of UTF-32 before those of UTF-16, so that
/// the first of a field's encodings that a text begins with is the longest (the Unicode Standard 18.0.0, section
/// 3.10, D98 and D101).
pub const BYTE_ORDER_MARKS: [(&[u8], TextEncoding); 5] = [
  (&UTF32_LITTLE_ENDIAN_BYTE_ORDER_MARK, TextEncoding::Utf32LittleEndian),
  (&UTF32_BIG_ENDIAN_BYTE_ORDER_MARK, TextEncoding::Utf32BigEndian),
  (&UTF8_BYTE_ORDER_MARK, TextEncoding::Utf8),
  (&UTF16_BIG_ENDIAN_BYTE_ORDER_MARK, TextEncoding::Utf16BigEndian),
  (&UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK, TextEncoding::Utf16LittleEndian),
];
