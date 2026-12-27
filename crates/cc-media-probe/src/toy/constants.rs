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

//! The constants of the toy format, which `docs/design/toy-format.md` section 2 defines.

/// The length of a four-character code (section 1).
pub const CODE_LENGTH: usize = 4;
/// The length of a 32-bit field.
pub const WORD_LENGTH: usize = 4;
/// The length of a 64-bit field, the offset of a title reference (section 2.3).
pub const DOUBLE_WORD_LENGTH: usize = 8;

/// The signature that starts a toy file (section 2.1).
pub const SIGNATURE: [u8; SIGNATURE_LENGTH] = *b"CCToy\0";
/// The length of the signature (section 2.1).
pub const SIGNATURE_LENGTH: usize = 6;
/// The only version of the format (section 2.1).
pub const VERSION: u8 = 1;
/// The length of the version byte and the flags byte (section 2.1).
pub const VERSION_AND_FLAGS_LENGTH: usize = 2;
/// The length of the file header: the signature, the version, the flags and the offset of the first element
/// (section 2.1).
pub const FILE_HEADER_LENGTH: usize = 12;
/// Where the offset of the first element starts in the file header, after the signature, the version and the flags
/// (section 2.1).
pub const FIRST_ELEMENT_OFFSET_START: usize = SIGNATURE_LENGTH + VERSION_AND_FLAGS_LENGTH;
/// The confidence of a toy file that detection identified by its header and its first element's code (section 4).
pub const IDENTIFIED_CONFIDENCE: u8 = 100;
/// The confidence of a toy file whose header detection read and whose first element's code it could not check,
/// beyond a forward-only input's pinned prefix (section 4).
pub const UNCHECKED_CONFIDENCE: u8 = 50;
/// The length of an element header: its code and the length of its body (section 2.2).
pub const ELEMENT_HEADER_LENGTH: usize = 8;

/// A stream declaration: its number, its framing mode, its representation and its codec (section 2.3).
pub const STREAM_CODE: [u8; CODE_LENGTH] = *b"STRM";
/// A packet of one stream: its number, then the payload (section 2.3).
pub const PACKET_CODE: [u8; CODE_LENGTH] = *b"PACK";
/// A title in UTF-8 (section 2.3).
pub const TITLE_CODE: [u8; CODE_LENGTH] = *b"TITL";
/// A reference to an earlier title element, by its offset (section 2.3).
pub const TITLE_REFERENCE_CODE: [u8; CODE_LENGTH] = *b"TREF";
/// A list, whose body is a sequence of elements (section 2.3).
pub const LIST_CODE: [u8; CODE_LENGTH] = *b"LIST";
/// A companion file, named by an identifier (section 2.3).
pub const COMPANION_CODE: [u8; CODE_LENGTH] = *b"CMPN";
/// A stream declaration whose packets are each a zlib stream (section 2.3).
pub const COMPRESSED_STREAM_CODE: [u8; CODE_LENGTH] = *b"ZSTR";
/// Stream declarations compressed together in one zlib stream (section 2.3).
pub const COMPRESSED_DECLARATIONS_CODE: [u8; CODE_LENGTH] = *b"ZDCL";
/// The codes that detection accepts as a first element: the eight of section 2.3 (section 4).
pub const KNOWN_CODES: [[u8; CODE_LENGTH]; KNOWN_CODE_COUNT] = [
  STREAM_CODE,
  PACKET_CODE,
  TITLE_CODE,
  TITLE_REFERENCE_CODE,
  LIST_CODE,
  COMPANION_CODE,
  COMPRESSED_STREAM_CODE,
  COMPRESSED_DECLARATIONS_CODE,
];
/// The number of known codes.
pub const KNOWN_CODE_COUNT: usize = 8;

/// The codec code of the toy codec (section 3).
pub const TOY_CODEC: [u8; CODE_LENGTH] = *b"TCOD";
/// The length of a stream declaration's body (section 2.3).
pub const STREAM_BODY_LENGTH: usize = 7;
/// The length of a stream declaration's number, framing byte and representation byte, which its codec follows
/// (section 2.3).
pub const STREAM_HEAD_LENGTH: usize = 3;
/// The framing byte of a stream in packet mode (section 2.3).
pub const PACKET_FRAMING: u8 = 0;
/// The framing byte of a stream in stream mode (section 2.3).
pub const STREAM_FRAMING: u8 = 1;
/// The representation byte of a stream whose units have one-byte lengths (section 2.3).
pub const ONE_BYTE_LENGTHS: u8 = 0;
/// The representation byte of a stream whose units have two-byte lengths (section 2.3).
pub const TWO_BYTE_LENGTHS: u8 = 1;
/// The length of the stream number at the start of a packet (section 2.3).
pub const STREAM_NUMBER_LENGTH: usize = 1;
/// The longest body of a title or a companion that the walker reads; a longer one is a bad body (section 2.3).
pub const MAXIMUM_TEXT_LENGTH: usize = 255;

/// The longest identifier of a companion (section 2.3).
pub const MAXIMUM_IDENTIFIER_LENGTH: usize = 16;
/// The device names that Windows reserves in every folder, with any extension, which no identifier may be, written
/// in the lowercase of the identifiers (section 2.3; Microsoft, "Naming Files, Paths, and Namespaces"). Its `COM¹` to
/// `LPT³` are not ASCII, so no identifier can be one.
pub const RESERVED_DEVICE_NAMES: [&str; 22] = [
  "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
  "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];
/// The fixed extension of a companion file, after the period (section 2.3).
pub const COMPANION_EXTENSION: &str = "toyc";
/// The period between an identifier and the extension.
pub const EXTENSION_SEPARATOR: char = '.';
