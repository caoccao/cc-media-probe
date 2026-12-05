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

//! The constants of the validation checks of section 10 of the proposal, which this model runs for every format that
//! the release probes, as the maintainer chose at the sixth review of the proposal, each with the section of its source.

use crate::check::Check;
use crate::constants::containers::{CHUNK_HEADER_LENGTH, FORM_TYPE_LENGTH};

/// The check of each entry that the release probes (section 10 of the proposal).
pub const ENTRY_CHECKS: [(&str, Check); 8] = [
  ("Matroska", Check::Matroska),
  ("WebM", Check::WebM),
  ("MP4", Check::Iso),
  ("3GPP", Check::Iso),
  ("3GPP2", Check::Iso),
  ("F4V", Check::Iso),
  ("QuickTime", Check::Iso),
  ("AVI", Check::Avi),
];

/// The type of a box whose header extends its type with a `usertype` (`iso-iec-14496-12.md`, section 2).
pub const USER_TYPE_BOX: &[u8] = b"uuid";
/// The length of a box's `usertype`, 128 bits, which follows `largesize` where both are present
/// (`iso-iec-14496-12.md`, section 2).
pub const USER_TYPE_LENGTH: usize = 16;

/// The identifier of a chunk whose contents are ignored, which aligns data ("Data can be aligned in an AVI file by
/// inserting 'JUNK' chunks as needed", AVI RIFF File Reference, "Other Data Chunks").
pub const JUNK_CHUNK: &[u8] = b"JUNK";
/// The identifier of a list chunk (Multimedia Programming Interface and Data Specifications 1.0, chapter 2).
pub const LIST_CHUNK: &[u8] = b"LIST";
/// The chunks that may come before AVI's header list: the chunks that align data, and the list itself.
pub const BEFORE_HEADER_LIST: [&[u8]; 2] = [JUNK_CHUNK, LIST_CHUNK];
/// The type of AVI's header list, "the first required LIST chunk" (AVI RIFF File Reference, "AVI RIFF Form").
pub const HEADER_LIST: &[u8] = b"hdrl";
/// The chunk that the header list begins with, the main AVI header (AVI RIFF File Reference, "AVI Main Header").
pub const MAIN_HEADER_CHUNK: &[u8] = b"avih";
/// The least size of the header list: its type and the header of the `avih` chunk that it begins with.
pub const LEAST_HEADER_LIST_SIZE: usize = FORM_TYPE_LENGTH + CHUNK_HEADER_LENGTH;
/// The least room that the RIFF form leaves for the header list: its chunk header and its least size.
pub const HEADER_LIST_ROOM: usize = CHUNK_HEADER_LENGTH + LEAST_HEADER_LIST_SIZE;
/// The alignment of a chunk: one whose size is odd is followed by a pad byte (Multimedia Programming Interface and
/// Data Specifications 1.0, chapter 2).
pub const CHUNK_ALIGNMENT: usize = 2;

/// The Element ID of `Segment`, the Root Element of Matroska (RFC 9559, section 5.1).
pub const SEGMENT_IDENTIFIER: &[u8] = &[0x18, 0x53, 0x80, 0x67];
/// The Element ID of `Void`, which "MAY also occur at Root Level but is not a Root Element" (RFC 8794, sections 11.1
/// and 11.3.2).
pub const VOID_IDENTIFIER: &[u8] = &[0xEC];
/// The elements that may follow the EBML header at the root: `Void`, then the `Segment`.
pub const AFTER_HEADER: [&[u8]; 2] = [VOID_IDENTIFIER, SEGMENT_IDENTIFIER];
/// The shortest element: an ID of one byte and a size of one byte (RFC 8794, sections 4 and 5).
pub const SHORTEST_ELEMENT_HEADER: usize = 2;
