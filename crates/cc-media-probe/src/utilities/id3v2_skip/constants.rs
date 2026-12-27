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

//! The constants of the skip over a leading ID3v2 tag, from the tag header of each version of the specification,
//! whose layout and pattern the three agree on (`id3-v2-2`, `id3-v2-3` and `id3-v2-4-structure` section 3.1).

/// The length of an ID3v2 tag's header, in bytes: the identifier, the two bytes of the version, the flags and the
/// four of the size. "The ID3v2 tag header, which should be the first information in the file, is 10 bytes"
/// (`id3-v2-3` section 3.1; `id3-v2-2` and `id3-v2-4-structure` section 3.1).
pub(crate) const HEADER_LENGTH: usize = 10;

/// The length of an ID3v2.4 tag's footer, a copy of the header with the identifier "3DI" (`id3-v2-4-structure`
/// section 3.4).
pub(super) const FOOTER_LENGTH: u64 = 10;

/// The identifier that starts every ID3v2 tag, "ID3", the bytes `$49 44 33` of the pattern by which a tag "can be
/// detected" (section 3.1 of each version).
pub(super) const IDENTIFIER: [u8; 3] = *b"ID3";

/// The value that neither byte of the version takes: "Version or revision will never be $FF" (`id3-v2-2` and
/// `id3-v2-3` section 3.1), and "yy is less than $FF" in the pattern (section 3.1 of each version).
pub(super) const NEVER_A_VERSION: u8 = 0xFF;

/// The bit that every byte of the size keeps cleared, bit 7, since the size is a synchsafe integer: "zz is less than
/// $80" in the pattern (section 3.1 of each version; `id3-v2-4-structure` section 6.2).
pub(super) const SYNCHSAFE_CLEARED_BIT: u8 = 0x80;

/// The bytes of the size, "ID3v2 size 4 * %0xxxxxxx" (section 3.1 of each version).
pub(super) const SIZE_LENGTH: usize = 4;

/// The bits of each byte of a synchsafe integer that carry its value, seven of eight, so that "a 32 bit synchsafe
/// integer can store 28 bits of information" (`id3-v2-4-structure` section 6.2; `id3-v2-2` and `id3-v2-3` section
/// 3.1).
pub(super) const SYNCHSAFE_BITS_PER_BYTE: u32 = 7;

/// The major version whose header defines the flag of a footer, 4 (`id3-v2-4-structure` sections 3.1 and 3.4).
/// Versions 2 and 3 define no such flag, and the bit is one that "should be cleared" there (`id3-v2-3` section 3.1).
pub(super) const FOOTER_MAJOR_VERSION: u8 = 4;

/// The flag that says that a footer ends an ID3v2.4 tag, bit 4: "d - Footer present" (`id3-v2-4-structure` section
/// 3.1), which adds the footer's 10 bytes to those that the size counts: "If a footer is present this equals to
/// ('total size' - 20) bytes".
pub(super) const FOOTER_PRESENT: u8 = 0x10;

/// The least header that the pattern allows, whose bytes after the identifier are 0. Each byte that a short read
/// lacks is taken from it, so that the bytes read can begin a header where they and these bytes match the pattern:
/// any version byte but `$FF`, any flags and any size byte below `$80` can follow.
pub(super) const LEAST_HEADER: [u8; HEADER_LENGTH] = [0x49, 0x44, 0x33, 0, 0, 0, 0, 0, 0, 0];
