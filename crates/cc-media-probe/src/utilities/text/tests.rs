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
//! The tests of text decoding: the worked examples of the Unicode Standard 18.0.0, section 3.10 (D95 to D101), its
//! ill-formed example of section 3.9, every entry of the WHATWG indexes, and G3.4's rules. They need the formats' side
//! of the text layer, which repository builds and fuzzing compile, while the `serde` feature alone compiles only the
//! decoders.
#![cfg(any(fuzzing, cc_media_probe_repository))]

use super::tables::{MAC_ROMAN_UPPER_HALF, WINDOWS1252_UPPER_HALF};
use super::{Decoding, TextFinding, byte_order_mark, decode_text, decode_undeclared};
use crate::diagnostics::Severity;
use crate::input::Budget;
use crate::model::{EncodingName, TextEncoding};
use crate::{Limit, Limits};

/// The text of the worked examples of D90 to D101: U+004D, U+0430, U+4E8C and U+10302.
const EXAMPLE: &str = "M\u{430}\u{4e8c}\u{10302}";

/// The five Unicode encoding schemes, every one of whose marks a field of all five permits.
const UNICODE: [TextEncoding; 5] = [
  TextEncoding::Utf8,
  TextEncoding::Utf16BigEndian,
  TextEncoding::Utf16LittleEndian,
  TextEncoding::Utf32BigEndian,
  TextEncoding::Utf32LittleEndian,
];

/// The code points of the index `windows-1252` at commit `7d2e3e08e11f`, pointers 0 to 127, copied from the stored
/// `index-windows-1252.txt` of SHA-256 `2c5fa192…` (`docs/specs/manifest.tsv`), as the review of plan Phase 3, task 12,
/// asked for every entry.
const WINDOWS1252_INDEX: [u32; 128] = [
  0x20ac, 0x81, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039, 0x152, 0x8d, 0x17d, 0x8f,
  0x90, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc, 0x2122, 0x161, 0x203a, 0x153, 0x9d, 0x17e,
  0x178, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf, 0xb0, 0xb1,
  0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4,
  0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xcb, 0xcc, 0xcd, 0xce, 0xcf, 0xd0, 0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7,
  0xd8, 0xd9, 0xda, 0xdb, 0xdc, 0xdd, 0xde, 0xdf, 0xe0, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea,
  0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb, 0xfc, 0xfd,
  0xfe, 0xff,
];

/// The code points of the index `macintosh` at commit `7d2e3e08e11f`, pointers 0 to 127, copied from the stored
/// `index-macintosh.txt` of SHA-256 `5e2b0aa1…` (`docs/specs/manifest.tsv`).
const MAC_ROMAN_INDEX: [u32; 128] = [
  0xc4, 0xc5, 0xc7, 0xc9, 0xd1, 0xd6, 0xdc, 0xe1, 0xe0, 0xe2, 0xe4, 0xe3, 0xe5, 0xe7, 0xe9, 0xe8, 0xea, 0xeb, 0xed,
  0xec, 0xee, 0xef, 0xf1, 0xf3, 0xf2, 0xf4, 0xf6, 0xf5, 0xfa, 0xf9, 0xfb, 0xfc, 0x2020, 0xb0, 0xa2, 0xa3, 0xa7, 0x2022,
  0xb6, 0xdf, 0xae, 0xa9, 0x2122, 0xb4, 0xa8, 0x2260, 0xc6, 0xd8, 0x221e, 0xb1, 0x2264, 0x2265, 0xa5, 0xb5, 0x2202,
  0x2211, 0x220f, 0x3c0, 0x222b, 0xaa, 0xba, 0x3a9, 0xe6, 0xf8, 0xbf, 0xa1, 0xac, 0x221a, 0x192, 0x2248, 0x2206, 0xab,
  0xbb, 0x2026, 0xa0, 0xc0, 0xc3, 0xd5, 0x152, 0x153, 0x2013, 0x2014, 0x201c, 0x201d, 0x2018, 0x2019, 0xf7, 0x25ca,
  0xff, 0x178, 0x2044, 0x20ac, 0x2039, 0x203a, 0xfb01, 0xfb02, 0x2021, 0xb7, 0x201a, 0x201e, 0x2030, 0xc2, 0xca, 0xc1,
  0xcb, 0xc8, 0xcd, 0xce, 0xcf, 0xcc, 0xd3, 0xd4, 0xf8ff, 0xd2, 0xda, 0xdb, 0xd9, 0x131, 0x2c6, 0x2dc, 0xaf, 0x2d8,
  0x2d9, 0x2da, 0xb8, 0x2dd, 0x2db, 0x2c7,
];

