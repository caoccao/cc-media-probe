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

//! The normalized fields of a sequence parameter set, and what each forbidden value withholds.

use super::super::normalized::set_fields;
use super::builders::{MAIN_TEN, Payload, Shape, bare_sequence, read, sequence_set, tooled};
use crate::codecs::video::parameter_sets::agreement::SetFields;
use crate::model::{ChromaFormat, ColorRange, Rational, ScanType, Size};

/// The normalized fields of the set of `payload`, with the codes of its findings.
fn normalized(payload: &Payload) -> (SetFields, Vec<&'static str>) {
  let (fields, result) = read(payload);
  assert_eq!(result, Ok(()));
  let mut codes = Vec::new();
  let given = set_fields(&fields, &mut |finding| codes.push(finding.description().1));
  (given, codes)
}

/// Those of a set of `shape` without timing or usability information.
fn of(shape: Shape) -> (SetFields, Vec<&'static str>) {
  normalized(&bare_sequence(shape))
}

/// Those of the set that the tests start from with the usability information that `write` writes, of whole bytes.
fn beside(shape: Shape, write: impl FnOnce(&mut Payload)) -> (SetFields, Vec<&'static str>) {
  let mut written = Payload::default();
  write(&mut written);
  written.flag(true).align();
  let bytes = written.bare();
  normalized(&sequence_set(shape, |payload| {
    payload.flag(false).flag(false).flag(true);
    let size = bytes.len().checked_sub(1).unwrap();
    payload.unsigned(u32::try_from(size).unwrap()).align();
    for &byte in &bytes {
      payload.bits(8, byte.into());
    }
  }))
}

#[test]
fn gives_the_fields_of_a_main_ten_stream() {
  let (given, codes) = of(MAIN_TEN);
  assert_eq!(codes, Vec::<&str>::new());
  assert_eq!(given.profile, Some((1, Some("Main 10"))));
  assert_eq!(given.level, Some((67, Some("4.1"))));
  assert_eq!(given.high_tier, Some(false));
  let video = given.video;
  assert_eq!(video.coded_size, Size::new(1920, 1088));
  assert_eq!(video.visible_size, Size::new(1920, 1080));
  assert_eq!(video.bit_depth, Some(10));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  assert_eq!((video.scan_type, video.pixel_aspect_ratio), (None, None));
  assert_eq!((video.color, video.frame_rate), (None, None));
}

#[test]
fn names_each_profile_and_level_of_annex_a_alone() {
  let profiles = [
    (1, "Main 10"),
    (2, "Main 12"),
    (10, "Main 12 Intra"),
    (17, "Multilayer Main 10"),
    (33, "Main 10 4:4:4"),
    (34, "Main 12 4:4:4"),
    (35, "Main 16 4:4:4"),
    (42, "Main 12 4:4:4 Intra"),
    (43, "Main 16 4:4:4 Intra"),
    (49, "Multilayer Main 10 4:4:4"),
    (65, "Main 10 Still Picture"),
    (66, "Main 12 Still Picture"),
    (97, "Main 10 4:4:4 Still Picture"),
    (98, "Main 12 4:4:4 Still Picture"),
    (99, "Main 16 4:4:4 Still Picture"),
  ];
  for code in 0..128_u8 {
    let (given, codes) = of(Shape {
      profile: Some((code.into(), false, 67)),
      ..MAIN_TEN
    });
    let name = profiles.iter().find(|(known, _)| *known == code).map(|(_, name)| *name);
    assert_eq!(given.profile, name.map(|name| (code, Some(name))), "{code}");
    assert_eq!(codes.contains(&"h266.profile"), name.is_none(), "{code}");
  }
  // Each level is 16 times its major and 3 times its minor number.
  let levels = [
    (1, 0),
    (2, 0),
    (2, 1),
    (3, 0),
    (3, 1),
    (4, 0),
    (4, 1),
    (5, 0),
    (5, 1),
    (5, 2),
    (6, 0),
    (6, 1),
    (6, 2),
    (6, 3),
    (15, 5),
  ];
  for code in 0..=255_u8 {
    let (given, codes) = of(Shape {
      profile: Some((1, code == 255, code.into())),
      ..MAIN_TEN
    });
    let named = levels.iter().find(|(major, minor)| major * 16 + minor * 3 == code);
    let name = given.level.and_then(|(_, name)| name).map(str::to_owned);
    assert_eq!(name, named.map(|(major, minor)| format!("{major}.{minor}")), "{code}");
    assert_eq!(codes.contains(&"h266.level"), named.is_none(), "{code}");
  }
}

#[test]
fn a_tier_that_the_level_does_not_have_is_withheld() {
  for (high, level, expected) in [
    (false, 51, Some(false)),
    (true, 51, None),
    (true, 64, Some(true)),
    (true, 255, Some(true)),
    (false, 255, None),
  ] {
    let (given, codes) = of(Shape {
      profile: Some((1, high, level)),
      ..MAIN_TEN
    });
    assert_eq!(given.high_tier, expected, "{high} {level}");
    assert_eq!(codes.contains(&"h266.tier"), expected.is_none());
    assert!(given.level.is_some());
  }
}

#[test]
fn a_set_that_leaves_its_profile_to_another_gives_none_without_a_warning() {
  let (given, codes) = of(Shape {
    video: 1,
    profile: None,
    ..MAIN_TEN
  });
  assert_eq!((given.profile, given.level, given.high_tier), (None, None, None));
  assert_eq!(codes, Vec::<&str>::new());
  assert_eq!(given.video.coded_size, Size::new(1920, 1088));
}

