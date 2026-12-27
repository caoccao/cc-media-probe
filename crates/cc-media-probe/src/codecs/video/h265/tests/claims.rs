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
//! The profiles that the compatibility flags claim beside the profile of a set: those whose constraint flags the set
//! states, in the bitstream that a video parameter set allows (the reviews of revisions 252 to 254 of plan Phase 4,
//! task 9).

use std::ops::RangeInclusive;

use super::super::constants::{PROFILE_COMPATIBILITY, RESERVED_LAYER_COUNT};
use super::super::normalized::{set_fields, video_findings};
use super::super::sequence::Sequence;
use super::super::video::Video;
use super::conformance::flag;
use super::support::{MAIN_TEN, RECORD, Shape, bare_sequence, codes, packet, record, unit};
use crate::codecs::CodecFinding;

/// The constraint flags that indicate a profile of each `general_profile_idc`, those of Tables A.2, A.3, A.5, A.7, H.4
/// and G.2 and of sections G.11.1.1, G.11.1.2, H.11.1.1 and I.11.1.1: from `general_max_14bit_constraint_flag` and
/// `general_max_12bit_constraint_flag` to `general_lower_bit_rate_constraint_flag`, `x` for a flag that may be either
/// or that the specification does not name there.
const INDICATIONS: [(u32, &[&str]); 11] = [
  (
    4,
    &[
      "x111111001",
      "x110111001",
      "x100111001",
      "x000111001",
      "x100110001",
      "x110100001",
      "x100100001",
      "x111000001",
      "x110000001",
      "x100000001",
      "x11111010x",
      "x11011010x",
      "x10011010x",
      "x11010010x",
      "x10010010x",
      "x11100010x",
      "x11000010x",
      "x10000010x",
      "x00000010x",
      "x11100011x",
      "x00000011x",
    ],
  ),
  (5, &["1111000001", "1110000001", "1000000001", "000000010x"]),
  (6, &["x111110001", "x110110001"]),
  (7, &["x111110001", "x110110001"]),
  (8, &["x111110001"]),
  (9, &["1111110001", "1110110001", "1111000001", "1110000001"]),
  (10, &["1111111001", "1100111001", "0000111001", "1111000001"]),
  (11, &["1111000001", "1110000001", "1000000001"]),
  (12, &["x111110001"]),
  (13, &["x110110001"]),
  (14, &["1111111001", "1110111001", "1100111001", "0000111001"]),
];

/// The places in `INDICATIONS` of the flags that the syntax states beside the identifiers `indicated` (section 7.3.3).
fn stated(indicated: &[u32]) -> RangeInclusive<usize> {
  let any = |profiles: RangeInclusive<u32>| indicated.iter().any(|profile| profiles.contains(profile));
  match (any(5..=5) || any(9..=11), any(4..=11), any(2..=2)) {
    (true, ..) => 0..=9,
    (_, true, _) => 1..=9,
    // general_one_picture_only_constraint_flag alone
    (.., true) => 8..=8,
    _ => RangeInclusive::new(1, 0),
  }
}

/// Whether `digits` indicate a profile of `profile` by those of them that the syntax states, at the places `stated`.
fn indicates(profile: u32, digits: &str, stated: &RangeInclusive<usize>) -> bool {
  let rows = INDICATIONS.iter().find(|(code, _)| *code == profile).unwrap().1;
  rows.iter().any(|row| {
    let mut places = row.chars().zip(digits.chars()).enumerate();
    places.all(|(place, (row, digit))| row == 'x' || row == digit || !stated.contains(&place))
  })
}

/// The constraint bits of `digits`, ordered as in `INDICATIONS`.
fn constraint_bits(digits: &str) -> u64 {
  let combination = u64::from_str_radix(digits, 2).unwrap();
  // The highest is general_max_14bit_constraint_flag, which follows the nine others.
  (combination & 0x1ff) << 35 | (combination >> 9) << 34
}

