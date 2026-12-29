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

//! The constants of the CRC-32 checksums.

use super::parameters::Crc32Parameters;
use crate::utilities::BitOrder;

/// The generator polynomial, x^32 + x^26 + x^23 + x^22 + x^16 + x^12 + x^11 + x^10 + x^8 + x^7 + x^5 + x^4 + x^2 + x + 1
/// without its x^32 term (RFC 2083 section 3.4), the `0x04c11db7` of RFC 3533 section 6 and of the Ogg framing
/// document.
pub const GENERATOR_POLYNOMIAL: u32 = 0x04c1_1db7;

/// The register's highest bit, the coefficient of x^31 in the direct algorithm.
pub const HIGHEST_BIT: u32 = 0x8000_0000;

/// The entries of a table, one for each value of a byte.
pub const TABLE_LENGTH: usize = 256;

/// The CRC of an EBML CRC-32 element: "the IEEE-CRC-32 algorithm as used in the [ISO3309] standard and in Section
/// 8.1.1.6.2 of [ITU.V42], with initial value of 0xFFFFFFFF", computed on a little-endian bytestream (RFC 8794 section
/// 11.3.1). Its parameters are those of RFC 2083 section 3.4: the register "initialized to all 1's", each byte
/// "processed from the least significant bit (1) to the most significant bit (128)", and the register "inverted" at
/// the end.
pub static EBML_CRC: Crc32Parameters = Crc32Parameters::new(BitOrder::LeastSignificantFirst, u32::MAX, u32::MAX);

/// The CRC of an Ogg page (RFC 3533 section 6): the "direct algorithm, initial val and final XOR = 0" (the Ogg
/// framing document, "page checksum"), each byte taken most significant bit first.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub static OGG_CRC: Crc32Parameters = Crc32Parameters::new(BitOrder::MostSignificantFirst, 0, 0);

/// The CRC of FFV1's configuration record and slices: "the standard IEEE CRC polynomial (0x104C11DB7) with initial value 0,
/// without pre-inversion, and without post-inversion" (RFC 9043 section 4.9.3), each byte taken most significant bit
/// first, the parameters of the Ogg page's CRC.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub static FFV1_CRC: Crc32Parameters = Crc32Parameters::new(BitOrder::MostSignificantFirst, 0, 0);
