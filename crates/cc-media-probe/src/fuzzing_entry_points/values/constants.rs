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

//! The layout of the values' target's input and the outcomes that its entry point names (`docs/design/test-kit.md`
//! sections 6.2 and 6.3).

use crate::StreamKind;
use crate::model::{CodecNamespace, DynamicRangeTransfer, Provenance, TextEncoding};

/// The values' target's code of a three-letter code of ISO 639-2.
pub const ISO639_CODE: u8 = 0;
/// The values' target's code of a BCP 47 tag.
pub const BCP47_TAG: u8 = 1;
/// The values' target's code of a legacy Matroska language.
pub const MATROSKA_LANGUAGE: u8 = 2;
/// The values' target's code of a declared media type.
pub const MEDIA_TYPE: u8 = 3;
/// The values' target's code of a time stored in ticks.
pub const TICKS: u8 = 4;
/// The values' target's code of the arithmetic of two exact fractions.
pub const ARITHMETIC: u8 = 5;
/// The values' target's code of an instant counted from an epoch.
pub const INSTANT: u8 = 6;
/// The values' target's code of a WAVEFORMATEXTENSIBLE channel mask.
pub const CHANNEL_MASK: u8 = 7;
/// The values' target's code of ITU-T H.273 code points.
pub const COLOR: u8 = 8;
/// The values' target's code of a GUID as stored.
pub const GUID: u8 = 9;
/// The values' target's code of a four-character code.
pub const FOUR_CHARACTER_CODE: u8 = 10;
/// The values' target's code of a fixed-point number.
pub const FIXED_POINT: u8 = 11;
/// The values' target's code of a text's bytes, decoded (plan Phase 3, task 12).
pub const TEXT: u8 = 12;
/// The values' target's code of a codec code as its container stores it, which the codec registry reads (plan Phase
/// 4, task 2).
pub const CODEC_CODE: u8 = 13;
/// Each conversion by the name that a fixture's route gives it, with the code that the values' target's input
/// encoding writes (section 6.2, "Names, not codes"), as plan Phase 3, task 20's review asked, which found no fixture
/// seeding the target.
pub const VALUE_REPRESENTATIONS: [(&str, u8); 14] = [
  ("iso_639_2_code", ISO639_CODE),
  ("bcp_47_tag", BCP47_TAG),
  ("matroska_language", MATROSKA_LANGUAGE),
  ("media_type", MEDIA_TYPE),
  ("ticks", TICKS),
  ("arithmetic", ARITHMETIC),
  ("instant", INSTANT),
  ("channel_mask", CHANNEL_MASK),
  ("color", COLOR),
  ("guid", GUID),
  ("four_character_code", FOUR_CHARACTER_CODE),
  ("fixed_point", FIXED_POINT),
  ("text", TEXT),
  ("codec_code", CODEC_CODE),
];
/// The bytes that each conversion of a fixed layout reads after the parameters of a seed's route, by its code
/// (section 6.2): a time in ticks, three 64-bit integers; two fractions, four; an instant's count, after its epoch and
/// unit; a channel mask and a channel count, 32 and 16 bits; three code points and the range's byte; a GUID as
/// stored; a four-character code; and a fixed-point number's integer and its byte of fraction bits. A seed's bytes are
/// exactly these, so that the conversion reads every byte of its region, as the maintainer chose at the second review
/// of plan Phase 3, task 20.
pub const FIXED_LAYOUTS: [(u8, usize); 8] = [
  (TICKS, 24),
  (ARITHMETIC, 32),
  (INSTANT, 8),
  (CHANNEL_MASK, 6),
  (COLOR, 4),
  (GUID, GUID_STORED_BYTES),
  (FOUR_CHARACTER_CODE, 4),
  (FIXED_POINT, 9),
];
/// The masks that a seed's text route may give in the byte-order-mark mode: those whose bits name only the Unicode
/// encoding schemes of `KNOWN_ENCODINGS`, below 2 to the power of `UNICODE_SCHEMES`.
pub const BYTE_ORDER_MARK_MASKS: u8 = 32;

