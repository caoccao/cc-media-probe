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

//! The characters of an XML document decoded as Unicode, which the review of the third part of plan Phase 3, task 18,
//! asked for, which read `<?·?>` identify USF: the characters that start a name and those that only continue one, the
//! code units that no XML document holds, a document whose declaration names another encoding, a character that the
//! bytes read cut, the same detection from passes in memory and from a seekable reader, and the work of each scan.

use super::subtitles::{grows_linearly, seen};
use super::support::{detected, identified, seekable};
use super::units::own;
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::model::Confidence;
use crate::{Detection, Format};

/// The root element after which each prolog here is USF's.
const ROOT: &str = "<USFSubtitles/>";

/// `text` in each encoding that USF's rule reads: UTF-8, after its byte order mark, and UTF-16 after its byte order
/// mark, least and most significant byte first.
fn encodings(text: &str) -> [Vec<u8>; 4] {
  let units: Vec<u16> = text.encode_utf16().collect();
  let little: Vec<u8> = units.iter().flat_map(|unit| unit.to_le_bytes()).collect();
  let big: Vec<u8> = units.iter().flat_map(|unit| unit.to_be_bytes()).collect();
  [
    text.as_bytes().to_vec(),
    [&[0xEF, 0xBB, 0xBF], text.as_bytes()].concat(),
    [vec![0xFF, 0xFE], little].concat(),
    [vec![0xFE, 0xFF], big].concat(),
  ]
}

/// Whether USF's rule matches the whole input `bytes`.
fn usf(bytes: &[u8]) -> bool {
  own(&Format::Usf, bytes, true) == Some(Evaluation::Match(Level::Certain))
}

/// `units` of UTF-16 after a byte order mark, most significant byte first where `big_endian` holds.
fn utf16(units: &[u16], big_endian: bool) -> Vec<u8> {
  let mark = if big_endian { [0xFE, 0xFF] } else { [0xFF, 0xFE] };
  let bytes = units.iter().flat_map(|unit| {
    if big_endian {
      unit.to_be_bytes()
    } else {
      unit.to_le_bytes()
    }
  });
  mark.into_iter().chain(bytes).collect()
}

#[test]
fn tells_the_characters_that_start_an_xml_name_from_those_that_only_continue_one() {
  let cases = [
    ("<?·?>", false),
    ("<?a·?>", true),
    ("<!DOCTYPE ·>", false),
    ("<!DOCTYPE a·>", true),
    ("<?\u{300}?>", false),
    ("<?a\u{36F}?>", true),
    ("<?\u{203F}?>", false),
    ("<?a\u{2040}?>", true),
    ("<?é?>", true),
    ("<?\u{37E}?>", false),
    ("<?a\u{37E}?>", false),
    ("<?\u{37F}?>", true),
    ("<?\u{10000}?>", true),
    ("<?\u{EFFFF}?>", true),
    ("<?\u{F0000}?>", false),
    ("<?a \u{F0000}?>", true),
    ("<!DOCTYPE a [%·;]>", false),
    ("<!DOCTYPE a [%a·;]>", true),
    ("<!-- \u{FFFD} -->", true),
    ("<!-- \u{FFFE} -->", false),
    ("<!-- \u{FFFF} -->", false),
    ("<!DOCTYPE a SYSTEM \"\u{FFFF}\">", false),
    ("<!DOCTYPE a SYSTEM \"é\">", true),
  ];
  for (prolog, expected) in cases {
    for (index, bytes) in encodings(&format!("{prolog}{ROOT}")).iter().enumerate() {
      assert_eq!(usf(bytes), expected, "{prolog} in the encoding {index}");
    }
  }
  // the review's input, through the detection of the library
  let detection = detected("<?·?><USFSubtitles/>".as_bytes());
  assert_eq!(identified(&detection), None);
  assert_eq!(
    identified(&detected("<?a·?><USFSubtitles/>".as_bytes())),
    Some((Format::Usf, Confidence::CERTAIN))
  );
}

