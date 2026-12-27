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

//! Vorbis I sections 4.2.1 and 4.2.2, identification header.

use crate::codecs::CodecFinding;
/// Stated size of the fixed fields (plan section 7.4).
pub(super) const CONTINUATION_SIZE: usize = 64;
/// Vorbis I section 4.2.1, identification packet type and signature.
pub(super) const SIGNATURE: &[u8] = b"\x01vorbis";
/// Vorbis I section 4.2.2, bits of each block size exponent.
pub(super) const EXPONENT_BITS: u32 = 4;
/// Vorbis I section 4.2.2, exponents of 64 to 8192.
pub(super) const EXPONENTS: std::ops::RangeInclusive<u8> = 6..=13;
pub(super) const BLOCKS: CodecFinding = CodecFinding::Warning(
  "vorbis.block_size",
  "Vorbis block sizes must be ordered powers of two from 64 through 8192",
);
pub(super) const FRAMING: CodecFinding =
  CodecFinding::Warning("vorbis.framing_flag", "the Vorbis framing bit must be set");
