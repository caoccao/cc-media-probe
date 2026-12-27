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

//! The constants of the rules of the subtitle formats of text, each with its source (`docs/design/detection.md`
//! sections 3 and 6).

/// What a character outside ASCII becomes in the text that the rules match, whichever it is, where they read each code
/// unit outside ASCII as one such character.
pub(crate) const NON_ASCII: u8 = 0x80;
/// What a character outside ASCII that starts an XML name becomes in the text of an XML document decoded as Unicode,
/// `[4] NameStartChar` (W3C XML 1.0, Fifth Edition, section 2.3).
pub(crate) const NAME_START_OUTSIDE_ASCII: u8 = 0x81;
/// What a character outside ASCII that continues an XML name and cannot start one becomes, those that `[4a] NameChar`
/// adds to `[4] NameStartChar` (section 2.3).
pub(crate) const NAME_OUTSIDE_ASCII: u8 = 0x82;
/// What any other XML character outside ASCII becomes, `[2] Char` (section 2.2).
pub(crate) const OTHER_OUTSIDE_ASCII: u8 = 0x83;
/// What a code unit that is part of no XML character becomes: a byte of an ill-formed UTF-8 sequence, an unpaired
/// surrogate, U+FFFE or U+FFFF (section 2.2, `[2] Char`; section 4.3.3: "it is a fatal error if an entity encoded in
/// UTF-8 contains any ill-formed code unit sequences").
pub(crate) const NO_CHARACTER: u8 = 0x84;
/// The classes of characters outside ASCII, in the order of their values, from `NON_ASCII` to `NO_CHARACTER`.
pub(crate) const OUTSIDE_ASCII: [u8; 5] = [
  NON_ASCII,
  NAME_START_OUTSIDE_ASCII,
  NAME_OUTSIDE_ASCII,
  OTHER_OUTSIDE_ASCII,
  NO_CHARACTER,
];
/// The most bytes of a UTF-8 sequence, and so the most code units of any character that the text decodes (the Unicode
/// Standard, section 3.9, Table 3-7).
pub(crate) const LONGEST_SEQUENCE: usize = 4;
/// The most bytes of a UTF-8 sequence that the bytes read hold where they end inside it, one fewer than the longest's.
pub(crate) const LONGEST_CUT_SEQUENCE: usize = 3;
/// The bytes that continue a UTF-8 sequence after its first (section 3.9, Table 3-7).
pub(crate) const CONTINUATION_BYTES: std::ops::RangeInclusive<u8> = 0x80..=0xBF;
/// The high-surrogate code units of UTF-16, each the first of a surrogate pair (section 3.8, D71).
pub(crate) const HIGH_SURROGATES: std::ops::RangeInclusive<u16> = 0xD800..=0xDBFF;
/// The low-surrogate code units of UTF-16, each the second of a surrogate pair (section 3.8, D73).
pub(crate) const LOW_SURROGATES: std::ops::RangeInclusive<u16> = 0xDC00..=0xDFFF;
/// The code units of a surrogate pair (section 3.9, D91).
pub(crate) const SURROGATE_PAIR_UNITS: usize = 2;
/// The last character of ASCII.
pub(crate) const LAST_ASCII: u8 = 0x7F;
/// A line feed.
pub(crate) const LINE_FEED: u8 = b'\n';
/// A carriage return.
pub(crate) const CARRIAGE_RETURN: u8 = b'\r';
/// The characters that end a line: a line feed, a carriage return, or both, a carriage return first.
pub(crate) const LINE_TERMINATORS: [u8; 2] = [LINE_FEED, CARRIAGE_RETURN];
/// The length of a carriage return and a line feed.
pub(crate) const CARRIAGE_RETURN_LINE_FEED_LENGTH: usize = 2;
/// The length of a line terminator of one character.
pub(crate) const TERMINATOR_LENGTH: usize = 1;
/// A space.
pub(crate) const SPACE: u8 = b' ';
/// A tab.
pub(crate) const TAB: u8 = b'\t';
/// The characters that may follow the magic of WebVTT and the version of a VobSub index file: a space, a tab and a
/// line terminator.
pub(crate) const AFTER_MAGIC: [u8; 4] = [SPACE, TAB, LINE_FEED, CARRIAGE_RETURN];

