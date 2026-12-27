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

use super::values;
use crate::fuzzing_entry_points::Parser;

/// The input of the values' target of `conversion` and `data`.
fn input(conversion: u8, data: &[u8]) -> Vec<u8> {
  [&[conversion][..], data].concat()
}

/// The outcome that the values' target reaches with `conversion` and `data`, which must reach the values.
fn outcome(conversion: u8, data: &[u8]) -> String {
  let reached = values(&input(conversion, data));
  assert_eq!(reached.parser(), Some(Parser::Values));
  assert_eq!(reached.streams(), []);
  reached.outcome().to_owned()
}

/// The bytes of big-endian integers.
fn integers(values: &[i128], widths: &[usize]) -> Vec<u8> {
  values
    .iter()
    .zip(widths)
    .flat_map(|(value, width)| value.to_be_bytes().into_iter().skip(16_usize.saturating_sub(*width)))
    .collect()
}

#[test]
fn converts_the_languages_of_each_code_system() {
  // `und` gives a language with no tag in every code system, as the review of plan Phase 3, task 10, asked.
  assert_eq!(
    [b"ger".as_slice(), b"DEU", b"yue", b"und", b"en", b"x1z"].map(|code| outcome(0, code)),
    ["converted", "converted", "converted", "converted", "refused", "refused"]
  );
  assert_eq!(
    [
      b"EN-us".as_slice(),
      b"und",
      b"i-klingon",
      b"en-u-ca-gregory",
      b"en_US",
      b"",
      b"de-419-DE"
    ]
    .map(|tag| outcome(1, tag)),
    [
      "converted",
      "converted",
      "converted",
      "converted",
      "refused",
      "refused",
      "refused"
    ]
  );
  assert_eq!(
    [
      b"fre-ca".as_slice(),
      b"und-ca",
      b"ger",
      b"und",
      b"eng-UK",
      b"fre-can",
      b"fr-ca",
      b"fra-ca",
      b"eng-AB"
    ]
    .map(|value| outcome(2, value)),
    [
      "converted",
      "converted",
      "converted",
      "converted",
      "converted",
      "refused",
      "refused",
      "refused",
      "refused"
    ]
  );
}

#[test]
fn converts_a_declared_media_type() {
  assert_eq!(
    [
      b"image/PNG; name=x".as_slice(),
      b"application/vnd.ms-asf",
      b"application/problem+json",
      b"text/plain ; charset=\"UTF-8\"",
      b"-->",
      b"image/",
      b"image/png ",
      b"text/plain;garbage",
      b"text/plain;a=b;A=c",
    ]
    .map(|text| outcome(3, text)),
    [
      "converted",
      "converted",
      "converted",
      "converted",
      "refused",
      "refused",
      "refused",
      "refused",
      "refused"
    ]
  );
  // The model compares the names as borrowed slices, as the third review of plan Phase 3, task 10, asked: a name that
  // begins another is another, and a name repeated in any case, among many, is the same.
  assert_eq!(outcome(3, b"text/plain;a=1;ab=2;AB=3"), "refused");
  assert_eq!(outcome(3, b"text/plain;ab=1;a=2;b=3"), "converted");
  let many = [&b"text/plain"[..], &b";a=b".repeat(1_000), b";c=d"].concat();
  assert_eq!(outcome(3, &many), "refused");
}

