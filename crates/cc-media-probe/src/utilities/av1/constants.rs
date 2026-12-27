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

//! The constants of the OBU syntax that detection and the codec header share, each with the section of the AV1
//! Bitstream & Decoding Process Specification, version 1.0.0 with Errata 1, that defines it.

/// The bits of `obu_type` (section 5.3.2).
pub(crate) const OBU_TYPE_BITS: u32 = 4;
/// `OBU_SEQUENCE_HEADER` (section 6.2.2).
pub(crate) const OBU_SEQUENCE_HEADER: u32 = 1;
/// `OBU_TEMPORAL_DELIMITER`.
pub(crate) const OBU_TEMPORAL_DELIMITER: u32 = 2;
/// The frame headers, tile groups, frames, redundant frame headers and tile lists, none of which precedes the first
/// sequence header of a temporal unit that holds one (section 7.5).
pub(crate) const OBU_FRAME_TYPES: &[u32] = &[3, 4, 6, 7, 8];
/// The bits of `extension_header_reserved_3bits` (section 5.3.3).
pub(crate) const OBU_EXTENSION_RESERVED_BITS: u32 = 3;
/// The most bytes of `leb128()` (section 4.10.5).
pub(crate) const LARGEST_SIZE_BYTES: usize = 8;
/// The bits of a `leb128()` byte that hold the value.
pub(crate) const SIZE_VALUE_BITS: u32 = 7;
/// The bit of a `leb128()` byte that says more follow.
pub(crate) const SIZE_CONTINUES: u8 = 0x80;
/// The largest value of `leb128()`, `(1 << 32) - 1` (section 4.10.5), whatever its bytes.
pub(crate) const LARGEST_SIZE_VALUE: u64 = 4_294_967_295;