/// The encodings that a text's first byte names, modulo the number of modes: the five Unicode encoding schemes
/// first, which a byte-order mark names, then the three single-byte encodings (plan D22).
pub const KNOWN_ENCODINGS: [TextEncoding; 8] = [
  TextEncoding::Utf8,
  TextEncoding::Utf16LittleEndian,
  TextEncoding::Utf16BigEndian,
  TextEncoding::Utf32LittleEndian,
  TextEncoding::Utf32BigEndian,
  TextEncoding::Iso8859Part1,
  TextEncoding::Windows1252,
  TextEncoding::MacRoman,
];
/// The encodings of `KNOWN_ENCODINGS` that a byte-order mark can name, the Unicode encoding schemes.
pub const UNICODE_SCHEMES: usize = 5;
/// The text mode that decodes in an encoding that the file names and no decoder reads.
pub const NAMED_MODE: u8 = 8;
/// The text mode that guesses, UTF-8 first and then Windows-1252, the default legacy text encoding.
pub const GUESS_MODE: u8 = 9;
/// The text mode that guesses without UTF-8, in a legacy text encoding that no decoder reads.
pub const NAMED_GUESS_MODE: u8 = 10;
/// The text mode that decodes after the byte-order mark at the text's start, in the encoding that it names: the byte
/// after the mode is a mask whose bits from the lowest permit the Unicode encoding schemes of `KNOWN_ENCODINGS`, as a
/// field allows only some, and the text follows it.
pub const BYTE_ORDER_MARK_MODE: u8 = 11;
/// The number of text modes, which the first byte chooses modulo.
pub const TEXT_MODES: u8 = 12;
/// The name of the encoding that the named modes give, which no in-house decoder reads.
pub const NAMED_ENCODING: &str = "KOI8-R";
/// The byte-order mark, U+FEFF, that a text's model encodes in each Unicode encoding scheme.
pub const BYTE_ORDER_MARK: &str = "\u{feff}";
/// The byte sequences of UTF-8 by their first byte (RFC 3629 section 4): each first byte's range, the range of the
/// second byte, and the number of tail bytes after the second, each of `UTF8_TAIL`; an ASCII byte stands alone.
pub const UTF8_SEQUENCES: [(std::ops::RangeInclusive<u8>, std::ops::RangeInclusive<u8>, usize); 8] = [
  (0xc2..=0xdf, 0x80..=0xbf, 0),
  (0xe0..=0xe0, 0xa0..=0xbf, 1),
  (0xe1..=0xec, 0x80..=0xbf, 1),
  (0xed..=0xed, 0x80..=0x9f, 1),
  (0xee..=0xef, 0x80..=0xbf, 1),
  (0xf0..=0xf0, 0x90..=0xbf, 2),
  (0xf1..=0xf3, 0x80..=0xbf, 2),
  (0xf4..=0xf4, 0x80..=0x8f, 2),
];
/// The range of a UTF-8 tail byte (RFC 3629 section 4).
pub const UTF8_TAIL: std::ops::RangeInclusive<u8> = 0x80..=0xbf;
/// The largest ASCII byte.
pub const LARGEST_ASCII: u8 = 0x7f;
/// The high surrogates of UTF-16, each followed by a low one (RFC 2781 section 2.2).
pub const HIGH_SURROGATES: std::ops::RangeInclusive<u32> = 0xd800..=0xdbff;
/// The surrogate code points, which no scalar value is (the Unicode Standard 18.0.0, section 3.9, D90 and D91).
pub const SURROGATES: std::ops::RangeInclusive<u32> = 0xd800..=0xdfff;
/// The low surrogates of UTF-16 (RFC 2781 section 2.2).
pub const LOW_SURROGATES: std::ops::RangeInclusive<u32> = 0xdc00..=0xdfff;
/// The largest code point (the Unicode Standard 18.0.0, section 3.4, D9).
pub const LARGEST_CODE_POINT: u32 = 0x10_ffff;

