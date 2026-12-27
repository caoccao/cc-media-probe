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

//! The reader of a VobSub index text on the fixture, on each line that it tells apart and on each fault, and its
//! details.

use super::VobSubHeader;
use crate::codecs::Assembled;
use crate::codecs::reading::{Mapped, fixture, gives_nothing_under_less_work, read, verify};
use crate::details::{CodecDetails, VobSubDetails};
use crate::model::{Provenance, Size};

fn details(mapped: Mapped) -> VobSubDetails {
  match mapped.details {
    CodecDetails::VobSub(details) => details,
    other => panic!("{other:?}"),
  }
}

/// The codes of the warnings of `text`, its canvas and its details, which hold every line that is no size and no
/// palette.
fn index(text: &[u8]) -> (Vec<&'static str>, Option<Size>, VobSubDetails) {
  let (ending, mapped) = read::<VobSubHeader>((), text);
  assert!(matches!(ending, Assembled::Parsed(_)), "{text:?} {ending:?}");
  let codes = mapped.findings.iter().map(|finding| finding.description().1).collect();
  let canvas = mapped.subtitle.canvas_size.clone().map(|(size, _)| size);
  (codes, canvas, details(mapped))
}

fn settings(details: &VobSubDetails) -> Vec<(Option<&str>, Option<&str>)> {
  let settings = details.settings().iter();
  settings.map(|setting| (setting.name(), setting.value())).collect()
}

#[test]
fn reads_the_lines_of_an_index() {
  let mapped = verify::<VobSubHeader>((), "vobsub/index-text");
  let canvas = Some((Size::new(720, 480).unwrap(), Provenance::Bitstream));
  assert_eq!(mapped.subtitle.canvas_size, canvas);
  assert_eq!(mapped.subtitle.text_encoding, None);
  let details = details(mapped);
  assert_eq!((details.frame_width(), details.frame_height()), (Some(720), Some(480)));
  assert_eq!(details.palette().len(), 16);
  assert_eq!((details.palette()[1], details.palette()[15]), ([0x7e; 3], [0xfd; 3]));
  let settings = settings(&details);
  assert_eq!(settings.len(), 9);
  assert_eq!(settings[4], (Some("fadein/out"), Some("50, 50")));
  assert_eq!(settings[7], (Some("forced subs"), Some("OFF")));
  let custom = "OFF, tridx: 0000, colors: 000000, 000000, 000000, 000000";
  assert_eq!(settings[8], (Some("custom colors"), Some(custom)));
}

#[test]
fn passes_comments_over_and_leaves_out_a_line_without_a_name() {
  let text =
    b"# VobSub index file, v7 (do not modify this line!)\r\n\r\n  size: 720x576  \r\nid: en, index: 0\r\nempty:\r\n";
  let (codes, canvas, details) = index(text);
  assert_eq!((codes, canvas), (vec![], Size::new(720, 576)));
  assert_eq!(
    settings(&details),
    [(Some("id"), Some("en, index: 0")), (Some("empty"), None)]
  );
  for text in [
    &b"alpha: 1\nno colon here\n"[..],
    b"alpha: 1\n: no name\n",
    b"alpha: 1\nname\xff: 2\n",
  ] {
    let (codes, _, details) = index(text);
    assert_eq!(codes, ["vobsub.line"], "{text:?}");
    assert_eq!(settings(&details), [(Some("alpha"), Some("1"))]);
  }
}

#[test]
fn a_size_or_a_palette_that_is_none_stays_text() {
  for size in [
    "720",
    "720x",
    "x480",
    "720x480x1",
    "-720x480",
    "4294967296x1",
    "720 x 480",
  ] {
    let (codes, canvas, details) = index(format!("size: {size}").as_bytes());
    assert_eq!((codes, canvas), (vec!["vobsub.size"], None), "{size}");
    assert_eq!(settings(&details), [(Some("size"), Some(size))]);
    assert_eq!(details.frame_width(), None);
  }
  let (codes, canvas, details) = index(b"size: 0x480");
  assert_eq!((codes, canvas), (vec!["vobsub.size"], None));
  assert_eq!((details.frame_width(), details.frame_height()), (Some(0), Some(480)));
  let colors = |count: usize, color: &str| vec![color; count].join(", ");
  for palette in [
    colors(15, "000000"),
    colors(17, "000000"),
    colors(16, "00000"),
    colors(16, "00000g"),
    "0".repeat(100_000),
  ] {
    let (codes, _, details) = index(format!("palette: {palette}").as_bytes());
    assert_eq!(codes, ["vobsub.palette"], "{palette}");
    assert_eq!(details.palette(), [[0; 3]; 0]);
    assert_eq!(settings(&details), [(Some("palette"), Some(palette.as_str()))]);
  }
  let (codes, _, details) = index(format!("palette:{}", colors(16, "FBff8B")).as_bytes());
  assert_eq!((codes, details.palette()[0]), (vec![], [0xfb, 0xff, 0x8b]));
}

#[test]
fn a_text_that_the_work_units_cut_gives_nothing() {
  let bytes = fixture("vobsub/index-text");
  gives_nothing_under_less_work::<VobSubHeader>((), &bytes, |header| *header == VobSubHeader::default());
}

#[test]
fn the_first_size_and_palette_count_and_later_ones_stay_text() {
  let (codes, canvas, details) = index(b"size: 1x2\nsize: 3x4\nsize: x\n");
  assert_eq!((codes, canvas), (vec![], Size::new(1, 2)));
  assert_eq!(
    settings(&details),
    [(Some("size"), Some("3x4")), (Some("size"), Some("x"))]
  );
}

#[test]
fn a_text_that_names_nothing_is_no_index() {
  for text in [
    &b"# a comment alone\n"[..],
    b"\n",
    b"\x01\x02\x03",
    b"no line has a name",
  ] {
    let (ending, mapped) = read::<VobSubHeader>((), text);
    assert_eq!(ending, Assembled::Malformed, "{text:?}");
    assert_eq!(details(mapped).settings(), []);
  }
}
