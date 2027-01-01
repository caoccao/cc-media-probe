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

//! The Element IDs of the master elements, by which a row of the schema names its parent, each with its marker as the
//! file stores it (RFC 8794, section 5; RFC 9559, section 5), and the occurrences and the values that rows allow.

use super::definition::Allowed;
use super::occurrence::Occurrence;

/// The parent of the elements at the root of a document, which no element holds: no Element ID is 0.
pub(crate) const ROOT: u32 = 0;
/// The parent of the global elements, which any master element can hold (RFC 8794, section 11.3): no Element ID has all
/// of its bits set.
pub(crate) const GLOBAL: u32 = u32::MAX;

/// Any number of times.
pub(crate) const ANY: Occurrence = Occurrence { least: 0, most: None };
/// Once or more.
pub(crate) const SOME: Occurrence = Occurrence { least: 1, most: None };
/// Once at most.
pub(crate) const OPTIONAL: Occurrence = Occurrence {
  least: 0,
  most: Some(1),
};
/// Exactly once.
pub(crate) const ONE: Occurrence = Occurrence {
  least: 1,
  most: Some(1),
};
/// Twice at most, as the `SeekHead` (RFC 9559, section 5.1.1).
pub(crate) const UP_TO_TWO: Occurrence = Occurrence {
  least: 0,
  most: Some(2),
};

/// The value of an element that is not 0.
pub(crate) const NOT_ZERO: Allowed = Allowed::Integers(1, u64::MAX);
/// The value of a flag, 0 or 1.
pub(crate) const FLAG: Allowed = Allowed::Integers(0, 1);

/// `EBML`, the EBML header (RFC 8794, section 11.2.1).
pub(crate) const EBML_HEADER: u32 = 0x1A45_DFA3;
/// `ChapterSegmentEditionUID` (RFC 9559, section 5.1.7.1.4.7), beside which another element is mandatory.
pub(crate) const CHAPTER_SEGMENT_EDITION: u32 = 0x6EBC;
/// `TimestampScale` (RFC 9559, section 5.1.2.9).
pub(crate) const TIMESTAMP_SCALE: u32 = 0x002A_D7B1;
/// `PrevUUID` (RFC 9559, section 5.1.2.3), which makes the `Segment` a part of a Linked Segment.
pub(crate) const PREVIOUS_SEGMENT: u32 = 0x003C_B923;
/// `NextUUID` (RFC 9559, section 5.1.2.5), which does so too.
pub(crate) const NEXT_SEGMENT: u32 = 0x003E_B923;
/// `TagString` (RFC 9559, section 5.1.8.1.2.5), beside which a tag has no other value.
pub(crate) const TAG_STRING: u32 = 0x4487;
/// `DocTypeExtension` (RFC 8794, section 11.2.9).
pub(crate) const DOCUMENT_TYPE_EXTENSION: u32 = 0x4281;

