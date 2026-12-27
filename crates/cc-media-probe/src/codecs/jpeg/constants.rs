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

//! ITU-T T.81, sections B.1.1.3, B.2.2, B.2.4 and B.3.2, ITU-T T.871 section 6.3 and OpenDML section 7.0: the codes and
//! lengths of a JPEG image's markers and segments that the reader gives meaning to, and its continuation charge.

/// The continuation charge of the JPEG reader (plan section 7.4): its header's fields with every component
/// specification of the largest frame header, and the place of its walk.
pub(super) const CHARGE: usize = 808;
/// The byte that begins every marker, X'FF', which may also precede a marker as a fill byte (section B.1.1.2).
pub(super) const MARKER: u8 = 0xff;
/// The second byte of SOI, the start-of-image marker (Table B.1).
pub(super) const START_OF_IMAGE: u8 = 0xd8;
/// The second byte of EOI, the end-of-image marker, which ends an image of tables alone before any frame (section B.5).
pub(super) const END_OF_IMAGE: u8 = 0xd9;
/// The second bytes of the table-specification and miscellaneous segments that may precede a frame header and that
/// the reader passes over by their lengths: DHT, DAC, DQT, DRI and COM (section B.2.4).
pub(super) const PASSED_SEGMENTS: [u8; 5] = [0xc4, 0xcc, 0xdb, 0xdd, 0xfe];
/// The second byte of DRI, whose segment length `Lr` is 4 (Table B.7).
pub(super) const DEFINE_RESTART_INTERVAL: u8 = 0xdd;
/// `Lr`, the length of every DRI segment (Table B.7).
pub(super) const RESTART_INTERVAL_LENGTH: u16 = 4;
/// The second byte of DAC, whose segment length `La` is 2 + 2 × n, even (Table B.6).
pub(super) const DEFINE_CONDITIONING: u8 = 0xcc;
/// The second bytes of the application segments APP0 to APP15, passed over but for APP0's JFIF and `AVI1` fields
/// (section B.2.4.6).
pub(super) const APPLICATION_SEGMENTS: std::ops::RangeInclusive<u8> = 0xe0..=0xef;
/// The second byte of APP0, which the JFIF and the OpenDML segments are (ITU-T T.871 section 6.3; OpenDML section 7.0).
pub(super) const APPLICATION_ZERO: u8 = 0xe0;
/// The bytes of a segment's length parameter, which counts itself (section B.1.1.4).
pub(super) const LENGTH_FIELD: usize = 2;
/// The bytes of a frame header before its component specifications: `Lf`, `P`, `Y`, `X` and `Nf` (Figure B.3).
pub(super) const FIXED_FRAME_HEADER: usize = 8;
/// The largest `Lf`, 8 + 3 × 255, that of a frame header of the most components (Table B.2).
pub(super) const LARGEST_FRAME_HEADER: u16 = 773;
/// The bytes of one component specification: `Ci`, `Hi` and `Vi` together, and `Tqi` (Figure B.3).
pub(crate) const COMPONENT_LENGTH: usize = 3;
/// The most component specifications that a frame header holds, those of an `Nf` of 255 (Table B.2).
pub(super) const MOST_COMPONENTS: usize = 255;
/// The bytes of the identifiers of the APP0 segments that the reader reads: `AVI1`, and JFIF's without its zero.
pub(super) const IDENTIFIER_LENGTH: usize = 4;
/// The identifier of the OpenDML APP0 segment, "the characters 'A', 'V', 'I', '1'" (OpenDML section 7.0).
pub(super) const AVI1_IDENTIFIER: [u8; IDENTIFIER_LENGTH] = *b"AVI1";
/// The identifier of the JFIF APP0 segment, X'4A', X'46', X'49', X'46', before its terminating X'00' (ITU-T T.871
/// section 6.3).
pub(super) const JFIF_IDENTIFIER: [u8; IDENTIFIER_LENGTH] = *b"JFIF";
/// The fewest bytes of a JFIF APP0 segment after its length: an `Lp` of 16 + 3 × k (ITU-T T.871 section 6.3).
pub(super) const JFIF_PAYLOAD: usize = 14;
