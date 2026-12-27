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

//! The values that the toy format's builders write (`docs/design/toy-format.md` sections 2 and 3). The test kit
//! never depends on the library, so it holds its own copy of each.

/// The signature that starts a toy file (section 2.1).
pub const SIGNATURE: [u8; SIGNATURE_LENGTH] = *b"CCToy\0";
/// The length of the signature.
pub const SIGNATURE_LENGTH: usize = 6;
/// The only version of the format (section 2.1).
pub const VERSION: u8 = 1;
/// The flags that a file writes, none of which is defined (section 2.1).
pub const NO_FLAGS: u8 = 0;
/// The length of the file header (section 2.1).
pub const FILE_HEADER_LENGTH: u32 = 12;
/// The length of the field that holds an element's body length (section 2.2).
pub const LENGTH_FIELD_LENGTH: usize = 4;
/// The length of an element's header: its code and its length field (section 2.2).
pub const ELEMENT_HEADER_LENGTH: usize = CODE_LENGTH + LENGTH_FIELD_LENGTH;
/// The length of a title reference's offset (section 2.3).
pub const OFFSET_LENGTH: usize = 8;

/// A stream declaration (section 2.3).
pub const STREAM_CODE: [u8; CODE_LENGTH] = *b"STRM";
/// A packet (section 2.3).
pub const PACKET_CODE: [u8; CODE_LENGTH] = *b"PACK";
/// A title (section 2.3).
pub const TITLE_CODE: [u8; CODE_LENGTH] = *b"TITL";
/// A title reference (section 2.3).
pub const TITLE_REFERENCE_CODE: [u8; CODE_LENGTH] = *b"TREF";
/// A list (section 2.3).
pub const LIST_CODE: [u8; CODE_LENGTH] = *b"LIST";
/// A companion (section 2.3).
pub const COMPANION_CODE: [u8; CODE_LENGTH] = *b"CMPN";
/// A stream declaration whose packets are each a zlib stream (section 2.3).
pub const COMPRESSED_STREAM_CODE: [u8; CODE_LENGTH] = *b"ZSTR";
/// Stream declarations compressed together in one zlib stream (section 2.3).
pub const COMPRESSED_DECLARATIONS_CODE: [u8; CODE_LENGTH] = *b"ZDCL";
/// The length of a code.
pub const CODE_LENGTH: usize = 4;
/// The codec code of the toy codec (section 3).
pub const TOY_CODEC: [u8; CODE_LENGTH] = *b"TCOD";

/// The framing byte of packet mode (section 2.3).
pub const PACKET_FRAMING: u8 = 0;
/// The framing byte of stream mode (section 2.3).
pub const STREAM_FRAMING: u8 = 1;
/// The representation byte of units with one-byte lengths (section 2.3).
pub const ONE_BYTE_LENGTHS: u8 = 0;
/// The representation byte of units with two-byte lengths (section 2.3).
pub const TWO_BYTE_LENGTHS: u8 = 1;
/// The bits of a one-byte length field (section 3.1).
pub const ONE_BYTE_LENGTH_BITS: u32 = 8;
/// The bits of a two-byte length field (section 3.1).
pub const TWO_BYTE_LENGTH_BITS: u32 = 16;
/// The bits of an element's length field (section 2.2).
pub const ELEMENT_LENGTH_BITS: u32 = 32;
