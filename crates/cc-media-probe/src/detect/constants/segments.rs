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

//! The constants of the rules of the subtitle streams of segments, PGS and HDMV TextST, each with its source.

/// The segment header's magic number "PG" (`thescorpius-pgs`).
pub(crate) const PGS_MAGIC: &[u8] = b"PG";
/// The length of a segment header.
pub(crate) const PGS_HEADER_LENGTH: usize = 13;
/// Where the segment type is.
pub(crate) const PGS_TYPE_AT: usize = 10;
/// Where the segment size is.
pub(crate) const PGS_SIZE_AT: usize = 11;
/// The segment types: palette, object, presentation composition, window and end.
pub(crate) const PGS_TYPES: &[u8] = &[0x14, 0x15, 0x16, 0x17, 0x80];
/// The presentation composition segment, which starts a display set.
pub(crate) const PGS_COMPOSITION: u8 = 0x16;
/// The segments of a full run, a choice of the proposal.
pub(crate) const PGS_RUN: usize = 3;

/// The segment type of a dialog style segment (`jpo-jp-5339002`, figure 12).
pub(crate) const TEXT_STYLE: u8 = 0x81;
/// The segment type of a dialog presentation segment.
pub(crate) const TEXT_PRESENTATION: u8 = 0x82;
/// The length of a segment descriptor: its type and its 16-bit length.
pub(crate) const TEXT_DESCRIPTOR_LENGTH: usize = 3;
/// Where the length is.
pub(crate) const TEXT_LENGTH_AT: usize = 1;
/// The length of the number of dialog presentation segments (figure 11).
pub(crate) const SEGMENT_COUNT_LENGTH: usize = 2;
/// The segments of a full run: the style segment and a presentation segment.
pub(crate) const TEXT_RUN: usize = 2;
