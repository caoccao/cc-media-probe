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

//! The normalized fields: the names of the profiles and levels, the sizes, the depths, and the candidates' agreement.

use super::super::constants::{LEVELS, PROFILES};
use super::super::names::{level_name, profile_name};
use super::super::normalized::set_fields;
use super::super::sequence::Sequence;
use super::support::{
  MAIN_TEN, PROGRESSIVE, RECORD, Shape, bare_sequence, codes, details, fixed_rate, high_dynamic_range, packet, parsed,
  record, sequence_set, unit,
};
use crate::codecs::VideoHeader;
use crate::codecs::video::parameter_sets::constants::DISAGREEING_FIELDS;
use crate::model::{ChromaFormat, Rational, ScanType, Size};

/// The fields that a record of one set of `shape` without a VUI gives, and the codes of its findings.
fn fields(shape: Shape) -> (VideoHeader, Vec<&'static str>) {
  let mapped = parsed(&bare_sequence(shape));
  let codes = codes(&mapped);
  (mapped.video, codes)
}

/// The nine flags of Table A.2 above the constraint bits of a progressive stream, and the flag of 14 bits below them.
fn constraints(flags: u64, fourteen: bool) -> u64 {
  PROGRESSIVE | flags.checked_shl(35).unwrap() | u64::from(fourteen).checked_shl(34).unwrap()
}

#[test]
fn an_hdr10_stream_gives_every_field() {
  let mapped = parsed(&sequence_set(MAIN_TEN, high_dynamic_range));
  assert_eq!(codes(&mapped), [""; 0]);
  let video = &mapped.video;
  assert_eq!(
    video.profile.as_ref().and_then(|profile| profile.name()),
    Some("Main 10")
  );
  assert_eq!(video.level.as_ref().and_then(|level| level.code()), Some("153"));
  assert_eq!(video.tier.as_ref().and_then(|tier| tier.name()), Some("Main"));
  assert_eq!(
    (video.coded_size, video.visible_size),
    (Size::new(3840, 2160), Size::new(3840, 2160))
  );
  assert_eq!(video.bit_depth, Some(10));
  assert_eq!(video.chroma_format, Some(ChromaFormat::Chroma420));
  assert_eq!(video.pixel_aspect_ratio, Rational::new(1, 1));
  assert_eq!(video.scan_type, Some(ScanType::Progressive));
  assert_eq!(video.frame_rate, Rational::new(60_000, 1001));
  assert!(
    video
      .color
      .as_ref()
      .is_some_and(|color| color.primaries().is_some() && color.range().is_some())
  );
  // The sets give each field, so the record declares none.
  assert_eq!(video.declared, crate::codecs::Declared::default());
}

#[test]
fn every_profile_of_the_tables_is_named_by_its_flags() {
  let cases = [
    (1, constraints(0, false), "Main"),
    (2, constraints(0, false), "Main 10"),
    (2, constraints(0b0_0000_0010, false), "Main 10 Still Picture"),
    (3, constraints(0, false), "Main Still Picture"),
    (4, constraints(0b1_1111_1001, false), "Monochrome"),
    (4, constraints(0b1_0011_0001, false), "Main 12"),
    (4, constraints(0b1_1010_0001, false), "Main 4:2:2 10"),
    (4, constraints(0b1_1000_0001, false), "Main 4:4:4 10"),
    (4, constraints(0b1_1011_0100, false), "Main 10 Intra"),
    (4, constraints(0b0_0000_0101, false), "Main 4:4:4 16 Intra"),
    (4, constraints(0b1_1100_0111, false), "Main 4:4:4 Still Picture"),
    (5, constraints(0b1_1100_0001, true), "High Throughput 4:4:4"),
    (5, constraints(0b0_0000_0001, true), "High Throughput 4:4:4 14"),
    (5, constraints(0b0_0000_0100, false), "High Throughput 4:4:4 16 Intra"),
    (9, constraints(0b1_1111_0001, true), "Screen-Extended Main"),
    (9, constraints(0b1_1000_0001, true), "Screen-Extended Main 4:4:4 10"),
    (
      11,
      constraints(0b1_1100_0001, true),
      "Screen-Extended High Throughput 4:4:4",
    ),
  ];
  for (profile, constraints, name) in cases {
    assert_eq!(profile_name(profile, constraints), Some(name));
  }
  // A combination that the tables reserve, a multilayer profile and one of no annex have no name.
  assert_eq!(profile_name(4, constraints(0, false)), None);
  assert_eq!(profile_name(5, constraints(0b1_1100_0001, false)), None);
  assert_eq!(
    (profile_name(6, 0), profile_name(0, 0), profile_name(31, u64::MAX)),
    (None, None, None)
  );
  // Each pattern of the table is told by itself alone, but Main 10's, which every Main 10 stream has.
  for &(code, _, value, name) in PROFILES.iter().filter(|&&(code, ..)| code > 3) {
    let bits = u64::from(value);
    assert_eq!(
      profile_name(code, constraints(bits & 0x1ff, bits & 0x200 != 0)),
      Some(name)
    );
  }
}