/// The epochs from which an instant of the values' target counts, which its byte chooses modulo their number.
pub const EPOCHS: usize = 3;
/// The units in which an instant of the values' target counts, which its byte chooses modulo their number.
pub const TIME_UNITS: usize = 3;
/// The ranges of a color description of the values' target, which its byte chooses modulo their number: none
/// stated, limited and full.
pub const RANGES: u8 = 3;
/// The range byte of a color description that states a limited range.
pub const LIMITED_RANGE: u8 = 1;
/// The first byte of a fixed-point number of the values' target that chooses one of `WIDE_FRACTION_BITS` rather than
/// giving the fraction bits itself, 0 to 128.
pub const FIRST_WIDE_CHOICE: u8 = 129;
/// The fraction bits that a byte from `FIRST_WIDE_CHOICE` on chooses, modulo their number: the most whose power of 2 has
/// at most 10,000 digits, the fewest whose power has more, and the most that a fixed-point number may have.
pub const WIDE_FRACTION_BITS: [u32; 3] = [33_219, 33_220, u32::MAX];
/// The bits of 10^10000, the least number with more digits than an exact value's part may have (`json-output.md`
/// section 8): 2^33,219 < 10^10,000 < 2^33,220, so a power of 2 from 2^33,220 on has more digits.
pub const DIGITS_BOUND_BITS: u32 = 33_220;
/// The hexadecimal digits of a byte.
pub const BYTE_DIGITS: usize = 2;
/// The radix of hexadecimal digits.
pub const HEXADECIMAL_RADIX: u32 = 16;
/// Between the fields of a GUID's registry form.
pub const GUID_SEPARATOR: char = '-';

/// The outcome of an input that a conversion turned into a value whose every check held.
pub const CONVERTED: &str = "converted";
/// The outcome of an input that a conversion gave no value for, as its rules ask.
pub const REFUSED: &str = "refused";

