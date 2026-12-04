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

//! The inputs that the second review of the G3.5 proposal reported, each with the outcome that the revised rules give.

use super::fixtures::{boxed, fixture, wave64};
use super::support::{BitWriter, LIMIT, LIMIT_EXHAUSTED, detect, entry, padded};
use crate::{Candidate, Cut, Evaluation, Hints, Input, Level, Outcome, Reason, classify, evaluate_entry};

fn ended(bytes: &[u8], cut: Cut) -> Outcome {
  classify(&Input::new(bytes, cut), &Hints::default())
}

fn identified(name: &str, level: Level) -> Outcome {
  Outcome::Identified {
    entry: entry(name),
    level,
  }
}

fn truncated(needed: u64) -> Outcome {
  Outcome::InsufficientData {
    needed: Some(needed),
    reason: Some(Reason::TruncatedInput),
  }
}

#[test]
fn asks_for_the_least_length_that_the_fields_read_fix() {
  // A PGS segment whose size starts with 0x08 ends no earlier than 13 + 0x0800 bytes.
  let segment = [&b"PG"[..], &[0; 8], &[0x16, 0x08]].concat();
  assert_eq!(detect(&segment), truncated(2_061));
  // A TrueHD access unit that declares 128 bytes is whole no earlier.
  let unit = super::fixtures::access_unit(64, true, true);
  assert_eq!(detect(&unit[..10]), truncated(128));
  // An unfinished comment still needs its terminator and the root's start tag.
  assert_eq!(detect(b"<!-- a"), truncated(23));
  assert_eq!(detect(b"<!-- a -"), truncated(24));
}

#[test]
fn takes_a_file_without_a_file_type_box_as_mp4_or_quicktime() {
  let movie = boxed(b"moov", &[0; 8]);
  let both = |first: &str, second: &str| {
    Outcome::Ambiguous(vec![
      Candidate {
        entry: entry(first),
        level: Level::Medium,
      },
      Candidate {
        entry: entry(second),
        level: Level::Medium,
      },
    ])
  };
  assert_eq!(detect(&movie), both("MP4", "QuickTime"));
  let named = classify(&Input::new(&movie, Cut::InputEnd), &Hints::new(None, Some("clip.mov")));
  assert_eq!(named, both("QuickTime", "MP4"));
  assert_eq!(detect(&boxed(b"mdat", &[])), both("MP4", "QuickTime"));
  assert_eq!(
    detect(&boxed(b"pnot", &[0; 12])),
    identified("QuickTime", Level::Medium)
  );
}

#[test]
fn holds_a_brand_box_that_extends_to_the_end_to_the_input_end() {
  let to_end = |body: &[u8]| [&[0, 0, 0, 0][..], b"ftyp", body].concat();
  assert_eq!(detect(&to_end(b"")), Outcome::Unknown);
  assert_eq!(detect(&to_end(b"mp42")), Outcome::Unknown);
  assert_eq!(detect(&to_end(b"isom\0\0\0\0mp42xy")), Outcome::Unknown);
  assert_eq!(detect(&to_end(b"mp42\0\0\0\0")), identified("MP4", Level::Certain));
  // Where detection does not know the end, the box holds its minor version once the bytes read pass it.
  let limited = |length: usize| ended(&to_end(b"mp42\0\0\0\0")[..length], LIMIT);
  assert!(matches!(
    limited(14),
    Outcome::InsufficientData { needed: Some(16), .. }
  ));
  assert_eq!(limited(16), identified("MP4", Level::Certain));
}

#[test]
fn keeps_the_sizes_of_incomplete_iso_boxes() {
  assert_eq!(detect(&[0, 0, 0, 2, b'f', b't', b'y']), Outcome::Unknown);
  let free = [&131_072_u32.to_be_bytes()[..], b"fre"].concat();
  assert_eq!(
    ended(&free, LIMIT),
    Outcome::InsufficientData {
      needed: Some(131_080),
      reason: Some(LIMIT_EXHAUSTED)
    }
  );
  let cut_inside = boxed(b"free", &[0; 100]);
  assert_eq!(detect(&cut_inside[..50]), truncated(116));
  assert_eq!(detect(&cut_inside), Outcome::Unknown);
}

#[test]
fn keeps_ebml_sizes_wide_and_inside_the_header() {
  let mut wide = vec![0x1A, 0x45, 0xDF, 0xA3, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00];
  wide.extend([0x42, 0x82, 0x84]);
  wide.extend(b"webm");
  assert_eq!(detect(&wide), identified("WebM", Level::Certain));
  let small = [0x1A, 0x45, 0xDF, 0xA3, 0x87, 0xEC];
  assert_eq!(detect(&small), Outcome::Unknown);
  assert_eq!(ended(&small, LIMIT), Outcome::Unknown);
}