#[test]
fn every_level_is_thirty_times_its_number() {
  for &(code, name) in &LEVELS {
    let (major, minor) = name.split_once('.').unwrap_or((name, "0"));
    let tenths = major.parse::<u32>().unwrap() * 10 + minor.parse::<u32>().unwrap();
    assert_eq!(u32::from(code), tenths * 3);
    assert_eq!(level_name(code), Some(name));
  }
  assert_eq!((level_name(0), level_name(100)), (None, None));
  let (video, codes) = fields(Shape { level: 100, ..MAIN_TEN });
  // The set names no level, so the record's stands, as a declared one.
  assert_eq!(video.level.as_ref().and_then(|level| level.name()), Some("5.1"));
  assert_eq!(codes, ["h265.level"]);
}

#[test]
fn the_conformance_window_is_in_units_of_the_chroma_format() {
  let cases = [
    (1, [0, 0, 0, 4], (1920, 1088), Size::new(1920, 1080)),
    (2, [1, 2, 3, 5], (1920, 1088), Size::new(1914, 1080)),
    (3, [1, 2, 3, 5], (1920, 1088), Size::new(1917, 1080)),
    (0, [0, 0, 0, 8], (1920, 1088), Size::new(1920, 1080)),
  ];
  for (format, window, size, visible) in cases {
    let (video, codes) = fields(Shape {
      format,
      size,
      window: Some(window),
      ..MAIN_TEN
    });
    assert_eq!(
      (video.coded_size, video.visible_size),
      (Size::new(1920, 1088), visible),
      "{format}"
    );
    assert_eq!(codes, [""; 0]);
  }
  let empty = Shape {
    size: (64, 64),
    window: Some([0, 32, 0, 0]),
    ..MAIN_TEN
  };
  let (video, codes) = fields(empty);
  assert_eq!((video.coded_size, video.visible_size), (Size::new(64, 64), None));
  assert_eq!(codes, ["h265.conformance_window"]);
}

#[test]
fn depths_that_differ_give_no_common_depth_and_forbidden_ones_warn() {
  // The record declares 10 bits, which two depths that differ rule out, and a forbidden one leaves to it.
  let (video, codes) = fields(Shape {
    depths: (2, 0),
    ..MAIN_TEN
  });
  assert_eq!((video.bit_depth, codes.as_slice()), (None, &[][..]));
  let (video, codes) = fields(Shape {
    depths: (9, 9),
    ..MAIN_TEN
  });
  assert_eq!((video.bit_depth, codes.as_slice()), (Some(10), &["h265.bit_depth"][..]));
  assert_eq!(
    fields(Shape {
      format: 0,
      depths: (4, 0),
      ..MAIN_TEN
    })
    .0
    .bit_depth,
    Some(12)
  );
  // A monochrome set has luma's precision alone, whatever its chroma depth, the review's case first; luma's beyond the
  // range leaves the record's.
  for (depths, expected, warned) in [
    ((4, 9), 12, true),
    ((8, u32::MAX - 1), 16, true),
    ((4, 8), 12, false),
    ((9, 4), 10, true),
    ((9, 9), 10, true),
  ] {
    let (video, codes) = fields(Shape {
      format: 0,
      depths,
      ..MAIN_TEN
    });
    assert_eq!(video.bit_depth, Some(expected), "{depths:?}");
    let declared = video.declared.contains(crate::codecs::DeclaredField::BitDepth);
    assert_eq!(declared, expected == 10, "{depths:?}");
    let warnings: &[&str] = if warned { &["h265.bit_depth"] } else { &[] };
    assert_eq!(codes, warnings, "{depths:?}");
  }
  let (video, codes) = fields(Shape { format: 4, ..MAIN_TEN });
  assert_eq!(
    (video.chroma_format, codes.as_slice()),
    (Some(ChromaFormat::Chroma420), &["h265.chroma_format"][..])
  );
}

