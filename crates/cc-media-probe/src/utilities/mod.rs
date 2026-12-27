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

//! Helpers that several modules of the library use: checked arithmetic, exact conversions, hexadecimal text, the
//! readers of bytes and bits that parsers share, CRC-32 checksums, text decoding, inflating, and the skip over a
//! leading ID3v2 tag (plan section 7.2).
//!
//! Hexadecimal text is the form of bytes in the report (`json-output.md` section 5.6), so it is compiled with the
//! `serde` feature, and the exact form of a path uses it too, on a platform that has one (`api.md` section 6.15).
//! Repository builds and fuzzing compile its bytes for the toy report's raw codec code too; every build compiles the
//! conversions between sizes and positions, which the input layer and detection use from plan Phase 3, task 18. They
//! compile the readers and the checksums too, whose callers until a format of the published build reads with them are the toy
//! format's walker and codec and the readers' fuzzing entry point, as the maintainer chose on 2026-11-30.
//!
//! The exact fractions, whose parts are naturals of any width, and the four-character codes are compiled in
//! repository builds and fuzzing, whose callers are the toy report and the values' fuzzing entry point until a format
//! of the published build uses them, as the maintainer chose for plan Phase 3, task 10; the naturals are compiled with
//! the `serde` feature too, since the strict reader checks with them that an exact value read back is reduced.
//!
//! Text decoding is compiled in repository builds and fuzzing, whose callers are the toy format's walker, which decodes
//! its titles, and the values' fuzzing entry point until a format of the published build decodes text, as the
//! maintainer chose for plan Phase 3, task 12, on 2026-11-30; its decoders and the byte-order marks are compiled with
//! the `serde` feature too, since the strict reader checks with them that an undecoded text read back does not decode,
//! as the review of that task asked. The byte-order marks of UTF-8 and UTF-16 and the width of a UTF-16 code unit are
//! compiled in every build, since detection's text rules read them from plan Phase 3, task 18
//! (`docs/design/detection.md` section 3).
//!
//! Inflating is compiled with the `zlib` feature in repository builds and fuzzing, whose caller is the toy walker,
//! which inflates the stream declarations of a compressed element, until a format of the published build inflates, as
//! the maintainer chose for plan Phase 3, task 14, on 2026-12-01.
//!
//! The ID3v2 header's reader is compiled in every build, since detection reads a leading tag's header from plan Phase
//! 3, task 18 (`docs/design/detection.md` section 5.4). The skip over the tag, which reads through the input layer,
//! is compiled in repository builds and fuzzing, whose caller is the ID3v2 skip's fuzzing entry point until FLAC skips
//! a tag in plan Phase 9, as the maintainer chose for task 15 on 2026-12-01.

pub(crate) mod ac3;
pub(crate) mod av1;
mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod crc32;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod decimal;
pub(crate) mod dts;
pub(crate) mod ebml;
mod exact_float;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod exact_fraction;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod four_character_code;
mod greatest_common_divisor;
#[cfg(any(
  feature = "serde",
  fuzzing,
  cc_media_probe_repository,
  unix,
  windows,
  target_os = "wasi",
  target_os = "hermit",
  target_os = "solid_asp3",
  target_os = "xous"
))]
mod hexadecimal;
mod id3v2_skip;
#[cfg(all(feature = "zlib", any(fuzzing, cc_media_probe_repository)))]
mod inflate;
pub(crate) mod mpeg_audio;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod natural;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod readers;
mod text;
pub(crate) mod truehd;
mod widths;

#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use crc32::{Crc32, Crc32Parameters, EBML_CRC, FFV1_CRC, OGG_CRC};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use decimal::{decimal, decimal_length};
pub(crate) use exact_float::{signed_to_float, unsigned_to_float};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use exact_fraction::ExactFraction;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use four_character_code::FourCharacterCode;
pub(crate) use greatest_common_divisor::greatest_common_divisor;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use hexadecimal::{decode_bytes, encode_bytes};
#[cfg(any(
  feature = "serde",
  unix,
  windows,
  target_os = "wasi",
  target_os = "hermit",
  target_os = "solid_asp3",
  target_os = "xous"
))]
pub(crate) use hexadecimal::{decode_units, encode};
pub(crate) use id3v2_skip::{ID3V2_HEADER_LENGTH, Id3v2Header};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use id3v2_skip::{Id3v2Ending, LeadingId3v2, id3v2_ending, leading_id3v2};
#[cfg(all(feature = "zlib", any(fuzzing, cc_media_probe_repository)))]
pub(crate) use inflate::{Inflater, Inflation, ZLIB_HEADER_LENGTH};
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use natural::Natural;
#[cfg(feature = "serde")]
pub(crate) use natural::Uncounted;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use natural::{EXACT_DIGITS_BOUND_BITS, LimbSource};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use readers::{
  BitOrder, BitReader, BitRemainder, ByteReader, FOUR_CHARACTER_CODE_LENGTH, FieldOrder, FixedPoint,
  LeastSignificantFirst, MAXIMUM_LEADING_ZERO_BITS, MostSignificantFirst, ReadError,
};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use text::{Decoding, TextFinding, decode_text, decode_undeclared};
pub(crate) use text::{
  UTF8_BYTE_ORDER_MARK, UTF16_BIG_ENDIAN_BYTE_ORDER_MARK, UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK, UTF16_UNIT_LENGTH,
};
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use text::{byte_order_mark, decodes};
pub(crate) use widths::{narrow, widen};