/// The codes that a sequence parameter set of `profile`, `flags` and `constraints` warns of, and whether it gives a
/// profile.
fn warnings(profile: u32, flags: u32, constraints: u64) -> (Vec<&'static str>, bool) {
  let set = Sequence {
    profile_space: Some(0),
    profile_indication: Some(u8::try_from(profile).unwrap()),
    profile_compatibility_flags: Some(flags),
    constraint_indicator_flags: Some(constraints),
    ..Sequence::default()
  };
  let mut warnings = Vec::new();
  let fields = set_fields(&set, &mut |finding| warnings.push(finding.description().1));
  (warnings, fields.profile.is_some())
}

#[test]
fn a_compatibility_flag_claims_a_combination_of_its_clause_alone() {
  for (claimed, _) in INDICATIONS {
    for combination in 0..1_024_u64 {
      let digits = format!("{combination:010b}");
      // The claim beside Main, whose syntax states no flag, beside Main 10, whose syntax states one, beside a profile
      // whose syntax states nine and one whose syntax states ten, and beside its own identifier, which its own finding
      // judges
      for profile in [1, 2, 4, 5, claimed] {
        let stated = stated(&[profile, claimed]);
        let warned = claimed != profile && !indicates(claimed, &digits, &stated);
        let (codes, stands) = warnings(profile, flag(profile) | flag(claimed), constraint_bits(&digits));
        let case = format!("{profile} {claimed} {digits}");
        assert_eq!(codes.contains(&"h265.profile_compatibility"), warned, "{case}");
        // The profile stands beside another's flag, where Annex A specifies it.
        let own = match profile {
          1 | 2 => true,
          4 | 5 | 9 | 11 => indicates(profile, &digits, &stated),
          _ => false,
        };
        assert_eq!(stands, own, "{case}");
        assert_eq!(codes.contains(&"h265.profile"), !own, "{case}");
      }
    }
  }
}

#[test]
fn a_flag_of_the_multiview_range_extensions_is_judged_beside_a_profile_that_states_its_constraint_flags() {
  // The review's case, High Throughput 4:4:4 beside the flag of 14, whose Table G.2 reserves its constraint flags, in a
  // set and in a record; then the constraint flags of Monochrome, which Table G.2 holds for Multiview Monochrome, in a
  // set of profile 4
  let constraints = 0xbe0c_0000_0000;
  let shape = Shape {
    profile: 5,
    constraints,
    ..MAIN_TEN
  };
  let mut set = bare_sequence(shape).trailed();
  let mut bytes = record(&[(33, &[unit(33, &set)])], &[]);
  bytes[1] = 5;
  bytes[2..6].copy_from_slice(&flag(5).to_be_bytes());
  bytes[6..12].copy_from_slice(&constraints.to_be_bytes()[2..]);
  assert_eq!(codes(&packet(RECORD, &bytes).1), [""; 0]);
  let claims = 0x0402_0000_u32.to_be_bytes();
  let mut by_record = bytes.clone();
  by_record[2..6].copy_from_slice(&claims);
  assert_eq!(
    codes(&packet(RECORD, &by_record).1),
    ["h265_configuration.profile_compatibility"]
  );
  set[2..6].copy_from_slice(&claims);
  let mut by_set = record(&[(33, &[unit(33, &set)])], &[]);
  by_set[1..12].copy_from_slice(&bytes[1..12]);
  let mapped = packet(RECORD, &by_set).1;
  assert_eq!(codes(&mapped), ["h265.profile_compatibility"]);
  let profile = mapped.video.profile.as_ref().and_then(|profile| profile.name());
  assert_eq!(profile, Some("High Throughput 4:4:4"));
  for (digits, warned) in [("0111111001", false), ("0111000001", true)] {
    let (codes, stands) = warnings(4, flag(4) | flag(14), constraint_bits(digits));
    assert_eq!(codes.contains(&"h265.profile_compatibility"), warned, "{digits}");
    assert!(stands, "{digits}");
  }
}