/// The first line of a SubStation Alpha script (`kotus-ssa-v4-plus`, section 4: "The line that says "[Script Info]"
/// must be the first line").
pub(crate) const SCRIPT_INFORMATION: &[u8] = b"[Script Info]";
/// The file magic of WebVTT (W3C WebVTT, section 4.1).
pub(crate) const WEBVTT_MAGIC: &[u8] = b"WEBVTT";
/// The first line of a VobSub index file, to its version (`ietf-draft-cellar-codec`, section 5.1: "# VobSub index
/// file, v7 (do not modify this line!)").
pub(crate) const VOBSUB_FIRST_LINE: &[u8] = b"# VobSub index file, v7";
/// The start tag of a USF document's root element, without its end (`titlevision-usf`).
pub(crate) const USF_ROOT: &[u8] = b"<USFSubtitles";
/// The end of a tag or a declaration.
pub(crate) const MARKUP_CLOSE: u8 = b'>';
/// The `/` of an empty-element tag, which `>` follows (W3C XML 1.0, section 3.1, `[44] EmptyElemTag`).
pub(crate) const SOLIDUS: u8 = b'/';
/// The white space of XML, `[3] S`: a space, a tab, a carriage return and a line feed, and no other (section 2.3).
pub(crate) const XML_WHITE_SPACE: [u8; 4] = *b" \t\r\n";

/// The cues of a full SubRip run, a choice of the proposal.
pub(crate) const SUBRIP_RUN: usize = 3;
/// The least SubRip cue: a counter of one digit, its line feed, a time line of one-digit hours, its line feed, a line
/// of one character, its line feed and a blank line, 33 characters (`loc-subrip`).
pub(crate) const SMALLEST_SUBRIP_CUE: usize = 33;
/// The characters of a cue's counter and time line that judge it, the last of a run, with the character after its end
/// time: 30.
pub(crate) const SUBRIP_CUE_HEADER: usize = 30;
/// The least characters of a SubRip cue after its time line's terminator: a character of text, the text line's line
/// feed and the blank line's, 3, so that `SUBRIP_CUE_HEADER` and these make `SMALLEST_SUBRIP_CUE`.
pub(crate) const SUBRIP_CUE_REST: usize = 3;

/// The lines of a full MicroDVD run, a choice of the proposal.
pub(crate) const MICRODVD_RUN: usize = 3;
/// The least start of a MicroDVD line, `{0}{0}` (`multimedia-wiki-microdvd`).
pub(crate) const SMALLEST_MICRODVD_LINE: usize = 6;

/// In a template of a line's start, one digit or more.
pub(crate) const MANY_DIGITS: u8 = b'H';
/// In a template, one digit.
pub(crate) const ONE_DIGIT: u8 = b'D';
/// The template of a SubRip counter.
pub(crate) const SUBRIP_COUNTER: &[u8] = b"H";
/// In a template, the character that ends what it matches on its line: a line terminator, a space or a tab.
pub(crate) const SEPARATOR: u8 = b'S';
/// The characters that `SEPARATOR` stands for.
pub(crate) const SEPARATORS: [u8; 4] = [LINE_FEED, CARRIAGE_RETURN, SPACE, TAB];
/// The template of a SubRip time line (`loc-subrip`, "00:00:00,000 --> 00:00:00,000"), and the line terminator, the
/// space or the tab after its end time, as the review of the third part of plan Phase 3, task 18, asked, which read
/// three cues whose end times `00:00:01,0000` hold a fourth digit identify SubRip.
pub(crate) const SUBRIP_TIMES: &[u8] = b"H:DD:DD,DDD --> H:DD:DD,DDDS";
/// The template of a MicroDVD line's start (`multimedia-wiki-microdvd`, `{START_FRAME}{END_FRAME}`).
pub(crate) const MICRODVD_TEMPLATE: &[u8] = b"{H}{H}";
