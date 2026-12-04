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

//! The constants of the subtitle rules, each with the section of its source.

/// The byte order mark of UTF-8.
pub const UTF8_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];
/// The byte order mark of UTF-16 in little-endian order.
pub const UTF16_LITTLE_ENDIAN_MARK: &[u8] = &[0xFF, 0xFE];
/// The byte order mark of UTF-16 in big-endian order.
pub const UTF16_BIG_ENDIAN_MARK: &[u8] = &[0xFE, 0xFF];
/// What a character beyond ASCII becomes in the text that the rules match.
pub const NON_ASCII: u8 = 0x80;
/// A line feed.
pub const LINE_FEED: u8 = b'\n';
/// A carriage return.
pub const CARRIAGE_RETURN: u8 = b'\r';
/// The length of a carriage return and line feed.
pub const CRLF_LENGTH: usize = 2;
/// A space.
pub const SPACE: u8 = b' ';
/// A tab.
pub const TAB: u8 = b'\t';

/// The first line of a SubStation Alpha script (`kotus-ssa-v4-plus`, section 4).
pub const SCRIPT_INFORMATION: &[u8] = b"[Script Info]";
/// The file magic of WebVTT (W3C WebVTT, section 4.1).
pub const WEBVTT_MAGIC: &[u8] = b"WEBVTT";
/// The first line of a VobSub index file, to its version (the pinned codec draft, section 5.1).
pub const VOBSUB_FIRST_LINE: &[u8] = b"# VobSub index file, v7";
/// The start tag of a USF document's root element, without its end (`titlevision-usf`).
pub const USF_ROOT: &[u8] = b"<USFSubtitles";
/// The end of a tag or declaration.
pub const MARKUP_CLOSE: u8 = b'>';
/// The `/` of an empty-element tag, which `>` follows (section 3.1).
pub const SOLIDUS: u8 = b'/';
/// The white space of XML, `S`: a space, a tab, a carriage return and a line feed, and no other (section 2.3).
pub const XML_WHITE_SPACE: [u8; 4] = *b" \t\r\n";
/// The length of a line terminator of one character.
pub const TERMINATOR_LENGTH: usize = 1;

/// The cues of a full SubRip run, a choice of the proposal.
pub const SUBRIP_RUN: usize = 3;
/// The least SubRip cue: a counter of one digit, its line feed, a time line of one-digit hours, its line feed, a line
/// of one character, its line feed and a blank line, 33 characters (`loc-subrip`).
pub const SMALLEST_SUBRIP_CUE: usize = 33;
/// The characters of a cue's counter and time line that judge it, the last of a run: 29.
pub const SUBRIP_CUE_HEADER: usize = 29;
/// The least characters of a SubRip cue after its time line: its line feed, a character of text, the text line's line
/// feed and the blank line's, 4, so that `SUBRIP_CUE_HEADER` and these make `SMALLEST_SUBRIP_CUE`.
pub const SUBRIP_CUE_REST: usize = 4;

/// The lines of a full MicroDVD run, a choice of the proposal.
pub const MICRODVD_RUN: usize = 3;
/// The least start of a MicroDVD line, `{0}{0}` (`multimedia-wiki-microdvd`).
pub const SMALLEST_MICRODVD_LINE: usize = 6;

/// The segment header's magic number "PG" (`thescorpius-pgs`).
pub const PGS_MAGIC: &[u8] = b"PG";
/// The length of a segment header.
pub const PGS_HEADER_LENGTH: usize = 13;
/// Where the segment type is.
pub const PGS_TYPE_AT: usize = 10;
/// Where the segment size is.
pub const PGS_SIZE_AT: usize = 11;
/// The segment types: palette, object, presentation composition, window and end.
pub const PGS_TYPES: &[u8] = &[0x14, 0x15, 0x16, 0x17, 0x80];
/// The presentation composition segment, which starts a display set.
pub const PGS_COMPOSITION: u8 = 0x16;
/// The segments of a full run, a choice of the proposal.
pub const PGS_RUN: usize = 3;

/// The segment type of a dialog style segment (`jpo-jp-5339002`, figure 12).
pub const TEXT_STYLE: u8 = 0x81;
/// The segment type of a dialog presentation segment.
pub const TEXT_PRESENTATION: u8 = 0x82;
/// The length of a segment descriptor: its type and its 16-bit length.
pub const TEXT_DESCRIPTOR_LENGTH: usize = 3;
/// Where the length is.
pub const TEXT_LENGTH_AT: usize = 1;
/// The length of the number of dialog presentation segments (figure 11).
pub const SEGMENT_COUNT_LENGTH: usize = 2;
/// The segments of a full run: the style segment and a presentation segment.
pub const TEXT_RUN: usize = 2;

/// In a template of a line's start, one digit or more.
pub const MANY_DIGITS: u8 = b'H';
/// In a template, one digit.
pub const ONE_DIGIT: u8 = b'D';
/// The template of a SubRip counter.
pub const SUBRIP_COUNTER: &[u8] = b"H";
/// The template of a SubRip time line (`loc-subrip`, "00:00:00,000 --> 00:00:00,000").
pub const SUBRIP_TIMES: &[u8] = b"H:DD:DD,DDD --> H:DD:DD,DDD";
/// The template of a MicroDVD line's start.
pub const MICRODVD_TEMPLATE: &[u8] = b"{H}{H}";