#[test]
fn a_size_that_may_change_or_of_fields_is_no_frame_size() {
  let sizes = |payload: &Payload| {
    let (given, _) = normalized(payload);
    (given.video.coded_size, given.video.visible_size)
  };
  for (changes, stated) in [(false, true), (true, false)] {
    let set = bare_sequence(Shape {
      resampling: Some(changes),
      ..MAIN_TEN
    });
    assert_eq!(sizes(&set).0.is_some(), stated);
    assert_eq!(sizes(&set).1.is_some(), stated);
  }
  let mut fields = tooled(MAIN_TEN);
  fields.flag(false).flag(true).flag(false).flag(false);
  assert_eq!(sizes(&fields), (None, None));
}

#[test]
fn forbidden_sizes_windows_and_depths_are_withheld() {
  let zero = (0, 1088);
  let odd = (1920, 1084);
  for size in [zero, odd] {
    let (given, codes) = of(Shape {
      size,
      window: None,
      ..MAIN_TEN
    });
    assert_eq!((given.video.coded_size, codes), (None, vec!["h266.picture_size"]));
  }
  let (given, codes) = of(Shape {
    window: Some([480, 480, 0, 0]),
    ..MAIN_TEN
  });
  assert_eq!(codes, ["h266.conformance_window"]);
  assert_eq!(given.video.coded_size, Size::new(1920, 1088));
  assert_eq!(given.video.visible_size, None);
  let (given, codes) = of(Shape { depth: 9, ..MAIN_TEN });
  assert_eq!((given.video.bit_depth, codes), (None, vec!["h266.bit_depth"]));
  let (given, codes) = of(Shape { tree: 3, ..MAIN_TEN });
  assert_eq!(codes, ["h266.coding_tree_unit_size"]);
  assert_eq!(given.video.coded_size, Size::new(1920, 1088));
}

#[test]
fn every_chroma_format_scales_its_window() {
  let formats = [
    (0, ChromaFormat::Monochrome, (1916, 1085)),
    (1, ChromaFormat::Chroma420, (1912, 1082)),
    (2, ChromaFormat::Chroma422, (1912, 1085)),
    (3, ChromaFormat::Chroma444, (1916, 1085)),
  ];
  for (format, name, (width, height)) in formats {
    let (given, _) = of(Shape {
      format,
      window: Some([3, 1, 1, 2]),
      ..MAIN_TEN
    });
    assert_eq!(given.video.chroma_format, Some(name));
    assert_eq!(given.video.visible_size, Size::new(width, height));
  }
}

#[test]
fn the_usability_information_gives_the_scan_type_the_aspect_ratio_and_the_color() {
  let (given, codes) = beside(MAIN_TEN, |payload| {
    payload.flag(false).flag(true).bits(2, 0);
    payload.flag(true).flag(false).bits(8, 14).flag(false);
    payload
      .flag(true)
      .bits(8, 9)
      .bits(8, 16)
      .bits(8, 9)
      .flag(false)
      .flag(false);
  });
  assert_eq!(codes, Vec::<&str>::new());
  assert_eq!(given.video.scan_type, Some(ScanType::Interlaced));
  assert_eq!(given.video.pixel_aspect_ratio, Rational::new(4, 3));
  let color = given.video.color.unwrap();
  assert_eq!(
    (color.primaries(), color.transfer_characteristics()),
    (Some(9), Some(16))
  );
  assert_eq!(
    (color.matrix_coefficients(), color.range()),
    (Some(9), Some(&ColorRange::Limited))
  );
  for (progressive, interlaced, expected) in [
    (true, false, Some(ScanType::Progressive)),
    (false, false, None),
    (true, true, None),
  ] {
    let (given, _) = beside(MAIN_TEN, |payload| {
      payload.flag(progressive).flag(interlaced).bits(2, 0).bits(4, 0);
    });
    assert_eq!(given.video.scan_type, expected);
    assert_eq!((given.video.color, given.video.pixel_aspect_ratio), (None, None));
  }
}

#[test]
fn forbidden_usability_information_is_withheld() {
  let (given, codes) = beside(MAIN_TEN, |payload| {
    payload
      .bits(4, 0)
      .flag(true)
      .flag(true)
      .bits(8, 17)
      .flag(false)
      .bits(2, 0);
  });
  assert_eq!(
    (given.video.pixel_aspect_ratio, codes),
    (None, vec!["h266.aspect_ratio"])
  );
  // The identity needs 4:4:4 chroma.
  let identity = |format| {
    beside(Shape { format, ..MAIN_TEN }, |payload| {
      payload
        .bits(4, 0)
        .bits(2, 0)
        .flag(true)
        .bits(8, 1)
        .bits(8, 13)
        .bits(8, 0)
        .flag(true)
        .flag(false);
    })
  };
  let (given, codes) = identity(1);
  assert_eq!(codes, ["h266.matrix_coefficients"]);
  let color = given.video.color.unwrap();
  assert_eq!((color.primaries(), color.matrix_coefficients()), (Some(1), None));
  let (given, codes) = identity(3);
  assert_eq!(codes, Vec::<&str>::new());
  assert_eq!(given.video.color.unwrap().matrix_coefficients(), Some(0));
}

#[test]
fn a_clock_of_zero_or_a_duration_beyond_its_range_gives_no_rate() {
  for (tick, scale, duration, fails) in [
    (0, 25, 0, true),
    (1, 0, 0, true),
    (1, 25, 2048, true),
    (1, 25, 2047, false),
  ] {
    let (given, codes) = normalized(&sequence_set(MAIN_TEN, |payload| {
      payload.flag(true).bits(32, tick).bits(32, scale).bits(2, 0);
      payload.flag(true).unsigned(duration).flag(false).flag(false);
    }));
    assert_eq!(given.video.frame_rate.is_none(), fails, "{tick} {scale} {duration}");
    assert_eq!(codes.contains(&"h266.timing"), fails);
  }
}