#[test]
fn rules_out_the_code_units_that_no_xml_document_holds() {
  let comment = |inside: &[u8]| [b"<!-- ", inside, b" -->", ROOT.as_bytes()].concat();
  // a continuation byte alone, a sequence ended early, an overlong one, a surrogate, one past U+10FFFF, and a sequence
  // that the space after it cuts
  for ill in [
    &b"\x80"[..],
    b"\xC3(",
    b"\xC0\xAF",
    b"\xED\xA0\x80",
    b"\xF4\x90\x80\x80",
    b"\xE2\x82",
  ] {
    assert!(!usf(&comment(ill)), "{ill:?}");
    assert!(!usf(&[&[0xEF, 0xBB, 0xBF], &comment(ill)[..]].concat()), "{ill:?}");
  }
  assert!(usf(&comment("€ 𐀀".as_bytes())));
  // in UTF-16, an unpaired high surrogate and a low surrogate alone, and a pair
  let around = |inside: &[u16]| {
    let before: Vec<u16> = "<!-- ".encode_utf16().collect();
    let after: Vec<u16> = format!(" -->{ROOT}").encode_utf16().collect();
    [before, inside.to_vec(), after].concat()
  };
  for big_endian in [false, true] {
    assert!(!usf(&utf16(&around(&[0xD800, 0x20]), big_endian)));
    assert!(!usf(&utf16(&around(&[0x20, 0xDC00]), big_endian)));
    assert!(!usf(&utf16(&around(&[0xDC00, 0xD800]), big_endian)));
    assert!(usf(&utf16(&around(&[0xD800, 0xDC00]), big_endian)));
  }
}

