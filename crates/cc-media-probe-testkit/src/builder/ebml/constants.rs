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

//! The values of RFC 8794 that the builder writes.

/// The Element ID of `CRC-32` (section 11.3.1).
pub const CHECKSUM_IDENTIFIER: u32 = 0xBF;
/// The bits of the value in each byte of a variable-size integer (section 4.3).
pub const VALUE_BITS_PER_BYTE: u32 = 7;
/// The longest Element Data Size (section 6.1).
pub const LONGEST_SIZE: u32 = 8;
/// The generator polynomial of the CRC-32 without its x^32 term, its bits reversed, since each byte enters the register
/// from its least significant bit (RFC 2083, section 3.4 and appendix 15).
pub const REVERSED_POLYNOMIAL: u32 = 0xEDB8_8320;
