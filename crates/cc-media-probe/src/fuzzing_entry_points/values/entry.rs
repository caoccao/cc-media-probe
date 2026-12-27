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

//! The entry point of the values' target (`docs/design/test-kit.md` sections 6.2 and 6.3).

use super::channels::channel_mask;
use super::codec_codes::codec_code;
use super::colors::color;
use super::constants::{
  ARITHMETIC, BCP47_TAG, CHANNEL_MASK, CODEC_CODE, COLOR, FIXED_POINT, FOUR_CHARACTER_CODE, GUID, INSTANT, ISO639_CODE,
  MATROSKA_LANGUAGE, MEDIA_TYPE, TEXT, TICKS,
};
use super::fractions::{arithmetic, fixed_point, ticks};
use super::identifiers::{four_character_code, guid};
use super::languages::{bcp47_tag, iso639_code, matroska_language};
use super::media_types::media_type;
use super::texts::text;
use super::times::instant;
use crate::fuzzing_entry_points::reached::{Parser, Reached};

/// The values' entry point. The input is one byte that names the conversion and the bytes that it converts: 0 an ISO
/// 639-2 code, 1 a BCP 47 tag, 2 a legacy Matroska language and 3 a declared media type, each as the raw bytes that a
/// file stores, UTF-8 or not, as the maintainer chose at the second review of plan Phase 3, task 10; 4 a time in ticks,
/// a signed 64-bit count and a tick's length as an unsigned 64-bit numerator and denominator; 5 two fractions, each a
/// signed 64-bit numerator and an unsigned 64-bit denominator; 6 an instant, a byte for its epoch, a byte for its unit
/// and a signed 64-bit count; 7 a channel mask, 32 bits, and a channel count, 16 bits; 8 three ITU-T H.273 code points
/// and a byte for the range; 9 a GUID's 16 bytes as stored; 10 a four-character code; 11 a fixed-point number, a signed
/// 64-bit integer and a byte for its fraction bits; 12 a text, a byte for its mode and its bytes, decoded in one of the
/// eight in-house encodings for a mode below 8, in one that the file names and no decoder reads for 8, by the guess of
/// UTF-8 and then Windows-1252 for 9, by the guess in a legacy encoding that no decoder reads for 10, and after its
/// byte-order mark for 11, each mode modulo 12; 13 a codec code, a byte for its namespace and a byte for its kind of
/// stream, each modulo their number, and the code as its container stores it, which the codec registry reads (plan
/// Phase 4, task 2), a WAVE format tag little-endian as a file stores it (`microsoft-waveformatex`), which the fourth
/// review of the task found called big-endian here; every other integer big-endian. The outcome is `converted` where
/// the conversion gave a value and `refused` where it gave none, each as its rules ask, and `mismatch` where the value,
/// or its lack, breaks a check of those rules. An input that names no conversion or whose numbers lack bytes is
/// rejected before any conversion.
#[must_use]
pub fn values(input: &[u8]) -> Reached {
  let Some((&conversion, data)) = input.split_first() else {
    return Reached::malformed_input();
  };
  let outcome = match conversion {
    ISO639_CODE => Some(iso639_code(data)),
    BCP47_TAG => Some(bcp47_tag(data)),
    MATROSKA_LANGUAGE => Some(matroska_language(data)),
    MEDIA_TYPE => Some(media_type(data)),
    TICKS => ticks(data),
    ARITHMETIC => arithmetic(data),
    INSTANT => instant(data),
    CHANNEL_MASK => channel_mask(data),
    COLOR => color(data),
    GUID => guid(data),
    FOUR_CHARACTER_CODE => four_character_code(data),
    FIXED_POINT => fixed_point(data),
    TEXT => text(data),
    CODEC_CODE => codec_code(data),
    _ => None,
  };
  outcome.map_or_else(Reached::malformed_input, |outcome| {
    Reached::at(Parser::Values, outcome, Vec::new())
  })
}
