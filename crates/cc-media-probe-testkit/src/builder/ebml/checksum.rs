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

//! The CRC-32 of the `CRC-32` element, bit by bit, apart from the library's, which looks each byte up in a table.

use super::constants::REVERSED_POLYNOMIAL;

/// The CRC-32 of `bytes` as the `CRC-32` element holds it (RFC 8794, section 11.3.1): the register starts with all of
/// its bits set, each byte enters it from its least significant bit, and the result is inverted.
///
/// ```
/// use cc_media_probe_testkit::builder::ebml::crc32;
///
/// assert_eq!(crc32(b""), 0);
/// // The IEND chunk of a PNG, which holds its type alone and has the same CRC (RFC 2083, section 3.4).
/// assert_eq!(crc32(b"IEND"), 0xAE42_6082);
/// ```
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
  let register = bytes.iter().fold(u32::MAX, |register, byte| {
    (0..u8::BITS).fold(register ^ u32::from(*byte), |register, _| {
      let polynomial = if register & 1 == 0 { 0 } else { REVERSED_POLYNOMIAL };
      register.wrapping_shr(1) ^ polynomial
    })
  });
  !register
}
