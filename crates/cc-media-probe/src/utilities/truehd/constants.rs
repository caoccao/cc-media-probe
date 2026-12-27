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

//! The constants of a TrueHD MLP sync, each with the section of the Dolby TrueHD high-level bitstream description that
//! defines it.

/// The bits of a nibble.
pub(crate) const NIBBLE_BITS: u32 = 4;
/// The low nibble of a byte.
pub(crate) const NIBBLE_MASK: u8 = 0x0F;
/// What the nibbles of an MLP sync give when combined by exclusive or (section 4.1).
pub(crate) const TRUEHD_CHECK: u32 = 0xF;
/// The bits of `access_unit_length`, in 16-bit words (section 4.1).
pub(crate) const TRUEHD_LENGTH_BITS: u32 = 12;
/// The `format_sync` of the FBA syntax (section 4.2.1).
pub(crate) const TRUEHD_FORMAT_SYNCHRONIZATION: &[u8] = &[0xF8, 0x72, 0x6F, 0xBA];
