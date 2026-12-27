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

//! The constants of the validation checks of the formats that `0.1.0` probes (`docs/design/detection.md` section
//! 10), each with the section of its source.

use super::containers::{BOX_HEADER_LENGTH, CHUNK_HEADER_LENGTH, FORM_TYPE_LENGTH, MOVIE_BOX, MOVIE_FRAGMENT};
use crate::Format;
use crate::detect::checks::Check;
use crate::detect::level::Level;

/// The check of each format that `0.1.0` probes (section 10), with the highest level that its entry's rule reaches,
/// which says whether the entry could rank ahead of the candidate that a probe uses where it waits (section 5.5):
/// `CERTAIN` for each, every one a certain signature, the EBML header's `DocType`, a brand box's brand and the RIFF
/// form type `AVI `.
pub(crate) static FORMAT_CHECKS: [(Format, Check, Level); 8] = [
  (Format::Matroska, Check::Matroska, Level::Certain),
  (Format::WebM, Check::WebM, Level::Certain),
  (Format::Mp4, Check::Iso, Level::Certain),
  (Format::ThreeGpp, Check::Iso, Level::Certain),
  (Format::ThreeGpp2, Check::Iso, Level::Certain),
  (Format::F4v, Check::Iso, Level::Certain),
  (Format::QuickTime, Check::Iso, Level::Certain),
  (Format::Avi, Check::Avi, Level::Certain),
];

/// The boxes at whose header the ISO check validates: the movie box and the movie fragment box, whose end is an
/// offset (section 10).
pub(crate) const VALIDATING_BOXES: [&[u8]; 2] = [MOVIE_BOX, MOVIE_FRAGMENT];
/// The type of a box whose header extends its type with a `usertype` (`iso-iec-14496-12.md`, section 2).
pub(crate) const USER_TYPE_BOX: &[u8] = b"uuid";
/// The length of a box's `usertype`, 128 bits, which follows `largesize` where both are present
/// (`iso-iec-14496-12.md`, section 2).
pub(crate) const USER_TYPE_LENGTH: usize = 16;
/// The longest header of a box whose compact size, neither 0 nor 1, gives its size: its size field and type, and a
/// `usertype` (`iso-iec-14496-12.md`, section 2). No type makes a size of at least this long smaller than its header.
pub(crate) const LONGEST_COMPACT_HEADER: usize = BOX_HEADER_LENGTH + USER_TYPE_LENGTH;

/// The identifier of a chunk whose contents are ignored, which aligns data ("Data can be aligned in an AVI file by
/// inserting 'JUNK' chunks as needed", AVI RIFF File Reference, "Other Data Chunks").
pub(crate) const JUNK_CHUNK: &[u8] = b"JUNK";
/// The identifier of a list chunk (Multimedia Programming Interface and Data Specifications 1.0, chapter 2).
pub(crate) const LIST_CHUNK: &[u8] = b"LIST";
/// The chunks that may come before AVI's header list: the chunks that align data, and the list itself.
pub(crate) const BEFORE_HEADER_LIST: [&[u8]; 2] = [JUNK_CHUNK, LIST_CHUNK];
/// The type of AVI's header list, "the first required LIST chunk" (AVI RIFF File Reference, "AVI RIFF Form").
pub(crate) const HEADER_LIST: &[u8] = b"hdrl";
/// The chunk that the header list begins with, the main AVI header (AVI RIFF File Reference, "AVI Main Header").
pub(crate) const MAIN_HEADER_CHUNK: &[u8] = b"avih";
/// The least size of the header list: its type and the header of the `avih` chunk that it begins with.
pub(crate) const LEAST_HEADER_LIST_SIZE: usize = FORM_TYPE_LENGTH + CHUNK_HEADER_LENGTH;
/// The least room that the RIFF form leaves for the header list: its chunk header and its least size.
pub(crate) const HEADER_LIST_ROOM: usize = CHUNK_HEADER_LENGTH + LEAST_HEADER_LIST_SIZE;
/// The least room that the RIFF form leaves for a `JUNK` chunk before the header list: its chunk header, with no
/// data, and the room that the list needs after it.
pub(crate) const JUNK_CHUNK_ROOM: usize = CHUNK_HEADER_LENGTH + HEADER_LIST_ROOM;
/// The alignment of a chunk: one whose size is odd is followed by a pad byte (Multimedia Programming Interface and
/// Data Specifications 1.0, chapter 2).
pub(crate) const CHUNK_ALIGNMENT: usize = 2;

/// The Element ID of `Segment`, the Root Element of Matroska (RFC 9559, section 5.1).
pub(crate) const SEGMENT_IDENTIFIER: &[u8] = &[0x18, 0x53, 0x80, 0x67];
/// The Element ID of `Void`, which "MAY also occur at Root Level but is not a Root Element" (RFC 8794, sections 11.1
/// and 11.3.2).
pub(crate) const VOID_IDENTIFIER: &[u8] = &[0xEC];
/// The elements that may follow the EBML header at the root: `Void`, then the `Segment`.
pub(crate) const AFTER_HEADER: [&[u8]; 2] = [VOID_IDENTIFIER, SEGMENT_IDENTIFIER];
/// The shortest element: an ID of one byte and a size of one byte (RFC 8794, sections 4 and 5).
pub(crate) const SHORTEST_ELEMENT_HEADER: usize = 2;
