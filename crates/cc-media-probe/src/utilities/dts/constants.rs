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

//! The constants of DTS's synchronization words and sizes, each with the section of ETSI TS 102 114 V1.6.1, or of
//! version 1.2.1, that defines it.

/// The core frame's `SYNC`, 0x7FFE8001, as the bitstream holds it (V1.6.1, section 5.4.2, table 7-1).
pub(crate) const DTS_SYNCHRONIZATION: u32 = 0x7FFE_8001;
/// The bits of `SYNC` and of `SYNCEXTSSH`.
pub(crate) const DTS_SYNCHRONIZATION_BITS: u32 = 32;
/// The bits of `FSIZE` (section 5.4.2, table 5-1).
pub(crate) const DTS_SIZE_BITS: u32 = 14;
/// The smallest valid `FSIZE`, "Valid range for FSIZE: 95 to 16 383" (V1.2.1, section 5.4.1; V1.6.1, section 5.4.2).
pub(crate) const DTS_SMALLEST_SIZE: u32 = 95;
/// `SYNCEXTSSH`, 0x64582025 (V1.6.1, section 7.5.2, table 7-2).
pub(crate) const DTS_SUBSTREAM_SYNCHRONIZATION: u32 = 0x6458_2025;
/// The bits of `UserDefinedBits` (table 7-2).
pub(crate) const DTS_USER_BITS: u32 = 8;
/// The bits of `nExtSSIndex` (table 7-2).
pub(crate) const DTS_SUBSTREAM_INDEX_BITS: u32 = 2;
/// The bits of `nuExtSSHeaderSize` where `bHeaderSizeType` is 0 (table 7-2).
pub(crate) const SMALL_HEADER_BITS: u32 = 8;
/// The bits of `nuExtSSFsize` where `bHeaderSizeType` is 0 (table 7-2).
pub(crate) const SMALL_SIZE_BITS: u32 = 16;
/// The bits of `nuExtSSHeaderSize` where `bHeaderSizeType` is 1 (table 7-2).
pub(crate) const LARGE_HEADER_BITS: u32 = 12;
/// The bits of `nuExtSSFsize` where `bHeaderSizeType` is 1 (table 7-2).
pub(crate) const LARGE_SIZE_BITS: u32 = 20;
