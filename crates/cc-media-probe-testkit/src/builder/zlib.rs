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

//! zlib streams (RFC 1950) whose DEFLATE data (RFC 1951) are stored blocks, which hold their bytes unchanged (RFC 1951
//! section 3.2.4), each of at most 65,535 bytes, followed by the Adler-32 of the data (RFC 1950 section 2.2), as the
//! maintainer chose at plan Phase 3, task 14, on 2026-12-01: a fixture's compressed bytes then follow from the
//! specifications alone, and the kit depends on no library (plan section 7.1). The library's own tests compress with
//! its inflater's crate where they need Huffman-coded data.

use super::constants::{
  ADLER_BASE, ADLER_SHIFT, DEFLATE_METHOD, FINAL_STORED_BLOCK, HEADER_CHECK_DIVISOR, LARGEST_COMPRESSION_INFORMATION,
  LARGEST_NIBBLE, LARGEST_STORED_BLOCK, STORED_BLOCK, ZLIB_BITS_PER_NIBBLE,
};

/// The Adler-32 of `data`: two sums of its bytes modulo 65,521, `s1` of the bytes from 1 and `s2` of each `s1` from
/// 0, as `s2 * 65536 + s1` (RFC 1950 section 2.2).
///
/// ```
/// use cc_media_probe_testkit::builder::adler32;
///
/// assert_eq!(adler32(b""), 1);
/// assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
/// ```
#[must_use]
pub fn adler32(data: &[u8]) -> u32 {
  let (mut first, mut second) = (1_u32, 0_u32);
  for byte in data {
    first = first.saturating_add(u32::from(*byte)) % ADLER_BASE;
    second = second.saturating_add(first) % ADLER_BASE;
  }
  second.wrapping_shl(ADLER_SHIFT) | first
}

/// The zlib stream of `data` in stored blocks, with the largest window, 32 KiB.
///
/// ```
/// use cc_media_probe_testkit::builder::zlib_stored;
///
/// assert_eq!(
///     zlib_stored(b"toy"),
///     [0x78, 0x01, 0x01, 0x03, 0x00, 0xfc, 0xff, b't', b'o', b'y', 0x02, 0xb6, 0x01, 0x5d]
/// );
/// ```
#[must_use]
pub fn zlib_stored(data: &[u8]) -> Vec<u8> {
  zlib_stored_with_window(data, LARGEST_COMPRESSION_INFORMATION)
}

/// The zlib stream of `data` in stored blocks, whose header states the window of `compression_information`, `CINFO`,
/// the base-2 logarithm of its size minus eight (RFC 1950 section 2.2), with no preset dictionary and the fastest
/// level, whose `FCHECK` makes `CMF * 256 + FLG` a multiple of 31. A value above 7, which no reader of this version
/// of RFC 1950 accepts, is written as given up to 15, the largest that the four bits of `CINFO` hold, and as 15
/// beyond, so that every value above 7 gives a header that a reader refuses, as the review of plan Phase 3, task 14,
/// asked, which read 16 written as 0, the window of 256 bytes.
///
/// ```
/// use cc_media_probe_testkit::builder::zlib_stored_with_window;
///
/// // a window of 256 bytes
/// assert_eq!(&zlib_stored_with_window(b"", 0)[..2], [0x08, 0x1d]);
/// // CINFO 8, beyond this version of RFC 1950, and 15 for every value from 15 on
/// assert_eq!(&zlib_stored_with_window(b"", 8)[..2], [0x88, 0x1c]);
/// assert_eq!(&zlib_stored_with_window(b"", 16)[..2], [0xf8, 0x00]);
/// assert_eq!(zlib_stored_with_window(b"", u8::MAX), zlib_stored_with_window(b"", 15));
/// ```
#[must_use]
pub fn zlib_stored_with_window(data: &[u8], compression_information: u8) -> Vec<u8> {
  // CMF: CM in bits 0 to 3, CINFO in bits 4 to 7 (RFC 1950 section 2.2)
  let information = compression_information.min(LARGEST_NIBBLE);
  let method_and_information = information.wrapping_shl(ZLIB_BITS_PER_NIBBLE) | DEFLATE_METHOD;
  let remainder = u16::from_be_bytes([method_and_information, 0]) % HEADER_CHECK_DIVISOR;
  // FLG: FCHECK in bits 0 to 4, FDICT and FLEVEL 0 (RFC 1950 section 2.2)
  let flags = u8::try_from(HEADER_CHECK_DIVISOR.saturating_sub(remainder) % HEADER_CHECK_DIVISOR).unwrap_or_default();
  let mut stream = vec![method_and_information, flags];
  let mut blocks = data.chunks(LARGEST_STORED_BLOCK).peekable();
  if blocks.peek().is_none() {
    stored_block(&mut stream, &[], true);
  }
  while let Some(block) = blocks.next() {
    stored_block(&mut stream, block, blocks.peek().is_none());
  }
  stream.extend_from_slice(&adler32(data).to_be_bytes());
  stream
}

/// Writes one stored block of `data`: `BFINAL` and `BTYPE` 00 in the first three bits of a byte, the rest of which
/// is ignored, then `LEN` and `NLEN`, its one's complement, least-significant byte first, and the bytes (RFC 1951
/// sections 3.1.1, 3.2.3 and 3.2.4).
fn stored_block(stream: &mut Vec<u8>, data: &[u8], last: bool) {
  stream.push(if last { FINAL_STORED_BLOCK } else { STORED_BLOCK });
  let length = u16::try_from(data.len()).unwrap_or(u16::MAX);
  stream.extend_from_slice(&length.to_le_bytes());
  stream.extend_from_slice(&(!length).to_le_bytes());
  stream.extend_from_slice(data);
}
