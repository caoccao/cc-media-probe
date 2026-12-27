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

//! The constants of a zlib stream's header (RFC 1950 section 2.2).

/// The bits of `CMF` that hold `CM`, the compression method (RFC 1950 section 2.2).
pub const COMPRESSION_METHOD_MASK: u8 = 0b0000_1111;
/// `CM` 8, "deflate", the one compression method that RFC 1950 defines (section 2.2).
pub const DEFLATE_METHOD: u8 = 8;
/// The shift of `CINFO`, the compression information, in the four high bits of `CMF` (RFC 1950 section 2.2).
pub const COMPRESSION_INFORMATION_SHIFT: u32 = 4;
/// The largest `CINFO`, a window of 32 KiB: "Values of CINFO above 7 are not allowed in this version of the
/// specification" (RFC 1950 section 2.2).
pub const MAXIMUM_COMPRESSION_INFORMATION: u8 = 7;
/// What `CINFO` adds to give the base-2 logarithm of the window's size: it "is the base-2 logarithm of the LZ77 window
/// size, minus eight" (RFC 1950 section 2.2).
pub const WINDOW_LOGARITHM_OFFSET: u8 = 8;
/// What `CMF * 256 + FLG` is a multiple of, which `FCHECK` sees to: "the check bits for CMF and FLG", which a
/// compliant decompressor checks (RFC 1950 sections 2.2 and 2.3).
pub const HEADER_CHECK_DIVISOR: u16 = 31;
/// `FDICT`, bit 5 of `FLG`: "a preset dictionary" follows, which no format that this library reads uses, so a
/// decompressor refuses it (RFC 1950 sections 2.2 and 2.3).
pub const PRESET_DICTIONARY_FLAG: u8 = 0b0010_0000;
/// The decompressor's state that one inflater holds.
pub const ONE_STATE: usize = 1;
/// The bytes of a zlib stream's header, `CMF` and `FLG`, with no preset dictionary (RFC 1950 section 2.2).
pub const HEADER_LENGTH: usize = 2;