#[test]
fn a_forbidden_profile_space_or_identifier_warns() {
  let mut set = bare_sequence(MAIN_TEN).trailed();
  // general_profile_space 1, in the two bits after the first byte
  set[1] |= 0x40;
  let (_, mapped) = packet(RECORD, &record(&[(33, &[unit(33, &set)])], &[]));
  assert_eq!(codes(&mapped), ["h265.profile_space"]);
  assert!(mapped.video.profile.is_some());
  assert_eq!(
    fields(Shape {
      identifier: 16,
      ..MAIN_TEN
    })
    .1,
    ["h265.identifier"]
  );
}

#[test]
fn the_source_flags_give_the_scan_type() {
  for (flags, scan) in [
    (0b10, Some(ScanType::Progressive)),
    (0b01, Some(ScanType::Interlaced)),
    (0b11, None),
    (0b00, None),
  ] {
    let constraints = flags << 46;
    assert_eq!(
      fields(Shape {
        constraints,
        ..MAIN_TEN
      })
      .0
      .scan_type,
      scan
    );
  }
}

#[test]
fn a_size_that_the_specification_forbids_is_withheld_with_a_warning() {
  // The smallest coding block is of 8 samples; the review's cases first.
  for size in [(0, 2160), (1919, 1080), (3840, 0), (3840, 2164), (4, 8)] {
    let (video, codes) = fields(Shape { size, ..MAIN_TEN });
    assert_eq!((video.coded_size, video.visible_size), (None, None), "{size:?}");
    assert_eq!(codes, ["h265.picture_size"], "{size:?}");
    // The other fields stand.
    assert_eq!(video.bit_depth, Some(10));
  }
  let mapped = parsed(&bare_sequence(Shape {
    size: (1919, 1080),
    ..MAIN_TEN
  }));
  assert_eq!(
    details(&mapped).sequence_parameter_sets()[0].picture_width_in_luma_samples(),
    Some(1919)
  );
  // A forbidden size gives no warning of its window, and an allowed one that is no multiple of 16 stands.
  let window = Some([0, 4000, 0, 0]);
  let size = (1919, 1080);
  assert_eq!(
    fields(Shape {
      size,
      window,
      ..MAIN_TEN
    })
    .1,
    ["h265.picture_size"]
  );
  let size = (1928, 1080);
  assert_eq!(
    fields(Shape { size, ..MAIN_TEN }),
    (
      VideoHeader {
        coded_size: Size::new(1928, 1080),
        visible_size: Size::new(1928, 1080),
        ..fields(MAIN_TEN).0
      },
      vec![]
    )
  );
}

#[test]
fn a_smallest_block_beyond_every_size_forbids_each() {
  let set = |bits: u32| {
    let mut set = Sequence {
      picture_width_in_luma_samples: Some(1 << 30),
      picture_height_in_luma_samples: Some(1 << 30),
      conformance_window_flag: Some(false),
      video_usability_information_present_flag: Some(false),
      ..Sequence::default()
    };
    let mut warnings = Vec::new();
    // Before the smallest block is read, no size but 0 is forbidden.
    set_fields(&set, &mut |finding| warnings.push(finding));
    assert_eq!(warnings, []);
    set.log2_minimum_luma_coding_block_size_minus_three = Some(bits);
    let fields = set_fields(&set, &mut |finding| warnings.push(finding));
    (fields.video.coded_size, warnings.len())
  };
  assert_eq!(set(27), (Size::new(1 << 30, 1 << 30), 0));
  for bits in [28, 29, 61, u32::MAX - 1] {
    assert_eq!(set(bits), (None, 1), "{bits}");
  }
}