#[test]
fn counts_the_block_positions_of_a_protected_adts_frame() {
  // Thirteen bytes hold the header and three CRCs, and no room for the position of the second block.
  let frames = padded(vec![0xFF, 0xF0, 0x50, 0x80, 0x01, 0xBF, 0xFD], 6, 0).repeat(3);
  assert_eq!(detect(&frames), Outcome::Unknown);
  // Fifteen bytes hold the position too.
  let frames = padded(vec![0xFF, 0xF0, 0x50, 0x80, 0x01, 0xFF, 0xFD], 8, 0).repeat(3);
  assert_eq!(detect(&frames), identified("ADTS", Level::High));
}

#[test]
fn judges_the_odd_byte_of_a_dts_header() {
  let small = BitWriter::new()
    .write(32, 0x6458_2025)
    .write(8, 0)
    .write(2, 0)
    .write(1, 0)
    .write(8, 15)
    .write(16, 99)
    .bytes();
  let substream = padded(small.clone(), 100 - small.len(), 0);
  let bytes = [substream.clone(), substream, small].concat();
  assert_eq!(detect(&bytes), identified("DTS", Level::High));
  let frame_then_zero = [super::fixtures::dts_frame(), vec![0x00]].concat();
  assert_eq!(detect(&frame_then_zero), Outcome::Unknown);
}

#[test]
fn bounds_the_size_of_an_obu() {
  let mut large = fixture("AV1")[..15].to_vec();
  large.extend([0x32, 0x80, 0x80, 0x80, 0x80, 0x10]);
  assert_eq!(detect(&large), Outcome::Unknown);
  // A temporal delimiter's size whose first byte holds a bit of value can no longer be 0, whatever follows.
  let continued = Input::new(&[0x12, 0x81], Cut::InputEnd);
  assert_eq!(evaluate_entry(entry("AV1"), &continued), Some(Evaluation::NoMatch));
}

#[test]
fn reads_slice_extensions_and_temporal_identifiers() {
  let extension_first = [&[0, 0, 0, 1, 0x74, 0x80, 0x00, 0x00][..], &fixture("H.264")].concat();
  assert_eq!(detect(&extension_first), Outcome::Unknown);
  let mut later = fixture("H.266");
  assert_eq!(later[5], 0x79);
  later[5] = 0x7A;
  assert_eq!(detect(&later), Outcome::Unknown);
}

#[test]
fn checks_the_sizes_of_the_64_bit_riff_forms() {
  let zero = |magic: &[u8]| [magic, &[0; 4], b"WAVEds64", &[28, 0, 0, 0]].concat();
  assert_eq!(detect(&zero(b"RF64")), Outcome::Unknown);
  assert_eq!(detect(&zero(b"BW64")), Outcome::Unknown);
  let mut sized = zero(b"RF64");
  sized[4] = 40;
  assert_eq!(detect(&sized), identified("RF64", Level::Certain));
  let mut empty = wave64();
  empty[16..24].fill(0);
  assert_eq!(detect(&empty), Outcome::Unknown);
}

#[test]
fn waits_on_a_partial_byte_order_mark_and_judges_a_half_read_code_unit() {
  let webvtt = entry("WebVTT");
  // The byte order mark and `WEBVTT` at the input's end decide, as the third review of the proposal asked, where this
  // test asked for the character after them too.
  let partial = Input::new(&[0xEF, 0xBB], Cut::InputEnd);
  assert_eq!(evaluate_entry(webvtt, &partial), Some(Evaluation::Pending(9)));
  assert_eq!(detect(b"\xEF\xBB\xBFWEBVTT\n"), identified("WebVTT", Level::Certain));
  // The byte order mark of UTF-16 is also an MPEG audio sync, whose run waits; SubStation Alpha's own rule decides.
  let utf16: Vec<u8> = b"[Script Info]".iter().flat_map(|byte| [*byte, 0]).collect();
  let script = |tail: &[u8]| [&[0xFF, 0xFE][..], &utf16, tail].concat();
  let own = |tail: &[u8]| evaluate_entry(entry("SSA/ASS"), &Input::new(&script(tail), Cut::InputEnd));
  assert_eq!(own(b"X"), Some(Evaluation::NoMatch));
  assert_eq!(own(b"\n"), Some(Evaluation::Pending(30)));
  assert_eq!(detect(&script(b"\n\0")), identified("SSA/ASS", Level::Certain));
}

#[test]
fn ends_the_usf_root_name_as_xml_does() {
  assert_eq!(detect(b"<USFSubtitles/"), truncated(15));
  assert_eq!(detect(b"<USFSubtitles/no>"), Outcome::Unknown);
  assert_eq!(detect(b"\x0C<USFSubtitles>"), Outcome::Unknown);
  assert_eq!(detect(b" \t\r\n<USFSubtitles\n"), identified("USF", Level::Certain));
}