#[test]
fn a_still_picture_of_main_ten_claims_no_profile_that_holds_many() {
  // The review's case, Main 10 Still Picture beside the flag of 13, Multiview Extended 10, whose section G.11.1.2 needs
  // general_one_picture_only_constraint_flag 0, and 12 and 14 so, in a set and in a record
  let one_picture = 1 << 36;
  for claimed in [12, 13, 14] {
    let flags = flag(2) | flag(claimed);
    assert_eq!(
      warnings(2, flags, one_picture),
      (vec!["h265.profile_compatibility"], true),
      "{claimed}"
    );
    assert_eq!(warnings(2, flags, 0), (vec![], true), "{claimed}");
    // Main states no flag of the ten, unless the flag of 2 makes the syntax state it
    assert_eq!(warnings(1, flag(1) | flag(claimed), 0), (vec![], true), "{claimed}");
    let (codes, _) = warnings(1, flag(1) | flags, one_picture);
    assert_eq!(codes, ["h265.profile_compatibility"], "{claimed}");
  }
  // The profiles of Annex A whose clauses name no value of the flag
  assert_eq!(warnings(2, flag(1) | flag(2) | flag(3), one_picture), (vec![], true));
  let mut bytes = record(&[(33, &[unit(33, &bare_sequence(MAIN_TEN).trailed())])], &[]);
  bytes[2..6].copy_from_slice(&0x2004_0000_u32.to_be_bytes());
  assert_eq!(codes(&packet(RECORD, &bytes).1), [""; 0]);
  bytes[7] |= 0x10;
  assert_eq!(
    codes(&packet(RECORD, &bytes).1),
    ["h265_configuration.profile_compatibility"]
  );
}

/// The findings of a video parameter set of Main 10 with `flags`, `constraints` and `layers` less 1, whose base layer
/// lies in the bitstream.
fn video_warnings(flags: u32, constraints: u64, layers: Option<u8>) -> Vec<CodecFinding> {
  let set = Video {
    base_layer_internal_flag: Some(true),
    maximum_layers_minus_one: layers,
    profile_space: Some(0),
    profile_indication: Some(2),
    profile_compatibility_flags: Some(flags),
    constraint_indicator_flags: Some(constraints),
    ..Video::default()
  };
  let mut findings = Vec::new();
  video_findings(&set, &mut |finding| findings.push(finding));
  findings
}

#[test]
fn a_video_set_of_one_layer_claims_the_profiles_of_annex_a_alone() {
  // The review's case, Main 10 beside the flag of Multiview Main, whose constraint flags are 0
  assert_eq!(video_warnings(0x2200_0000, 0, Some(0)), [PROFILE_COMPATIBILITY]);
  for claimed in 1..=14 {
    let flags = flag(2) | flag(claimed);
    // Constraint flags that indicate a profile of the identifier, whichever they are, where it has any
    let digits = INDICATIONS
      .iter()
      .find(|(code, _)| *code == claimed)
      .map_or("0000000000", |(_, rows)| rows[0]);
    let constraints = constraint_bits(&digits.replace('x', "0"));
    let of = |layers| video_warnings(flags, constraints, layers).contains(&PROFILE_COMPATIBILITY);
    // Section 7.4.4 allows one layer the identifiers of Annex A, and section F.7.4.4 several layers the others.
    assert_eq!(of(Some(0)), !matches!(claimed, 1..=5 | 9 | 11), "{claimed}");
    assert!(!of(Some(1)) && !of(None), "{claimed}");
  }
  for claimed in [0, 15, 31] {
    for layers in [Some(0), Some(1)] {
      assert_eq!(
        video_warnings(flag(2) | flag(claimed), 0, layers),
        [PROFILE_COMPATIBILITY]
      );
    }
  }
}

#[test]
fn a_video_set_of_a_reserved_number_of_layers_warns() {
  let of = |layers: u8, identifier: u8| {
    let set = Video {
      maximum_layers_minus_one: Some(layers),
      maximum_layer_identifier: Some(identifier),
      ..Video::default()
    };
    let mut findings = Vec::new();
    video_findings(&set, &mut |finding| findings.push(finding));
    findings
  };
  assert_eq!(of(62, 62), []);
  assert_eq!(of(63, 62), [RESERVED_LAYER_COUNT]);
  assert_eq!(of(0, 63), [RESERVED_LAYER_COUNT]);
}