#[test]
fn converts_ticks_and_exact_arithmetic() {
  // 2002 ticks of a 48000 Hz clock before zero, 2^64 - 1 nanoseconds beyond the exact range, and no tick at all.
  let widths = [8, 8, 8];
  for (values, expected) in [
    ([-2_002, 1, 48_000], "converted"),
    ([i128::from(i64::MIN), i128::from(u64::MAX), 1], "converted"),
    ([i128::from(i64::MAX), 1, 1_000_000_000], "converted"),
    ([5, 1, 0], "refused"),
  ] {
    assert_eq!(outcome(4, &integers(&values, &widths)), expected, "{values:?}");
  }
  let widths = [8, 8, 8, 8];
  for (values, expected) in [
    ([1, 3, -1, 6], "converted"),
    (
      [i128::from(i64::MIN), 1, i128::from(i64::MAX), i128::from(u64::MAX)],
      "converted",
    ),
    ([0, 1, 0, 1], "converted"),
    ([1, 0, 1, 1], "refused"),
  ] {
    assert_eq!(outcome(5, &integers(&values, &widths)), expected, "{values:?}");
  }
  // A 16.16 rate of 1.5, the 64th power of 2 below the binary point, and the least integer over 2^63; then, as the
  // second review of plan Phase 3, task 10, asked, 0 at 128 bits and at 2^32 - 1 bits (byte 131), and powers of 2 of
  // 33,219 bits (byte 129) and 33,220 bits (byte 130), the second of more digits than an exact value's part may have.
  let widths = [8, 1];
  for (values, expected) in [
    ([0x0001_8000, 16], "converted"),
    ([1, 64], "converted"),
    ([i128::from(i64::MIN), 63], "converted"),
    ([0, 128], "converted"),
    ([-3, 128], "converted"),
    ([0, 131], "converted"),
    ([7, 129], "converted"),
    ([2, 130], "converted"),
    ([1, 130], "refused"),
    ([1, 131], "refused"),
  ] {
    assert_eq!(outcome(11, &integers(&values, &widths)), expected, "{values:?}");
  }
}

#[test]
fn hands_the_raw_bytes_of_each_text_to_its_conversion() {
  // The second review of plan Phase 3, task 10, found a quoted value's raw byte 0xff, which RFC 9110 allows as
  // `obs-text`, rejected before the media type's conversion ran; bytes that are not UTF-8 give no language.
  assert_eq!(outcome(3, b"text/plain;title=\"\xff\""), "converted");
  assert_eq!(outcome(3, b"text/pl\xffin"), "refused");
  for conversion in 0..=2 {
    assert_eq!(outcome(conversion, b"\xff"), "refused");
    assert_eq!(outcome(conversion, b"en-\xc3"), "refused");
  }
}

#[test]
fn converts_an_instant_from_each_epoch() {
  // The extremes of an EBML date, 1970 from 1601 in intervals, and seconds from 1904 beyond the year 9999.
  let widths = [1, 1, 8];
  for (values, expected) in [
    ([2, 2, i128::from(i64::MIN)], "converted"),
    ([2, 2, i128::from(i64::MAX)], "converted"),
    ([0, 1, 116_444_736_000_000_000], "converted"),
    ([4, 3, -2_082_844_800], "converted"),
    ([1, 0, i128::from(i64::MAX)], "refused"),
    ([1, 0, -60_084_374_401], "refused"),
  ] {
    assert_eq!(outcome(6, &integers(&values, &widths)), expected, "{values:?}");
  }
}

#[test]
fn converts_channel_masks_codes_and_identifiers() {
  let widths = [4, 2];
  for (values, expected) in [
    ([0x5003, 4], "converted"),
    ([0, 2], "converted"),
    ([0x3, 65_535], "converted"),
    ([0x3f, 2], "refused"),
    ([0x8000_0003, 8], "refused"),
  ] {
    assert_eq!(outcome(7, &integers(&values, &widths)), expected, "{values:?}");
  }
  for code_points in [[9, 16, 9, 2], [2, 2, 2, 0], [13, 19, 3, 1], [0, 0, 0, 255]] {
    assert_eq!(outcome(8, &code_points), "converted", "{code_points:?}");
  }
  assert_eq!(outcome(9, &(1..=16).collect::<Vec<u8>>()), "converted");
  assert_eq!(outcome(10, b"avc1"), "converted");
}

