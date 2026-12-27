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

//! The bounds and values of the truncation and mutation harness, and the words of a variant's description.

/// The longest fixture whose every byte the harness sweeps, 64 KiB. Every fixture but five of the toy format's is
/// at most this long; the longer ones are swept at the bytes that their lines write outside a repeat and at each
/// repeat's first and last repetition, as the maintainer chose on 2026-12-07.
pub const LONGEST_SWEPT_WHOLE: usize = 64 * 1_024;
/// The bits of a byte, each flipped in turn.
pub const BITS_PER_BYTE: u32 = 8;
/// The values that a byte is set to: the boundaries of 8-bit arithmetic, signed and unsigned, and the
/// powers of two and the hundred near common sizes, as deterministic fuzzing writes them, -128, -1, 0, 1, 16, 32,
/// 64, 100 and 127 as their bytes.
pub const BYTE_VALUES: [u8; 9] = [0x80, 0xff, 0x00, 0x01, 0x10, 0x20, 0x40, 0x64, 0x7f];
/// Describes a cut: the offset where the bytes end follows.
pub const CUT_AT: &str = "cut at";
/// Describes a flipped bit: its number, from the least significant, follows.
pub const FLIP_OF_BIT: &str = "flip of bit";
/// Describes a byte set to a value: the value follows.
pub const VALUE: &str = "value";
/// Names the offset of a mutated byte, which follows.
pub const AT: &str = "at";