/// What decoding `bytes` in `encoding` gives under the default limits.
fn decoded(bytes: &[u8], encoding: &TextEncoding) -> Decoding {
  decode_text(&mut Budget::new(&Limits::new()), bytes, encoding).unwrap()
}

/// The text of `bytes` in `encoding`, which must decode.
fn text(bytes: &[u8], encoding: &TextEncoding) -> String {
  match decoded(bytes, encoding) {
    Decoding::Text(text) => text,
    other @ Decoding::Undecoded(_) => panic!("{other:?}"),
  }
}

#[test]
fn decodes_the_worked_examples_of_each_unicode_encoding_scheme() {
  let schemes: [(&[u8], TextEncoding); 5] = [
    // D95
    (b"\x4d\xd0\xb0\xe4\xba\x8c\xf0\x90\x8c\x82", TextEncoding::Utf8),
    // D96
    (
      b"\x00\x4d\x04\x30\x4e\x8c\xd8\x00\xdf\x02",
      TextEncoding::Utf16BigEndian,
    ),
    // D97
    (
      b"\x4d\x00\x30\x04\x8c\x4e\x00\xd8\x02\xdf",
      TextEncoding::Utf16LittleEndian,
    ),
    // D99
    (
      b"\x00\x00\x00\x4d\x00\x00\x04\x30\x00\x00\x4e\x8c\x00\x01\x03\x02",
      TextEncoding::Utf32BigEndian,
    ),
    // D100
    (
      b"\x4d\x00\x00\x00\x30\x04\x00\x00\x8c\x4e\x00\x00\x02\x03\x01\x00",
      TextEncoding::Utf32LittleEndian,
    ),
  ];
  for (bytes, encoding) in schemes {
    assert_eq!(text(bytes, &encoding), EXAMPLE, "{encoding:?}");
  }
}

#[test]
fn finds_the_byte_order_mark_of_the_utf16_and_utf32_schemes_and_decodes_after_it() {
  // D98 and D101, each with its mark in both byte orders
  let marked: [(&[u8], TextEncoding, usize); 4] = [
    (
      b"\xfe\xff\x00\x4d\x04\x30\x4e\x8c\xd8\x00\xdf\x02",
      TextEncoding::Utf16BigEndian,
      2,
    ),
    (
      b"\xff\xfe\x4d\x00\x30\x04\x8c\x4e\x00\xd8\x02\xdf",
      TextEncoding::Utf16LittleEndian,
      2,
    ),
    (
      b"\x00\x00\xfe\xff\x00\x00\x00\x4d\x00\x00\x04\x30\x00\x00\x4e\x8c\x00\x01\x03\x02",
      TextEncoding::Utf32BigEndian,
      4,
    ),
    (
      b"\xff\xfe\x00\x00\x4d\x00\x00\x00\x30\x04\x00\x00\x8c\x4e\x00\x00\x02\x03\x01\x00",
      TextEncoding::Utf32LittleEndian,
      4,
    ),
  ];
  for (bytes, encoding, length) in marked {
    assert_eq!(byte_order_mark(bytes, &UNICODE), Some((encoding.clone(), length)));
    assert_eq!(text(&bytes[length..], &encoding), EXAMPLE, "{encoding:?}");
  }
  assert_eq!(
    byte_order_mark(b"\xef\xbb\xbfM", &UNICODE),
    Some((TextEncoding::Utf8, 3))
  );
  // <FF FE 00 00> is UTF-32LE's mark, the longest that the bytes begin with, where a field permits UTF-32LE
  assert_eq!(
    byte_order_mark(b"\xff\xfe\x00\x00", &UNICODE),
    Some((TextEncoding::Utf32LittleEndian, 4))
  );
  assert_eq!(
    byte_order_mark(b"\xff\xfe\x00\x01", &UNICODE),
    Some((TextEncoding::Utf16LittleEndian, 2))
  );
  for unmarked in [&b""[..], b"\xef\xbb", b"\xfe", b"\x00\x00\xfe", b"M\x00"] {
    assert_eq!(byte_order_mark(unmarked, &UNICODE), None, "{unmarked:?}");
  }
}

