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

//! Matroska and WebM detail member names (JSON section 8).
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
/// The fewest bytes of an EBML header that has a `DocType` alone, without its text, and of the header of a `Segment`:
/// an ID of 4 bytes and a size of one each, and the ID and the size of the `DocType` (RFC 8794 sections 5, 6 and
/// 11.2.6).
pub(super) const LEAST_HEADERS: u64 = 13;
/// The fewest bytes of an element: an ID and a size of one each (RFC 8794 sections 5 and 6).
pub(super) const LEAST_ELEMENT: u64 = 2;
/// The fewest bytes of an EBML header, a `Segment`, an `Info` or a `Tracks`: an ID of 4 and a size of one (RFC 8794
/// section 11.2.1; RFC 9559 sections 5.1, 5.1.2 and 5.1.4).
pub(super) const LEAST_MASTER: u64 = 5;
/// The fewest bytes from an element of the EBML header to the data of the `Segment`: its ID of 2, its size of one and
/// the header of the `Segment` (RFC 8794 section 11.2).
pub(super) const BEHIND_A_SETTING: u64 = 8;
/// The fewest bytes of a document that another one follows: the header of its EBML header and that of its `Segment`.
pub(super) const LEAST_DOCUMENT: u64 = 10;
/// The media type of a document with a stereoscopic video track (RFC 9559 section 27.18.3), which this version never
/// gives.
pub(super) const STEREOSCOPIC_VIDEO: &str = "video/matroska-3d";
/// Original bytes for an undecodable title.
pub(super) const UNDECODED_TITLE_MEMBER: &str = "undecoded_title";
/// Original bytes for an undecodable muxing application.
pub(super) const UNDECODED_MUXING_APPLICATION_MEMBER: &str = "undecoded_muxing_application";
/// Original bytes for an undecodable writing application.
pub(super) const UNDECODED_WRITING_APPLICATION_MEMBER: &str = "undecoded_writing_application";