/// `Segment`.
pub(crate) const SEGMENT: u32 = 0x1853_8067;
/// `SeekHead`.
pub(crate) const SEEK_HEAD: u32 = 0x114D_9B74;
/// `Seek`.
pub(crate) const SEEK: u32 = 0x4DBB;
/// `Info`.
pub(crate) const INFORMATION: u32 = 0x1549_A966;
/// `ChapterTranslate`.
pub(crate) const CHAPTER_TRANSLATE: u32 = 0x6924;
/// `Cluster`.
pub(crate) const CLUSTER: u32 = 0x1F43_B675;
/// `SilentTracks`.
pub(crate) const SILENT_TRACKS: u32 = 0x5854;
/// `BlockGroup`.
pub(crate) const BLOCK_GROUP: u32 = 0xA0;
/// `BlockAdditions`.
pub(crate) const BLOCK_ADDITIONS: u32 = 0x75A1;
/// `BlockMore`.
pub(crate) const BLOCK_MORE: u32 = 0xA6;
/// `Slices`.
pub(crate) const SLICES: u32 = 0x8E;
/// `TimeSlice`.
pub(crate) const TIME_SLICE: u32 = 0xE8;
/// `ReferenceFrame`.
pub(crate) const REFERENCE_FRAME: u32 = 0xC8;
/// `Tracks`.
pub(crate) const TRACKS: u32 = 0x1654_AE6B;
/// `TrackEntry`.
pub(crate) const TRACK_ENTRY: u32 = 0xAE;
/// `FlagEnabled` (RFC 9559 section 5.1.4.1.4).
pub(crate) const FLAG_ENABLED: u32 = 0xB9;
/// `FlagDefault` (RFC 9559 section 5.1.4.1.5).
pub(crate) const FLAG_DEFAULT: u32 = 0x88;
/// `FlagForced` (RFC 9559 section 5.1.4.1.6).
pub(crate) const FLAG_FORCED: u32 = 0x55AA;
/// `FlagHearingImpaired` (RFC 9559 section 5.1.4.1.7).
pub(crate) const FLAG_HEARING_IMPAIRED: u32 = 0x55AB;
/// `FlagVisualImpaired` (RFC 9559 section 5.1.4.1.8).
pub(crate) const FLAG_VISUAL_IMPAIRED: u32 = 0x55AC;
/// `FlagTextDescriptions` (RFC 9559 section 5.1.4.1.9).
pub(crate) const FLAG_TEXT_DESCRIPTIONS: u32 = 0x55AD;
/// `FlagOriginal` (RFC 9559 section 5.1.4.1.10).
pub(crate) const FLAG_ORIGINAL: u32 = 0x55AE;
/// `FlagCommentary` (RFC 9559 section 5.1.4.1.11).
pub(crate) const FLAG_COMMENTARY: u32 = 0x55AF;
/// `FlagLacing` (RFC 9559 section 5.1.4.1.12).
pub(crate) const FLAG_LACING: u32 = 0x9C;
/// `BlockAdditionMapping`.
pub(crate) const BLOCK_ADDITION_MAPPING: u32 = 0x41E4;
/// `TrackTranslate`.
pub(crate) const TRACK_TRANSLATE: u32 = 0x6624;
/// `Video`.
pub(crate) const VIDEO: u32 = 0xE0;
/// `Colour`.
pub(crate) const COLOR: u32 = 0x55B0;
/// `MasteringMetadata`.
pub(crate) const MASTERING_METADATA: u32 = 0x55D0;
/// `Projection`.
pub(crate) const PROJECTION: u32 = 0x7670;
/// `Audio`.
pub(crate) const AUDIO: u32 = 0xE1;
/// `TrackOperation`.
pub(crate) const TRACK_OPERATION: u32 = 0xE2;
/// `TrackCombinePlanes`.
pub(crate) const TRACK_COMBINE_PLANES: u32 = 0xE3;
/// `TrackPlane`.
pub(crate) const TRACK_PLANE: u32 = 0xE4;
/// `TrackJoinBlocks`.
pub(crate) const TRACK_JOIN_BLOCKS: u32 = 0xE9;
/// `ContentEncodings`.
pub(crate) const CONTENT_ENCODINGS: u32 = 0x6D80;
/// `ContentEncoding`.
pub(crate) const CONTENT_ENCODING: u32 = 0x6240;
/// `ContentCompression`.
pub(crate) const CONTENT_COMPRESSION: u32 = 0x5034;
/// `ContentEncryption`.
pub(crate) const CONTENT_ENCRYPTION: u32 = 0x5035;
/// `ContentEncAESSettings`.
pub(crate) const CONTENT_ENCRYPTION_AES_SETTINGS: u32 = 0x47E7;
/// `Cues`.
pub(crate) const CUES: u32 = 0x1C53_BB6B;
/// `CuePoint`.
pub(crate) const CUE_POINT: u32 = 0xBB;
/// `CueTrackPositions`.
pub(crate) const CUE_TRACK_POSITIONS: u32 = 0xB7;
/// `CueReference`.
pub(crate) const CUE_REFERENCE: u32 = 0xDB;
/// `Attachments`.
pub(crate) const ATTACHMENTS: u32 = 0x1941_A469;
/// `AttachedFile`.
pub(crate) const ATTACHED_FILE: u32 = 0x61A7;
/// `Chapters`.
pub(crate) const CHAPTERS: u32 = 0x1043_A770;
/// `EditionEntry`.
pub(crate) const EDITION_ENTRY: u32 = 0x45B9;
/// `EditionDisplay`.
pub(crate) const EDITION_DISPLAY: u32 = 0x4520;
/// `ChapterAtom`.
pub(crate) const CHAPTER_ATOM: u32 = 0xB6;
/// `ChapterTrack`.
pub(crate) const CHAPTER_TRACK: u32 = 0x8F;
/// `ChapterDisplay`.
pub(crate) const CHAPTER_DISPLAY: u32 = 0x80;
/// `ChapProcess`.
pub(crate) const CHAPTER_PROCESS: u32 = 0x6944;
/// `ChapProcessCommand`.
pub(crate) const CHAPTER_PROCESS_COMMAND: u32 = 0x6911;
/// `Tags`.
pub(crate) const TAGS: u32 = 0x1254_C367;
/// `Tag`.
pub(crate) const TAG: u32 = 0x7373;
/// `Targets`.
pub(crate) const TARGETS: u32 = 0x63C0;
/// `SimpleTag`.
pub(crate) const SIMPLE_TAG: u32 = 0x67C8;