#[test]
fn looks_for_a_mark_only_among_the_encodings_that_the_field_permits() {
  // An ID3v2 text frame of UTF-16 with a mark: <FF FE 00 00> is UTF-16LE's mark before a NUL code unit, never
  // UTF-32LE's, as the review of plan Phase 3, task 12, found.
  let utf16 = [TextEncoding::Utf16BigEndian, TextEncoding::Utf16LittleEndian];
  let bytes = b"\xff\xfe\x00\x00M\x00";
  assert_eq!(
    byte_order_mark(bytes, &utf16),
    Some((TextEncoding::Utf16LittleEndian, 2))
  );
  assert_eq!(text(&bytes[2..], &TextEncoding::Utf16LittleEndian), "\u{0}M");
  // a field of UTF-8 alone, such as a title of the toy format, knows no other mark, and a field of none knows none
  assert_eq!(byte_order_mark(b"\xff\xfeM\x00", &[TextEncoding::Utf8]), None);
  assert_eq!(
    byte_order_mark(b"\xef\xbb\xbfM", &[TextEncoding::Utf16LittleEndian]),
    None
  );
  assert_eq!(byte_order_mark(b"\xef\xbb\xbfM", &[]), None);
  // a field of UTF-32 alone finds no mark in UTF-16's
  assert_eq!(byte_order_mark(b"\xfe\xff\x00M", &[TextEncoding::Utf32BigEndian]), None);
}

#[test]
fn keeps_a_leading_u_feff_in_every_scheme_and_reads_a_mark_once() {
  // No decoder drops a mark: C11, "an initial byte sequence <FF FE> in UTF-16LE is interpreted as text", and the
  // WHATWG decoder of UTF-8, whose "UTF-8 decode" drops the mark before the decoder runs.
  assert_eq!(text(b"\xef\xbb\xbfM", &TextEncoding::Utf8), "\u{feff}M");
  assert_eq!(text(b"\xff\xfeM\x00", &TextEncoding::Utf16LittleEndian), "\u{feff}M");
  assert_eq!(text(b"\x00\x00\xfe\xff", &TextEncoding::Utf32BigEndian), "\u{feff}");
  // A format reads the mark first, once: of two UTF-8 marks only the first is the signature, as the review of plan
  // Phase 3, task 12, found the marked path dropping both.
  let doubled = b"\xef\xbb\xbf\xef\xbb\xbfA";
  let (encoding, length) = byte_order_mark(doubled, &UNICODE).unwrap();
  assert_eq!(text(&doubled[length..], &encoding), "\u{feff}A");
  assert_eq!(text(doubled, &TextEncoding::Utf8), "\u{feff}\u{feff}A");
  assert_eq!(text(b"\xef\xbb\xbf", &TextEncoding::Utf8), "\u{feff}");
}

#[test]
fn decodes_no_ill_formed_sequence() {
  let ill_formed: [(&[u8], TextEncoding); 9] = [
    // section 3.9: "the code unit sequence <C0 80 61 F3> ... is ill-formed"
    (b"\xc0\x80\x61\xf3", TextEncoding::Utf8),
    (b"caf\xe9", TextEncoding::Utf8),
    (b"\xed\xa0\x80", TextEncoding::Utf8),
    (b"\x00\x4d\x00", TextEncoding::Utf16BigEndian),
    (b"\xd8\x00", TextEncoding::Utf16BigEndian),
    (b"\x00\xdc\x4d\x00", TextEncoding::Utf16LittleEndian),
    (b"\x00\x11\x00\x00", TextEncoding::Utf32BigEndian),
    (b"\x00\xd8\x00\x00", TextEncoding::Utf32LittleEndian),
    (b"\x4d\x00\x00", TextEncoding::Utf32LittleEndian),
  ];
  for (bytes, encoding) in ill_formed {
    assert_eq!(
      decoded(bytes, &encoding),
      Decoding::Undecoded(TextFinding::NotDecoded),
      "{bytes:02x?} {encoding:?}"
    );
  }
}

