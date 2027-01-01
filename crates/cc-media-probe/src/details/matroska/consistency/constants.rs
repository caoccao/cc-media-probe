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

//! Sizes, counts and bounds of the consistency check of a Matroska report (RFC 8794 sections 4 to 7; RFC 9559 section
//! 5.1).

/// How many quantities can be beyond the exact range by the first segment's timing: the duration and the bit rate.
pub(super) const QUANTITIES: u64 = 2;
/// The octets of the shortest IDs, those of a `TrackEntry` and of what most of its elements are (RFC 9559 section
/// 5.1.4.1).
pub(super) const ONE_OCTET: u64 = 1;
/// The octets of the IDs of the elements of the EBML header and of most of those of an `Info` (RFC 8794 section 11.2;
/// RFC 9559 section 5.1.2).
pub(super) const TWO_OCTETS: u64 = 2;
/// The octets of the IDs of the `TimestampScale`, of what names a linked segment and of the `CodecName` (RFC 9559
/// sections 5.1.2 and 5.1.4.1).
pub(super) const THREE_OCTETS: u64 = 3;
/// The octets of the IDs of an EBML header, a `Segment`, an `Info` and a `Tracks` (RFC 8794 section 11.2.1; RFC 9559
/// section 5.1).
pub(super) const FOUR_OCTETS: u64 = 4;
/// The most octets of a size (RFC 8794 section 6).
pub(super) const LONGEST_SIZE: u32 = 8;
/// The bits of each octet of a size that hold its value (RFC 8794 section 4).
pub(super) const SIZE_BITS: u32 = 7;
/// How far the largest size that a field can state lies below the number of values that its bits have: the last one, of
/// ones alone, says that the size is unknown (RFC 8794 section 6.2).
pub(super) const BEYOND_THE_LARGEST_SIZE: u64 = 2;
/// The fewest bytes that no unsigned integer has (RFC 8794 section 7.2).
pub(super) const BEYOND_A_NUMBER: u64 = 9;
/// At most three numeric identities or three mandatory flags beside `FlagEnabled` can need individual
/// length warnings in one choice (RFC 9559 section 5.1.4.1).
pub(super) const NUMBERS: usize = 3;
/// How many sizes of a segment one behind the other hold one that shares no factor with the duration but two, which
/// gives the largest parts of a rate. The numerator of a duration is the product of numbers of 53 and of 64 bits and of
/// a power of two, so it has fewer than 26 odd prime factors, and no 264 numbers in a row each share one with it.
pub(super) const SIZES_IN_A_ROW: u64 = 264;
/// The fewest bytes of an element: an ID and a size of one each (RFC 8794 sections 5 and 6).
pub(super) const LEAST_ELEMENT: u64 = 2;
/// The fewest bytes of an element of the EBML header: an ID of 2 and a size of one (RFC 8794 section 11.2).
pub(super) const LEAST_SETTING: u64 = 3;
/// The fewest bytes of an element whose text is none: an ID of 2, a size of one and a byte that UTF-8 does not have there
/// (RFC 9559 sections 5.1.2 and 5.1.4.1).
pub(super) const LEAST_UNDECODED_TEXT: u64 = 4;
/// How many versions the header of a document has: that of its type and the one that reads it (RFC 8794 section 11.2).
pub(super) const VERSIONS: usize = 2;
/// The most steps for the starts of a segment that suit its warnings. Beyond that not each of them is looked at.
pub(super) const MOST_WORK: usize = 1 << 20;
/// The most entries for which each choice of identity and flag warnings is examined.
pub(super) const MOST_ENTRIES: usize = 10;
/// An entry can account for its missing fields in at most two ways (consistency check).
pub(super) const ENTRY_ALTERNATIVES: usize = 2;
/// The elements around the entries that can lack one of theirs: the `Info` and the `Tracks` (RFC 9559 section 5.1).
pub(super) const MASTERS_BESIDE_ENTRIES: u64 = 2;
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
