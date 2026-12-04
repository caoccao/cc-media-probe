/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The constants that several groups share: bit reading, the leading ID3v2 tag and file names.

/// The bits of a byte.
pub const BITS_PER_BYTE: usize = 8;
/// The position of a byte's last bit, counted from its most significant.
pub const LAST_BIT_OF_BYTE: u32 = 7;
/// The widest field that the bit reader gives.
pub const LARGEST_FIELD_BITS: u32 = 32;

/// The file identifier "ID3" (ID3v2.4 structure, section 3.1).
pub const ID3V2_MAGIC: &[u8] = b"ID3";
/// The length of the tag header (section 3.1).
pub const ID3V2_HEADER_LENGTH: usize = 10;
/// Where the flags byte of the header is (section 3.1).
pub const ID3V2_FLAGS_AT: usize = 5;
/// Where the size of the header starts (section 3.1).
pub const ID3V2_SIZE_AT: usize = 6;
/// The version bytes are below this value (section 3.1, "yy is less than $FF").
pub const ID3V2_VERSION_LIMIT: u8 = 0xFF;
/// The size bytes are below this value (section 3.1, "zz is less than $80").
pub const ID3V2_SYNCHSAFE_LIMIT: u8 = 0x80;
/// The bits of a size byte that count (section 6.2, synchsafe integers).
pub const ID3V2_SIZE_BITS: u32 = 7;
/// The flag of a footer (section 3.1, flag d).
pub const ID3V2_FOOTER_FLAG: u8 = 0x10;
/// The major version whose tags may have a footer (section 3.4).
pub const ID3V2_FOOTER_VERSION: u8 = 4;
/// The length of the footer (section 3.4).
pub const ID3V2_FOOTER_LENGTH: usize = 10;

/// What separates a file name's extension.
pub const EXTENSION_SEPARATOR: char = '.';

/// The block of the library's block cache, the seekable path, which a read fills from what it holds to the block's
/// end (`limits.md` section 4).
pub const BLOCK_LENGTH: usize = 65_536;
/// The blocks that the library's block cache holds at most, each beyond the first taken where the working memory holds
/// it, the block used least recently given up otherwise (`limits.md` section 4).
pub const CACHED_BLOCKS: usize = 8;
/// The pinned prefix of a forward-only source, the only bytes that detection reads there (`limits.md` section 4).
pub const PINNED_PREFIX_LENGTH: usize = 65_536;