#[test]
fn decodes_every_byte_of_the_single_byte_encodings_by_their_tables() {
  let every: Vec<u8> = (0..=u8::MAX).collect();
  let latin1 = text(&every, &TextEncoding::Iso8859Part1);
  assert!(latin1.chars().map(u32::from).eq(0..=0xff));
  let windows = text(&every, &TextEncoding::Windows1252);
  let mac = text(&every, &TextEncoding::MacRoman);
  for decoded in [&windows, &mac] {
    assert_eq!(decoded.chars().count(), 256);
    assert!(decoded.chars().take(0x80).eq(latin1.chars().take(0x80)));
  }
  // the index windows-1252: pointers 0, 1, 13, 31, the five that Microsoft leaves undefined among them, and the
  // upper part, the same as ISO 8859-1
  let windows: Vec<char> = windows.chars().collect();
  assert_eq!(&windows[0x80..0x82], ['\u{20ac}', '\u{81}']);
  assert_eq!(
    [
      windows[0x8d],
      windows[0x8f],
      windows[0x90],
      windows[0x9d],
      windows[0x9f]
    ],
    ['\u{8d}', '\u{8f}', '\u{90}', '\u{9d}', '\u{178}']
  );
  assert!(windows[0xa0..].iter().copied().eq(latin1.chars().skip(0xa0)));
  // the index macintosh: pointers 0, 91 (the euro sign since Mac OS 8.5), 112 and 127
  let mac: Vec<char> = mac.chars().collect();
  assert_eq!(
    [mac[0x80], mac[0xdb], mac[0xf0], mac[0xff]],
    ['\u{c4}', '\u{20ac}', '\u{f8ff}', '\u{2c7}']
  );
  assert_eq!(text(b"caf\xe9", &TextEncoding::Windows1252), "caf\u{e9}");
  assert_eq!(text(b"caf\x8e", &TextEncoding::MacRoman), "caf\u{e9}");
}

#[test]
fn holds_every_entry_of_the_pinned_indexes() {
  // A swap of two entries passed every other test, as the review of plan Phase 3, task 12, found of Mac OS Roman's
  // 0x81 and 0x82; each table and the decoder that reads it are compared entry by entry.
  for (table, index, encoding) in [
    (&WINDOWS1252_UPPER_HALF, &WINDOWS1252_INDEX, TextEncoding::Windows1252),
    (&MAC_ROMAN_UPPER_HALF, &MAC_ROMAN_INDEX, TextEncoding::MacRoman),
  ] {
    let upper: Vec<u8> = (0x80..=0xff).collect();
    let decoded: Vec<u32> = text(&upper, &encoding).chars().map(u32::from).collect();
    for (pointer, expected) in index.iter().enumerate() {
      assert_eq!(u32::from(table[pointer]), *expected, "{encoding:?} pointer {pointer}");
      assert_eq!(decoded[pointer], *expected, "{encoding:?} byte {:#x}", pointer + 0x80);
    }
  }
}

#[cfg(feature = "serde")]
#[test]
fn tells_the_strict_reader_whether_bytes_decode() {
  use super::decodes;
  let named = TextEncoding::Other(EncodingName::new("KOI8-R"));
  for (encoding, bytes, expected) in [
    (TextEncoding::Utf8, &b"a"[..], Some(true)),
    (TextEncoding::Utf8, b"caf\xe9", Some(false)),
    (TextEncoding::Utf16LittleEndian, b"A\x00", Some(true)),
    (TextEncoding::Utf16LittleEndian, b"\x00\xd8", Some(false)),
    (TextEncoding::Utf32BigEndian, b"\x00\x11\x00\x00", Some(false)),
    (TextEncoding::Iso8859Part1, b"\x80", Some(true)),
    (TextEncoding::Windows1252, b"\x81", Some(true)),
    (TextEncoding::MacRoman, b"\xff", Some(true)),
    (named, b"\xc1", None),
  ] {
    assert_eq!(decodes(&encoding, bytes), expected, "{encoding:?} {bytes:02x?}");
  }
}