/// The letters of a code of ISO 639-2.
pub const CODE_LETTERS: usize = 3;
/// The letters of a Matroska country code (RFC 9559 section 13).
pub const COUNTRY_LETTERS: usize = 2;
/// The code of an undetermined language, which gives no tag alone.
pub const UNDETERMINED: &str = "und";
/// Between the subtags of a tag, and between a legacy Matroska language's code and its country.
pub const SUBTAG_SEPARATOR: char = '-';
/// Before each of a declared media type's parameters.
pub const PARAMETER_SEPARATOR: u8 = b';';
/// Between a media type's type and subtype.
pub const TYPE_SEPARATOR: u8 = b'/';
/// Between a parameter's name and its value.
pub const VALUE_SEPARATOR: u8 = b'=';
/// Opens and closes a quoted value.
pub const DOUBLE_QUOTE: u8 = b'"';
/// Takes the next byte of a quoted value as it is.
pub const BACKSLASH: u8 = b'\\';
/// The white space that may stand around a parameter's `;` (RFC 9110 section 5.6.3).
pub const OPTIONAL_WHITE_SPACE: &str = " \t";
/// The characters but letters and digits that a restricted name may hold after its first (RFC 6838 section 4.2).
pub const RESTRICTED_SYMBOLS: &str = "!#$&-^_.+";
/// The characters but letters and digits of a token (RFC 9110 section 5.6.2).
pub const TOKEN_CHARACTERS: &str = "!#$%&'*+-.^_`|~";
/// The first visible character, which a quoted value holds from.
pub const VISIBLE_START: u8 = 0x21;
/// The last visible character.
pub const VISIBLE_END: u8 = 0x7E;
/// The first byte of `obs-text`, which a quoted value holds too.
pub const OBSOLETE_TEXT_START: u8 = 0x80;
/// Codes of ISO 639-2 and the primary language subtag of each, taken from the code list by hand (`loc-iso-639-2`),
/// apart from the generated table: both codes of languages whose codes differ, codes without an ISO 639-1 code, the
/// special codes, and three-letter codes that the list does not hold, which give themselves.
pub const SAMPLE_CODES: [(&str, &str); 28] = [
  ("ger", "de"),
  ("deu", "de"),
  ("fre", "fr"),
  ("fra", "fr"),
  ("chi", "zh"),
  ("zho", "zh"),
  ("tib", "bo"),
  ("bod", "bo"),
  ("wel", "cy"),
  ("cym", "cy"),
  ("arm", "hy"),
  ("hye", "hy"),
  ("cze", "cs"),
  ("ces", "cs"),
  ("dut", "nl"),
  ("nld", "nl"),
  ("eng", "en"),
  ("jpn", "ja"),
  ("spa", "es"),
  ("ace", "ace"),
  ("sgn", "sgn"),
  ("mis", "mis"),
  ("mul", "mul"),
  ("zxx", "zxx"),
  ("yue", "yue"),
  ("qaa", "qaa"),
  ("qtz", "qtz"),
  ("abc", "abc"),
];
/// The terminology codes of ISO 639-2 that differ from the bibliographic codes of their languages, taken from the code
/// list by hand, which a legacy Matroska language may not write (RFC 9559 section 12).
pub const TERMINOLOGY_CODES: [&str; 20] = [
  "bod", "ces", "cym", "deu", "ell", "eus", "fas", "fra", "hye", "isl", "kat", "mkd", "mri", "msa", "mya", "nld",
  "ron", "slk", "sqi", "zho",
];
/// Region subtags of two letters that the IANA Language Subtag Registry holds: assigned, exceptionally reserved,
/// private use, alone and in a range, and deprecated.
pub const KNOWN_REGIONS: [&str; 12] = ["CA", "GB", "US", "DE", "EU", "AC", "AA", "ZZ", "QM", "XK", "BU", "YU"];
/// Two letters that the registry holds as no region subtag: unassigned, and the synonym of `GB`, which a legacy
/// Matroska country gives as `GB`.
pub const UNASSIGNED_REGIONS: [&str; 4] = ["AB", "OO", "QL", "UK"];
/// The country of the United Kingdom that a legacy Matroska value may write.
pub const UNITED_KINGDOM: &str = "UK";
/// The region subtag that it gives.
pub const GREAT_BRITAIN: &str = "GB";
/// The grandfathered tags of RFC 5646 section 2.1, taken from the RFC by hand, apart from the library's list.
pub const GRANDFATHERED_TAGS: [&str; 26] = [
  "en-GB-oed",
  "i-ami",
  "i-bnn",
  "i-default",
  "i-enochian",
  "i-hak",
  "i-klingon",
  "i-lux",
  "i-mingo",
  "i-navajo",
  "i-pwn",
  "i-tao",
  "i-tay",
  "i-tsu",
  "sgn-BE-FR",
  "sgn-BE-NL",
  "sgn-CH-DE",
  "art-lojban",
  "cel-gaulish",
  "no-bok",
  "no-nyn",
  "zh-guoyu",
  "zh-hakka",
  "zh-min",
  "zh-min-nan",
  "zh-xiang",
];
/// The singleton of private use.
pub const PRIVATE_USE_SINGLETON: &str = "x";
/// The letters of a primary language subtag: `2*3ALPHA / 4ALPHA / 5*8ALPHA`.
pub const LANGUAGE_LENGTHS: std::ops::RangeInclusive<usize> = 2..=8;
/// The most letters of a primary language subtag that extended language subtags may follow.
pub const SHORT_LANGUAGE_LETTERS: usize = 3;
/// The letters of an extended language subtag.
pub const EXTENDED_LETTERS: usize = 3;
/// The most extended language subtags.
pub const MOST_EXTENDED_LANGUAGES: usize = 3;
/// The letters of a script subtag, and the characters of a variant that starts with a digit.
pub const SCRIPT_LETTERS: usize = 4;
/// The letters of a region subtag of ISO 3166-1.
pub const REGION_LETTERS: usize = 2;
/// The digits of a region subtag of UN M.49.
pub const REGION_DIGITS: usize = 3;
/// The characters of a variant that starts with a letter: `5*8alphanum`.
pub const VARIANT_LENGTHS: std::ops::RangeInclusive<usize> = 5..=8;
/// The characters of a subtag of an extension: `2*8alphanum`.
pub const EXTENSION_LENGTHS: std::ops::RangeInclusive<usize> = 2..=8;
/// The most characters of a subtag of private use.
pub const LONGEST_PRIVATE_SUBTAG: usize = 8;
/// The most a magnitude of a rational's part may be, 2^53 - 1 (R24).
pub const LARGEST_EXACT: u128 = 9_007_199_254_740_991;

