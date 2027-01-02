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

//! Matroska EBML element identifiers (RFC 9559 sections 5.1.1, 5.1.2 and 5.1.4) and walk diagnostics.

use super::schema::constants::{ATTACHMENTS, CUES, SEEK_HEAD};
use crate::completeness::Part;
use crate::constants::{
  AUDIO_TRACK, BEYOND_EXACT_RANGE_CODE, DAMAGED_STRUCTURE_CODE, ELEMENT_VERSION_CODE, INCOMPLETE_HEADER_CODE,
  MISSING_ELEMENT_CODE, REPEATED_SEGMENT_CODE, SEEK_RECOVERY_CODE, SUBTITLE_TRACK, TRAILING_DATA_CODE, VIDEO_TRACK,
};

/// Code for the unused candidates in detection rank (API section 5.1).
pub(super) const ALTERNATIVES_CODE: &str = "detection.unused_candidates";
/// Introduction to the list of alternatives.
pub(super) const ALTERNATIVES_MESSAGE: &str = "unused format candidates ";
/// Between alternatives in rank order.
pub(super) const BETWEEN_CANDIDATES: &str = ", ";
/// Between a format, its state, its cause and a limit.
pub(super) const BETWEEN_FIELDS: &str = " ";

/// The order of the sections in the report (API section 5.3).
pub(super) const PARTS: &[Part] = &[
  Part::Detection,
  Part::Discovery,
  Part::Headers,
  Part::Tags,
  Part::Chapters,
  Part::Attachments,
  Part::Timing,
  Part::Companions,
];

/// seek identifier element.
pub(super) const SEEK_IDENTIFIER: u32 = 0x53AB;
/// seek position element.
pub(super) const SEEK_POSITION: u32 = 0x53AC;
/// `SegmentFilename` (RFC 9559 section 5.1.2.2).
pub(super) const SEGMENT_FILENAME: u32 = 0x7384;
/// segment identifier element.
pub(super) const SEGMENT_IDENTIFIER: u32 = 0x73A4;
/// previous filename element.
pub(super) const PREVIOUS_FILENAME: u32 = 0x3C_83AB;
/// next filename element.
pub(super) const NEXT_FILENAME: u32 = 0x3E_83BB;
/// segment family element.
pub(super) const SEGMENT_FAMILY: u32 = 0x4444;
/// duration element.
pub(super) const DURATION: u32 = 0x4489;
/// date element.
pub(super) const DATE: u32 = 0x4461;
/// title element.
pub(super) const TITLE: u32 = 0x7BA9;
/// muxing application element.
pub(super) const MUXING_APPLICATION: u32 = 0x4D80;
/// writing application element.
pub(super) const WRITING_APPLICATION: u32 = 0x5741;
/// track number element.
pub(super) const TRACK_NUMBER: u32 = 0xD7;
/// track unique identifier element.
pub(super) const TRACK_UNIQUE_IDENTIFIER: u32 = 0x73C5;
/// track type element.
pub(super) const TRACK_TYPE: u32 = 0x83;
/// codec identifier element.
pub(super) const CODEC_IDENTIFIER: u32 = 0x86;
/// The elements that a `TrackEntry` must have and that this version reads of it, by which a stream is told (RFC 9559
/// section 5.1.4.1).
pub(super) const IDENTITIES: [u32; 4] = [TRACK_NUMBER, TRACK_UNIQUE_IDENTIFIER, TRACK_TYPE, CODEC_IDENTIFIER];
/// codec name element.
pub(super) const CODEC_NAME: u32 = 0x25_8688;
/// codec private element.
pub(super) const CODEC_PRIVATE: u32 = 0x63A2;
/// `TrackType` of WebVTT descriptions and metadata (WebM Container Guidelines, "Storing WebVTT data in a WebM Track").
const METADATA_TRACK: u64 = 33;
/// The codecs of WebM, by `CodecID`, each with the `TrackType` of its tracks (WebM Container Guidelines, "Video Codec",
/// "Audio Codecs" and "Storing WebVTT data in a WebM Track").
pub(super) const WEB_PROFILE: [(&str, u64); 8] = [
  ("V_VP8", VIDEO_TRACK),
  ("V_VP9", VIDEO_TRACK),
  ("A_VORBIS", AUDIO_TRACK),
  ("A_OPUS", AUDIO_TRACK),
  ("D_WEBVTT/SUBTITLES", SUBTITLE_TRACK),
  ("D_WEBVTT/CAPTIONS", SUBTITLE_TRACK),
  ("D_WEBVTT/DESCRIPTIONS", METADATA_TRACK),
  ("D_WEBVTT/METADATA", METADATA_TRACK),
];
/// The bytes that the walk reads at a time for a checksum alone, of an element that it passes over.
pub(super) const PASSED_AT_ONCE: usize = 256;
/// The part of the working memory that the walk can give to elements that say nothing where they stand, a sixteenth: a
/// segment of nothing but padding leaves the rest for what the report needs.
pub(super) const SHARE_OF_PADDING: u64 = 16;
/// The elements that a segment holds only so often, and that do not repeat by design (RFC 9559 sections 5.1.1, 5.1.5
/// and 5.1.6). One more of them says nothing. Every other one of the top level always says that it is there (section
/// 6.3).
pub(super) const BOUNDED: [u32; 3] = [SEEK_HEAD, ATTACHMENTS, CUES];
/// The limits of the storage, by which a field of a copy can be refused: the working memory and the retained data.
pub(super) const STORAGE_LIMITS: usize = 2;