#[test]
fn keeps_no_text_of_an_encoding_without_a_decoder_but_the_empty_one() {
  let named = TextEncoding::Other(EncodingName::new("KOI8-R"));
  assert_eq!(
    decoded(b"\xc1", &named),
    Decoding::Undecoded(TextFinding::EncodingUnsupported)
  );
  assert_eq!(decoded(b"", &named), Decoding::Text(String::new()));
  assert_eq!(
    decoded(b"", &TextEncoding::Utf16BigEndian),
    Decoding::Text(String::new())
  );
}

#[test]
fn charges_a_decoded_text_at_its_length_and_keeps_none_beyond_the_retained_data() {
  let mut budget = Budget::new(&Limits::new().with_retained_data(8));
  let kept = decode_text(&mut budget, b"caf\xe9", &TextEncoding::Windows1252).unwrap();
  let Decoding::Text(text) = kept else { panic!("{kept:?}") };
  assert_eq!((text.as_str(), text.capacity()), ("caf\u{e9}", 5));
  assert_eq!(budget.usage().retained_data(), 5);
  // an undecoded text and an ill-formed one charge nothing
  let named = TextEncoding::Other(EncodingName::new("KOI8-R"));
  assert!(matches!(
    decode_text(&mut budget, b"\xc1", &named),
    Ok(Decoding::Undecoded(_))
  ));
  assert!(matches!(
    decode_text(&mut budget, b"\xc1", &TextEncoding::Utf8),
    Ok(Decoding::Undecoded(_))
  ));
  assert_eq!(budget.usage().retained_data(), 5);
  assert_eq!(
    decode_text(&mut budget, b"\xe9\xe9", &TextEncoding::Windows1252),
    Err(Limit::RetainedData)
  );
  assert_eq!(budget.usage().retained_data(), 5);
  assert_eq!(budget.exhausted(), [Limit::RetainedData]);
}

#[test]
fn guesses_utf8_first_where_the_format_tries_it_and_the_legacy_encoding_otherwise() {
  let mut budget = Budget::new(&Limits::new());
  // the bytes C3 A9 are valid in UTF-8 and in Windows-1252 and mean different text (plan Phase 7, task 10)
  let utf8 = decode_undeclared(&mut budget, b"caf\xc3\xa9", true, &TextEncoding::Windows1252).unwrap();
  assert_eq!(utf8.encoding, &TextEncoding::Utf8);
  assert_eq!(utf8.decoding, Decoding::Text("caf\u{e9}".to_owned()));
  assert_eq!(utf8.finding(), TextFinding::EncodingAssumed);
  let legacy = decode_undeclared(&mut budget, b"caf\xc3\xa9", false, &TextEncoding::Windows1252).unwrap();
  assert_eq!(legacy.encoding, &TextEncoding::Windows1252);
  assert_eq!(legacy.decoding, Decoding::Text("caf\u{c3}\u{a9}".to_owned()));
  let fallen = decode_undeclared(&mut budget, b"caf\xe9", true, &TextEncoding::MacRoman).unwrap();
  assert_eq!(fallen.encoding, &TextEncoding::MacRoman);
  assert_eq!(fallen.decoding, Decoding::Text("caf\u{c8}".to_owned()));
  // a legacy encoding that no decoder reads, or that refuses the bytes, gives no text
  let named = TextEncoding::Other(EncodingName::new("KOI8-R"));
  let unsupported = decode_undeclared(&mut budget, b"caf\xe9", true, &named).unwrap();
  assert_eq!(
    (unsupported.encoding, unsupported.finding()),
    (&named, TextFinding::EncodingUnsupported)
  );
  let refused = decode_undeclared(&mut budget, b"odd", false, &TextEncoding::Utf16BigEndian).unwrap();
  assert_eq!(refused.finding(), TextFinding::NotDecoded);
  let limited = &mut Budget::new(&Limits::new().with_retained_data(0));
  assert_eq!(decode_undeclared(limited, b"a", true, &named), Err(Limit::RetainedData));
}

#[test]
fn names_each_finding_s_code_and_severity() {
  let findings = [
    (
      TextFinding::EncodingAssumed,
      "text.encoding_assumed",
      Severity::Information,
    ),
    (
      TextFinding::EncodingUnsupported,
      "text.encoding_unsupported",
      Severity::Warning,
    ),
    (TextFinding::NotDecoded, "text.not_decoded", Severity::Warning),
  ];
  for (finding, code, severity) in findings {
    assert_eq!(finding.description(), (severity, code));
  }
}