/// The year from which the instants of the values' target are counted, as Unix time counts them.
pub const UNIX_EPOCH_YEAR: i64 = 1970;
/// The years of the epochs of the values' target, in the order of its epoch byte: ASF, ISO base media and EBML.
pub const EPOCH_YEARS: [i64; 3] = [1601, 1904, 2001];
/// The first year that a UTC time holds.
pub const FIRST_YEAR: i64 = 0;
/// The year after the last that a UTC time holds.
pub const YEAR_AFTER_LAST: i64 = 10_000;
/// The nanoseconds of each unit of the values' target, in the order of its unit byte: seconds, 100-nanosecond
/// intervals and nanoseconds.
pub const UNIT_NANOSECONDS: [i128; 3] = [1_000_000_000, 100, 1];
/// The nanoseconds of a second.
pub const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;
/// The seconds of a day, which every count of an epoch takes as 86,400.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// The days of a common year of the Gregorian calendar.
pub const DAYS_PER_YEAR: i64 = 365;
/// The years of the Gregorian calendar's cycles of leap years: every fourth year, but not every hundredth, but every
/// four hundredth.
pub const LEAP_YEAR_CYCLES: [i64; 3] = [4, 100, 400];

/// The speakers of a WAVEFORMATEXTENSIBLE channel mask, by their serialized names, from the least significant bit up.
pub const MASK_SPEAKER_NAMES: [&str; 18] = [
  "front_left",
  "front_right",
  "front_center",
  "low_frequency",
  "back_left",
  "back_right",
  "front_left_of_center",
  "front_right_of_center",
  "back_center",
  "side_left",
  "side_right",
  "top_center",
  "top_front_left",
  "top_front_center",
  "top_front_right",
  "top_back_left",
  "top_back_center",
  "top_back_right",
];

/// The code points of ITU-T H.273 (07/2024) that each of its Tables 2 to 4 defines, the primaries first.
pub const DEFINED_CODE_POINTS: [&[u8]; 3] = [
  &[1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 22],
  &[1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18],
  &[0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
];
/// The code point "Unspecified" of each table.
pub const UNSPECIFIED: u8 = 2;
/// The transfer characteristics that classify a dynamic range, and the range of each: the perceptual quantizer and
/// hybrid log-gamma (ITU-T H.273 Table 3).
pub const DYNAMIC_RANGE_TRANSFERS: [(u8, DynamicRangeTransfer); 2] = [
  (16, DynamicRangeTransfer::PerceptualQuantizer),
  (18, DynamicRangeTransfer::HybridLogGamma),
];
/// The provenances that the input of a color description chooses from.
pub const PROVENANCES: [Provenance; 3] = [Provenance::Declared, Provenance::Bitstream, Provenance::Derived];
/// The most characters of a media type's type or subtype (RFC 6838 section 4.2).
pub const LONGEST_NAME: usize = 127;
/// The hexadecimal digits of each field of a GUID's registry form.
pub const GUID_FIELD_DIGITS: [usize; 5] = [8, 4, 4, 4, 12];
/// The bytes of a GUID as stored.
pub const GUID_STORED_BYTES: usize = 16;
/// The sign before the digits of a negative exact value's numerator.
pub const MINUS_SIGN: &str = "-";
/// No sign, before the digits of an exact value's numerator that is not negative.
pub const NO_SIGN: &str = "";

/// The namespaces of a codec code, which the first byte of its context names, modulo their number.
pub const CODEC_NAMESPACES: [CodecNamespace; 7] = [
  CodecNamespace::MatroskaCodecIdentifier,
  CodecNamespace::RiffFourCharacterCode,
  CodecNamespace::WaveFormatTag,
  CodecNamespace::WaveSubformat,
  CodecNamespace::IsoSampleEntry,
  CodecNamespace::Mpeg4ObjectType,
  CodecNamespace::QuickTimeCode,
];
/// The kinds of stream of a codec code, which the second byte of its context names, modulo their number.
pub const STREAM_KINDS: [StreamKind; 6] = [
  StreamKind::Video,
  StreamKind::Audio,
  StreamKind::Subtitle,
  StreamKind::Buttons,
  StreamKind::Data,
  StreamKind::Unknown,
];
/// The QuickTime codes whose object type names the codec, each with the kind of stream for which its source registers
/// it: `mp4v` in a video sample description and `mp4a` in a sound one (`apple-quicktime-file-format`).
pub const QUICKTIME_MPEG4_ENTRIES: [([u8; 4], StreamKind); 2] =
  [(*b"mp4v", StreamKind::Video), (*b"mp4a", StreamKind::Audio)];
/// The printable ASCII characters, the only ones of an EBML string element (RFC 8794 section 7.4).
pub const PRINTABLE_ASCII: std::ops::RangeInclusive<u8> = 0x20..=0x7e;