#[test]
fn breaks_no_check_on_any_of_many_inputs() {
  // A deterministic run of 3000 inputs for each conversion, as a fuzzer's would be, of every length up to 40 bytes.
  let mut state = 0x9e37_79b9_7f4a_7c15_u64;
  let mut next = move || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    state
  };
  for conversion in 0..=13 {
    for _ in 0..3_000 {
      let length = usize::try_from(next() % 41).unwrap();
      let data: Vec<u8> = (0..length)
        .map(|_| {
          let byte = (next() & 0xff) as u8;
          // a text's bytes come mostly from those that start and continue sequences, surrogates and marks, so that
          // well-formed texts of every encoding are common
          let text_bytes = b"\x00\x00\x00AM\xc3\xa9\xe4\xba\x8c\xf0\x90\x8c\x82\xd8\xdc\x03\xef\xbb\xbf\xfe\xff\x80";
          match conversion {
            0..=3 => b"aAeGnUzZ-xX;/_0. =\"\\+\t"[usize::from(byte) % 22],
            12 if byte >= 0x40 => text_bytes[usize::from(byte) % text_bytes.len()],
            _ => byte,
          }
        })
        .collect();
      let reached = values(&input(conversion, &data));
      assert_ne!(reached.outcome(), "mismatch", "{conversion} {data:02x?}");
    }
  }
}

#[test]
fn decodes_a_text_in_each_mode_as_its_encoding_s_rules_ask() {
  let texts: [(u8, &[u8], &str); 27] = [
    (0, b"caf\xc3\xa9", "converted"),
    // no decoder drops a mark, so the text keeps U+FEFF, which the model encodes back into the bytes
    (0, b"\xef\xbb\xbfcaf\xc3\xa9", "converted"),
    (0, b"caf\xe9", "refused"),
    (1, b"M\x00", "converted"),
    (1, b"M", "refused"),
    (2, b"\xd8\x00", "refused"),
    (2, b"\xd8\x00\xdf\x02", "converted"),
    (3, b"\x4d\x00\x00\x00\x02\x03\x01\x00", "converted"),
    (4, b"\x00\x11\x00\x00", "refused"),
    (5, b"\xff\x80", "converted"),
    (6, b"\x81\x80", "converted"),
    (7, b"\xdb", "converted"),
    (8, b"", "converted"),
    (8, b"a", "refused"),
    (9, b"caf\xe9", "converted"),
    (9, b"caf\xc3\xa9", "converted"),
    (10, b"", "converted"),
    (10, b"a", "refused"),
    // the byte after the mode permits the Unicode encoding schemes by its bits: UTF-8 first, then UTF-16LE, UTF-16BE,
    // UTF-32LE and UTF-32BE
    (11, b"\x1f\xff\xfe\x00\x00M\x00\x00\x00", "converted"),
    (11, b"\x1f\xff\xfeM", "refused"),
    (11, b"\x1fplain", "converted"),
    // a field of UTF-16 alone reads <FF FE 00 00> as UTF-16LE's mark before a NUL, as the review of plan Phase 3,
    // task 12, asked
    (11, b"\x02\xff\xfe\x00\x00M\x00", "converted"),
    (11, b"\x02\xff\xfe\x00\x00M", "refused"),
    // only the first UTF-8 mark is the signature, and the second is U+FEFF, as the review found
    (11, b"\x01\xef\xbb\xbf\xef\xbb\xbfA", "converted"),
    // a mark of an encoding that the field does not permit is text of the UTF-8 that it falls back to
    (11, b"\x01\xfe\xffA", "refused"),
    (11, b"\x00\xef\xbb\xbfA", "converted"),
    (12 + 6, b"\x9f", "converted"),
  ];
  for (mode, bytes, expected) in texts {
    assert_eq!(
      outcome(12, &[&[mode][..], bytes].concat()),
      expected,
      "{mode} {bytes:02x?}"
    );
  }
}