#[test]
fn a_forbidden_sample_aspect_ratio_or_matrix_is_withheld_with_a_warning() {
  // EXTENDED_SAR with `ratio`, and the BT.709 code points but for `matrix`
  let set = |shape: Shape, ratio: (u64, u64), matrix: u64| {
    let mapped = parsed(&sequence_set(shape, |payload| {
      payload.flag(true).bits(8, 255).bits(16, ratio.0).bits(16, ratio.1);
      payload.flag(false);
      payload.flag(true).bits(3, 5).flag(false).flag(true);
      payload.bits(8, 1).bits(8, 1).bits(8, matrix);
      // No chroma location, then no field flags, default display window, timing or restriction
      for _ in 0..7 {
        payload.flag(false);
      }
    }));
    let color = mapped.video.color.clone().unwrap();
    assert!(color.primaries().is_some() && color.transfer_characteristics().is_some());
    (
      mapped.video.pixel_aspect_ratio,
      color.matrix_coefficients().is_some(),
      codes(&mapped),
    )
  };
  let full = Shape { format: 3, ..MAIN_TEN };
  assert_eq!(set(MAIN_TEN, (4, 3), 1), (Rational::new(4, 3), true, vec![]));
  // The review's cases: 8 to 6, and the identity matrix beside 4:2:0.
  assert_eq!(set(MAIN_TEN, (8, 6), 1), (None, true, vec!["h265.aspect_ratio"]));
  assert_eq!(set(MAIN_TEN, (0, 6), 1), (None, true, vec![]));
  let forbidden = vec!["h265.matrix_coefficients"];
  assert_eq!(set(MAIN_TEN, (0, 0), 0), (None, false, forbidden.clone()));
  assert_eq!(set(full, (0, 0), 0), (None, true, vec![]));
  let unequal = Shape { depths: (2, 0), ..full };
  assert_eq!(set(unequal, (0, 0), 0), (None, false, forbidden));
}

/// The NAL units of the sequence parameter sets of `shapes`, without a VUI.
fn units(shapes: &[Shape]) -> Vec<Vec<u8>> {
  shapes
    .iter()
    .map(|&shape| unit(33, &bare_sequence(shape).trailed()))
    .collect()
}

#[test]
fn candidates_that_disagree_give_none_of_the_fields_that_they_disagree_on() {
  // The review's case: a progressive set and an interlaced one, alike but for that.
  let interlaced = Shape {
    identifier: 1,
    constraints: 1 << 46,
    ..MAIN_TEN
  };
  let (_, mapped) = packet(RECORD, &record(&[(33, &units(&[MAIN_TEN, interlaced]))], &[]));
  assert_eq!(mapped.video.scan_type, None);
  assert_eq!(mapped.video.coded_size, Size::new(3840, 2160));
  assert_eq!(codes(&mapped), ["h265.candidates_disagree"]);
  let message = mapped.findings[0].description().2;
  assert!(message.ends_with(": scan_type"), "{message}");
  // Two sets that differ in every field that a set gives name every one, and give none but what the record declares.
  let mut tiered = sequence_set(
    Shape {
      identifier: 1,
      format: 2,
      size: (1920, 1080),
      depths: (0, 0),
      // Main 4:2:2 10, of an interlaced source
      constraints: 1 << 46 | 0b1_1010_0001 << 35,
      level: 120,
      profile: 4,
      ..MAIN_TEN
    },
    |payload| {
      payload.flag(true).bits(8, 2);
      payload.flag(false).flag(false).flag(false).flag(false);
      payload.flag(false).flag(false).flag(false);
      fixed_rate(payload, 1);
      payload.flag(false);
    },
  )
  .trailed();
  // general_tier_flag, after general_profile_space
  tiered[1] |= 0x20;
  let sets = [
    unit(33, &sequence_set(MAIN_TEN, high_dynamic_range).trailed()),
    unit(33, &tiered),
  ];
  let (_, mapped) = packet(RECORD, &record(&[(33, &sets)], &[]));
  let message = mapped.findings[0].description().2;
  assert!(
    message.ends_with(&format!(": {}", DISAGREEING_FIELDS.join(", "))),
    "{message}"
  );
  let declared = packet(RECORD, &record(&[], &[])).1.video;
  assert_eq!(mapped.video, declared);
}

#[test]
fn candidates_give_the_fields_on_which_they_agree() {
  let other = Shape {
    identifier: 1,
    size: (1920, 1080),
    ..MAIN_TEN
  };
  let (_, mapped) = packet(RECORD, &record(&[(33, &units(&[MAIN_TEN, other]))], &[]));
  assert_eq!(
    (
      mapped.video.coded_size,
      mapped.video.visible_size,
      mapped.video.bit_depth
    ),
    (None, None, Some(10))
  );
  assert_eq!(codes(&mapped), ["h265.candidates_disagree"]);
  let message = mapped.findings[0].description().2;
  assert!(message.ends_with(": coded_size, visible_size"), "{message}");
  // A later set of the same identifier takes the place of the one before it.
  let later = Shape { identifier: 0, ..other };
  let (_, mapped) = packet(RECORD, &record(&[(33, &units(&[MAIN_TEN, later]))], &[]));
  assert_eq!(mapped.video.coded_size, Size::new(1920, 1080));
  assert_eq!(codes(&mapped), [""; 0]);
}