#[test]
fn reads_a_document_whose_declaration_names_another_encoding_by_its_bytes() {
  // in ISO 8859-1, `été` and `·`, which the rules do not decode: each byte outside ASCII a character that a name may
  // start with or hold, where in UTF-8 they are ill-formed
  let document = |declaration: &[u8]| [declaration, b"<!DOCTYPE \xE9t\xE9><?\xB7?>", ROOT.as_bytes()].concat();
  let latin = document(b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>");
  assert!(usf(&latin));
  assert!(!usf(&document(b"<?xml version=\"1.0\" encoding=\"utf-8\"?>")));
  assert!(!usf(&document(b"<?xml version=\"1.0\"?>")));
  assert!(!usf(&document(b"")));
  // a byte order mark of UTF-8 decides the encoding, whatever the declaration names
  assert!(!usf(&[&[0xEF, 0xBB, 0xBF], &latin[..]].concat()));
  // the name of UTF-8 in any case, between apostrophes
  let named = "<?xml version='1.0' encoding='Utf-8'?><!DOCTYPE été><?·?><USFSubtitles/>";
  assert!(!usf(named.as_bytes()));
  assert!(usf(named.replace("<?·?>", "<?a·?>").as_bytes()));
  // encodings whose names only begin or end with that of UTF-8
  for name in [&b"UTF-8X"[..], b"XUTF-8"] {
    let declaration = [b"<?xml version=\"1.0\" encoding=\"".as_slice(), name, b"\"?>"].concat();
    assert!(usf(&[&declaration[..], b"<?\xB7?>", ROOT.as_bytes()].concat()));
  }
}

#[test]
fn judges_a_cut_character_of_an_xml_document_by_each_character_that_completes_it() {
  // no character whose UTF-8 sequence begins with C2 or CC starts a name: U+0080 to U+00BF and U+0300 to U+033F, so
  // that the bytes read rule USF out, whether the input's end or a limit cut them
  for cut in [&b"<?\xC2"[..], b"<?\xCC", b"<!DOCTYPE \xCC", b"<?\xCC\x80"] {
    assert_eq!(own(&Format::Usf, cut, true), Some(Evaluation::NoMatch), "{cut:?}");
    assert_eq!(own(&Format::Usf, cut, false), Some(Evaluation::NoMatch), "{cut:?}");
  }
  // but U+00B7 and U+0300 continue one, and C3, E2 80 and F0 begin characters that start one: `<?Ã?>` and the root's
  // start tag with the character after its name, 20 bytes
  assert_eq!(own(&Format::Usf, b"<?\xC3", true), Some(Evaluation::Pending(20)));
  assert_eq!(own(&Format::Usf, b"<?\xC3", false), Some(Evaluation::Pending(20)));
  for cut in [&b"<?a\xC2"[..], b"<?a\xCC", b"<?\xE2\x80", b"<?\xF0", b"<?\xF0\x90\x80"] {
    let waits = |ended: bool| matches!(own(&Format::Usf, cut, ended), Some(Evaluation::Pending(_)));
    assert!(waits(true) && waits(false), "{cut:?}");
  }
  // in UTF-16 stored most significant byte first: a high byte of DC begins a low surrogate alone, and a high surrogate
  // from DB 80 a pair outside the names, which rule USF out; D8 begins a pair whose character starts a name, and 03
  // characters that start one and characters that continue one
  let big = |bytes: &[u8]| [&[0xFE, 0xFF, 0, b'<', 0, b'?'], bytes].concat();
  for cut in [&[0xDC][..], &[0xDB, 0x80], &[0xDB, 0x80, 0xDC]] {
    assert_eq!(own(&Format::Usf, &big(cut), true), Some(Evaluation::NoMatch), "{cut:?}");
  }
  for cut in [&[0xD8][..], &[0xD8, 0x00], &[0xD8, 0x00, 0xDC], &[0x03]] {
    assert!(
      matches!(own(&Format::Usf, &big(cut), true), Some(Evaluation::Pending(_))),
      "{cut:?}"
    );
  }
  // a high surrogate whose low surrogate the input's end cuts off, after a target's first character: the pair goes on
  // the target, so the rule waits for it, `?>` and the root's start tag with the character after its name, 21 code
  // units after the byte order mark, where U+00E9 in its place is whole and the rule waits for 20
  assert_eq!(
    own(&Format::Usf, &big(&[0, b'a', 0xD8, 0x00]), true),
    Some(Evaluation::Pending(44))
  );
  assert_eq!(
    own(&Format::Usf, &big(&[0, b'a', 0x00, 0xE9]), true),
    Some(Evaluation::Pending(42))
  );
}

#[test]
fn gives_the_same_detection_of_characters_outside_ascii_from_passes_in_memory_and_from_a_seekable_reader() {
  let document = format!(
    "<?xml version=\"1.0\"?>\n<!-- {} -->\n<!DOCTYPE été [<!ENTITY % ä \"·\">%ä;]>\n<?𐀀 ·?>\n{ROOT}",
    "é·€𐀀".repeat(20)
  );
  for bytes in encodings(&document) {
    assert!(usf(&bytes));
    for length in 0..=bytes.len() {
      let cut = &bytes[..length];
      assert_eq!(seen(&seekable(cut)), seen(&detected(cut)), "at {length}: {cut:?}");
    }
  }
}

#[test]
fn keeps_the_place_of_each_scan_of_characters_outside_ascii_between_passes() {
  let is_usf = |detection: &Detection| identified(detection) == Some((Format::Usf, Confidence::CERTAIN));
  let name = |count: usize| format!("<!DOCTYPE {}>{ROOT}", "é·".repeat(count)).into_bytes();
  grows_linearly("a long name outside ASCII", name, is_usf);
  let comment = |count: usize| format!("<!--{}-->{ROOT}", "€𐀀".repeat(count)).into_bytes();
  grows_linearly("a long comment outside ASCII", comment, is_usf);
  let pairs = |count: usize| encodings(&format!("<?{} a?>{ROOT}", "𐀀".repeat(count)))[3].clone();
  grows_linearly("a long target of surrogate pairs", pairs, is_usf);
}