#[test]
fn rejects_an_input_that_names_no_conversion_or_lacks_its_bytes() {
  for input in [
    &[][..],
    &[4, 0, 0],
    &[6, 0, 0],
    &[7, 0],
    &[8, 1, 1, 1],
    &[9, 0],
    &[10, 0, 0, 0],
    &[11, 0, 0, 0, 0, 0, 0, 0, 0],
    &[12],
    &[12, 11],
    &[13],
    &[13, 0],
    &[13, 1, 0, b'H', b'2', b'6'],
    &[13, 1, 0, b'H', b'2', b'6', b'4', b'!'],
    &[13, 5, 1],
    &[13, 5, 1, 0x40, 0x40],
    &[13, 3, 1, 0],
    &[14],
  ] {
    let reached = values(input);
    assert_eq!((reached.parser(), reached.outcome()), (None, "rejected"), "{input:?}");
  }
}

#[test]
fn reads_a_codec_code_of_each_namespace_through_the_registry() {
  let pcm_subformat = [
    1, 0, 0, 0, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
  ];
  let codes: [(u8, u8, &[u8], &str); 23] = [
    (0, 1, b"A_FLAC", "converted"),
    (0, 1, b"A_AAC/MPEG4/LC", "converted"),
    (0, 0, b"V_MS/VFW/FOURCC", "converted"),
    (0, 0, b"V_QUICKTIME", "refused"),
    (0, 1, b"A_OP\x01US", "refused"),
    (0, 1, b"A_OPUS\0\x01", "converted"),
    (1, 0, b"H264", "converted"),
    (1, 0, b"fut1", "refused"),
    // a format tag as a file stores it, little-endian: FLAC's 0xF1AC, PCM's 1, and the unregistered 0x0100
    (2, 1, &[0xac, 0xf1], "converted"),
    (2, 1, &[0x01, 0x00], "converted"),
    (2, 1, &[0x00, 0x01], "refused"),
    (2, 1, &[0x09, 0xa1], "converted"),
    (3, 1, &pcm_subformat, "converted"),
    (4, 1, b"fLaC", "converted"),
    (4, 2, b"stpp", "converted"),
    // the enhancement layer, whose object type names its codec, identified alone
    (4, 1, b"m4ae", "converted"),
    (4, 1, b"icpa", "converted"),
    (5, 1, &[0x40], "converted"),
    (6, 0, b"raw ", "converted"),
    (6, 5, b"raw ", "refused"),
    (6, 0, b"mp4v", "converted"),
    (6, 1, b"mp4v", "refused"),
    // the namespace and the kind are taken modulo their number
    (7 + 4, 6 + 1, b"mp4a", "converted"),
  ];
  for (namespace, kind, code, expected) in codes {
    let data = [&[namespace, kind][..], code].concat();
    assert_eq!(outcome(13, &data), expected, "{namespace} {kind} {code:02x?}");
  }
}

#[test]
fn breaks_no_check_of_any_wave_format_tag_or_object_type_of_any_kind() {
  for kind in 0..6 {
    for tag in 0..=u16::MAX {
      let data = [&[2, kind][..], &tag.to_le_bytes()].concat();
      assert_ne!(outcome(13, &data), "mismatch", "{kind} {tag:#06x}");
    }
    for object_type in 0..=u8::MAX {
      assert_ne!(
        outcome(13, &[5, kind, object_type]),
        "mismatch",
        "{kind} {object_type:#04x}"
      );
    }
    for code in [
      *b"avc1", *b"raw ", *b"apch", *b"mp4v", *b"encv", *b"m4ae", *b"stxt", *b"2vuy", *b"Y410", *b"H264", *b"dvsd",
      *b"text", *b"c608", [0; 4],
    ] {
      for namespace in [1, 4, 6] {
        let data = [&[namespace, kind][..], &code].concat();
        assert_ne!(outcome(13, &data), "mismatch", "{namespace} {kind} {code:02x?}");
      }
    }
  }
}