/// An element breaks the structural rules of its parent.
pub(super) const DAMAGE_NOTICE: (&str, &str) = (
  DAMAGED_STRUCTURE_CODE,
  "an element breaks the structural rules of its parent",
);
/// A required child element is missing.
pub(super) const MISSING_NOTICE: (&str, &str) = (MISSING_ELEMENT_CODE, "a required child element is missing");
/// The probe ended inside the EBML header, whose defaults stand only once it was read whole (RFC 8794 section 11.1.19).
pub(super) const HEADER_NOTICE: (&str, &str) = (INCOMPLETE_HEADER_CODE, "the EBML header was not read to its end");
/// The stored CRC-32 differs from the computed checksum.
pub(super) const CHECKSUM_NOTICE: (&str, &str) = (
  "matroska.checksum_mismatch",
  "the stored CRC-32 differs from the computed checksum",
);
/// A size exceeds `EBMLMaxSizeLength`.
pub(super) const OVERSIZED_NOTICE: (&str, &str) = ("matroska.long_size", "a size exceeds EBMLMaxSizeLength");
/// The document version does not allow this element.
pub(super) const VERSION_NOTICE: (&str, &str) =
  (ELEMENT_VERSION_CODE, "the document version does not allow this element");
/// The document uses an element, a codec or a track type outside the WebM profile.
pub(super) const PROFILE_NOTICE: (&str, &str) = (
  "matroska.webm_profile",
  "the document uses an element, a codec or a track type outside the WebM profile",
);
/// A second Segment has no independent EBML header.
pub(super) const REPEATED_NOTICE: (&str, &str) =
  (REPEATED_SEGMENT_CODE, "a second Segment has no independent EBML header");
/// The rule of a value by which something else names one element among its siblings, as a block names its track by the
/// `TrackNumber` (RFC 9559 section 10).
pub(super) const UNIQUE_RULE: &str = "the value must be unique";
/// Trailing data follows the segment.
pub(super) const TRAILING_NOTICE: (&str, &str) = (TRAILING_DATA_CODE, "trailing data follows the segment");
/// The seek head disagrees with the top-level elements.
pub(super) const DISAGREEMENT_NOTICE: (&str, &str) = (
  "matroska.seek_head_disagrees",
  "the seek head disagrees with the top-level elements",
);
/// The seek head located an element after structural damage.
pub(super) const RECOVERED_NOTICE: (&str, &str) = (
  SEEK_RECOVERY_CODE,
  "the seek head located an element after structural damage",
);

/// An exact value stands in the place of a normalized field (JSON guide section 5.5).
pub(super) const EXACT_NOTICE: (&str, &str) = (
  BEYOND_EXACT_RANGE_CODE,
  "a value exceeds the exact range of the normalized field",
);
