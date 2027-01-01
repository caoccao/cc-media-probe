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

//! Matroska and WebM detail member names, and the messages of the reader (JSON section 8).

/// The message of details whose `document_type` is not their kind.
pub(super) const DOCUMENT_TYPE_MESSAGE: &str = "the document type of Matroska details is not their kind";
/// The message of a text that no UTF-8 string element gives (RFC 8794 section 13).
pub(super) const TEXT_MESSAGE: &str =
  "a text of Matroska details holds a null, has both its forms, or keeps bytes of another encoding than UTF-8";
/// The message of an identifier of another length than one of a segment has (RFC 9559 section 5.1.2).
pub(super) const IDENTIFIER_MESSAGE: &str = "an identifier of a segment is not 16 bytes";
/// The message of a link without an identifier and a filename.
pub(super) const LINK_MESSAGE: &str = "a linked segment has neither an identifier nor a filename";
/// The message of further segments that are not in the order of the file.
pub(super) const FURTHER_SEGMENTS_MESSAGE: &str =
  "further segments are not at rising positions behind the start of the primary input";
/// The message of entries that are not in the order of their streams.
pub(super) const TRACK_ORDER_MESSAGE: &str = "the entries of tracks are not in the order of their streams";
/// The message of a `CodecID` whose text and bytes do not belong together.
pub(super) const CODEC_IDENTIFIER_MESSAGE: &str =
  "a codec identifier is not printable ASCII, or its bytes do not give its text";
/// The message of a version note that no writer gives.
pub(super) const NOTE_MESSAGE: &str =
  "a version note has no element identifier with its marker, no place in the primary input or no possible bound";
/// The message of version notes that are not in the order of the file.
pub(super) const NOTE_ORDER_MESSAGE: &str = "version notes are not at rising positions";

/// `DocType`, either matroska or webm.
pub(super) const DOCUMENT_TYPE_MEMBER: &str = "document_type";
/// `DocTypeVersion`, including the default for a whole header.
pub(super) const DOCUMENT_TYPE_VERSION_MEMBER: &str = "document_type_version";
/// `DocTypeReadVersion`, the minimum version a reader needs.
pub(super) const DOCUMENT_TYPE_READ_VERSION_MEMBER: &str = "document_type_read_version";
/// `SegmentUUID` in hexadecimal.
pub(super) const SEGMENT_UNIQUE_IDENTIFIER_MEMBER: &str = "segment_unique_identifier";
/// The preceding segment named by this segment.
pub(super) const PREVIOUS_SEGMENT_MEMBER: &str = "previous_segment";
/// The following segment named by this segment.
pub(super) const NEXT_SEGMENT_MEMBER: &str = "next_segment";
/// `SegmentFamily` values in file order.
pub(super) const SEGMENT_FAMILIES_MEMBER: &str = "segment_families";
/// `TimestampScale`, the number of nanoseconds in one segment tick.
pub(super) const TIMESTAMP_SCALE_MEMBER: &str = "timestamp_scale";
/// Duration in segment ticks, with its stored precision.
pub(super) const STORED_DURATION_MEMBER: &str = "stored_duration";
/// `DateUTC`, nanoseconds since the start of 2001 UTC.
pub(super) const DATE_UTC_MEMBER: &str = "date_utc";
/// Title from segment information.
pub(super) const TITLE_MEMBER: &str = "title";
/// `MuxingApp` from segment information.
pub(super) const MUXING_APPLICATION_MEMBER: &str = "muxing_application";
/// `WritingApp` from segment information.
pub(super) const WRITING_APPLICATION_MEMBER: &str = "writing_application";
/// Restart positions of observed subsequent documents. This list may be incomplete.
pub(super) const FURTHER_SEGMENTS_MEMBER: &str = "further_segments";
/// Tracks in stream order, including any partial final entry.
pub(super) const TRACKS_MEMBER: &str = "tracks";

/// Size of `SegmentUUID`, `PrevUUID`, `NextUUID` and `SegmentFamily` (RFC 9559 section 5.1.2).
pub(super) const IDENTIFIER_BYTES: usize = 16;
/// Original bytes for an undecodable title.
pub(super) const UNDECODED_TITLE_MEMBER: &str = "undecoded_title";
/// Original bytes for an undecodable muxing application.
pub(super) const UNDECODED_MUXING_APPLICATION_MEMBER: &str = "undecoded_muxing_application";
/// Original bytes for an undecodable writing application.
pub(super) const UNDECODED_WRITING_APPLICATION_MEMBER: &str = "undecoded_writing_application";
