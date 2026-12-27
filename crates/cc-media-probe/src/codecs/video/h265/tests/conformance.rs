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
//! The profile, the tier and the level: what the specification forbids of a set or of a record gives none, and the
//! record's values stand beside the set's only where section A.4.1 allows them.

use std::ops::RangeInclusive;

use super::super::constants::LEVELS;
use super::super::names::profile_name;
use super::super::normalized::set_fields;
use super::super::sequence::Sequence;
use super::support::{MAIN_TEN, PROGRESSIVE, RECORD, Shape, bare_sequence, codes, details, packet, record, unit};
use crate::codecs::reading::Mapped;
use crate::codecs::{Assembled, CodecFinding, DeclaredField};

/// The second byte of a record of the Main tier and the profile Main 10, and that of one of the High tier.
const TIERS: [u8; 2] = [0x02, 0x22];

/// The mapping of a record whose second byte is `stated`, its tier and its profile, with that profile's compatibility
/// flag, and whose level is `level`, of one set of `shape`, with `general_tier_flag` `high`.
fn mapped(shape: Shape, high: bool, (stated, level): (u8, u8)) -> Mapped {
  let mut set = bare_sequence(shape).trailed();
  // general_tier_flag, after general_profile_space
  set[1] |= u8::from(high) << 5;
  let mut bytes = record(&[(33, &[unit(33, &set)])], &[]);
  (bytes[1], bytes[12]) = (stated, level);
  bytes[2..6].copy_from_slice(&flag(u32::from(stated & 31)).to_be_bytes());
  let (ending, mapped) = packet(RECORD, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  mapped
}

/// `general_profile_compatibility_flag` of `profile` among the 32.
pub(super) fn flag(profile: u32) -> u32 {
  0x8000_0000_u32.checked_shr(profile).unwrap()
}

/// The names of the level and of the tier of `mapped`, each with whether the record declares it.
fn level_and_tier(mapped: &Mapped) -> [Option<(&str, bool)>; 2] {
  let video = &mapped.video;
  let level = video.level.as_ref().and_then(|level| level.name());
  let tier = video.tier.as_ref().and_then(|tier| tier.name());
  [
    level.map(|name| (name, video.declared.contains(DeclaredField::Level))),
    tier.map(|name| (name, video.declared.contains(DeclaredField::Tier))),
  ]
}

#[test]
fn the_high_tier_starts_at_level_4_and_level_8_5_has_no_tier() {
  for &(code, name) in &LEVELS {
    let shape = Shape {
      level: code.into(),
      ..MAIN_TEN
    };
    for (high, tier) in [(false, "Main"), (true, "High")] {
      // The record states the same tier and level, so that it declares neither where the set gives none.
      let mapped = mapped(shape, high, (TIERS[usize::from(high)], code));
      let allowed = if high { code >= 120 } else { code != 255 };
      // At level 8.5 the flag of 1 is the one allowed, which decoders ignore: the review's case.
      let expected = [Some((name, false)), (allowed && code != 255).then_some((tier, false))];
      assert_eq!(level_and_tier(&mapped), expected, "{name} {tier}");
      let warnings: &[&str] = if allowed {
        &[]
      } else {
        &["h265.tier", "h265_configuration.tier"]
      };
      assert_eq!(codes(&mapped), warnings, "{name} {tier}");
      // The details keep the flag as stored.
      let kept = details(&mapped);
      assert_eq!(kept.sequence_parameter_sets()[0].tier_flag(), Some(high));
      assert_eq!(kept.configuration_record().unwrap().tier_flag(), Some(high));
    }
  }
}

#[test]
fn a_record_declares_no_tier_or_level_that_the_set_rules_out() {
  let at = |level: u64| Shape { level, ..MAIN_TEN };
  let [main, high] = TIERS;
  // The set's level, whether it states the High tier, what the record states, and the level and the tier that stand.
  let cases = [
    // The review's cases: High at level 3.1, and Main at level 8.5
    (93, true, (high, 153), [Some(("3.1", false)), None], "h265.tier"),
    (
      93,
      true,
      (main, 153),
      [Some(("3.1", false)), Some(("Main", true))],
      "h265.tier",
    ),
    (255, false, (main, 153), [Some(("8.5", false)), None], "h265.tier"),
    (255, false, (high, 153), [Some(("8.5", false)), None], "h265.tier"),
    // A set whose level is none, in a tier that the record's level lacks, or has
    (100, true, (main, 93), [None, Some(("High", false))], "h265.level"),
    (
      100,
      true,
      (main, 153),
      [Some(("5.1", true)), Some(("High", false))],
      "h265.level",
    ),
    (100, false, (high, 255), [None, Some(("Main", false))], "h265.level"),
    (100, true, (high, 255), [None, Some(("High", false))], "h265.level"),
  ];
  for (level, tier, stated, expected, code) in cases {
    let mapped = mapped(at(level), tier, stated);
    assert_eq!(level_and_tier(&mapped), expected, "{level} {tier} {stated:?}");
    assert_eq!(codes(&mapped), [code], "{level} {tier} {stated:?}");
  }
  // A set of level 8.5 whose flag is 1, as it should be: no record gives it a tier, whichever it states.
  for stated in [(main, 153), (high, 153), (high, 255)] {
    let mapped = mapped(at(255), true, stated);
    assert_eq!(level_and_tier(&mapped), [Some(("8.5", false)), None], "{stated:?}");
    assert_eq!(codes(&mapped), [""; 0], "{stated:?}");
  }
}

#[test]
fn a_profile_that_annex_a_reserves_gives_none() {
  // Identifiers of no profile, those of the multilayer annexes, and combinations of flags that Tables A.2, A.3, A.5 and
  // A.7 reserve
  let reserved = [0, 6, 7, 8, 10, 12, 13, 14, 31].map(|profile| (profile, 0));
  let combinations = [4, 5, 9, 11].map(|profile| (profile, 0b1 << 35));
  for (profile, constraints) in reserved.into_iter().chain(combinations) {
    let shape = Shape {
      constraints,
      profile,
      ..MAIN_TEN
    };
    let read = mapped(shape, false, (TIERS[0], 153));
    let named = read.video.profile.as_ref().and_then(|profile| profile.name());
    assert_eq!(named, Some("Main 10"), "{profile}");
    assert!(read.video.declared.contains(DeclaredField::Profile));
    // The flag of an identifier that no annex specifies is set beside it.
    let warnings: &[&str] = if matches!(profile, 0 | 31) {
      &["h265.profile", "h265.profile_compatibility"]
    } else {
      &["h265.profile"]
    };
    assert_eq!(codes(&read), warnings, "{profile}");
    let kept = &details(&read).sequence_parameter_sets()[0];
    assert_eq!(kept.profile_indication().map(u32::from), Some(profile));
    // The tier and the level do not depend on the profile.
    assert_eq!(
      level_and_tier(&read),
      [Some(("5.1", false)), Some(("Main", false))],
      "{profile}"
    );
  }
  // A record of a reserved profile declares none, beside a set of one and beside a set of Main 10.
  let shape = Shape {
    profile: 31,
    ..MAIN_TEN
  };
  let both = mapped(shape, false, (31, 153));
  assert!(both.video.profile.is_none());
  assert_eq!(
    codes(&both),
    [
      "h265.profile",
      "h265.profile_compatibility",
      "h265_configuration.profile",
      "h265_configuration.profile_compatibility"
    ]
  );
  let one = mapped(MAIN_TEN, false, (31, 153));
  assert!(one.video.profile.is_some() && !one.video.declared.contains(DeclaredField::Profile));
  assert_eq!(
    codes(&one),
    ["h265_configuration.profile", "h265_configuration.profile_compatibility"]
  );
}

#[test]
fn compatibility_flags_that_contradict_the_profile_warn_and_leave_it() {
  // The case of the review of revision 249 first, Main 10 beside flags that are all clear; Main 10's flag beside Main's
  // and beside those of every identifier whose constraint flags the syntax does not state there; beside those of the
  // others, of which the set's constraint flags indicate no profile, those of the reviews of revisions 252 and 253
  // first; and beside that of 0, of 15 and of 31, which no annex specifies.
  let specified = [1, 2, 3, 12, 13, 14]
    .map(flag)
    .into_iter()
    .fold(0, |flags, flag| flags | flag);
  let cases = [
    (0, false),
    (flag(1), false),
    (specified & !flag(2), false),
    (flag(2), true),
    (flag(1) | flag(2), true),
    (specified, true),
    (0x2800_0000, false),
    (0x2200_0000, false),
    (flag(2) | flag(7), false),
    (flag(2) | flag(8), false),
    (flag(2) | flag(5), false),
    (flag(2) | flag(9), false),
    (flag(2) | flag(10), false),
    (flag(2) | flag(11), false),
    (flag(2) | flag(0), false),
    (flag(2) | flag(15), false),
    (flag(2) | flag(31), false),
    (u32::MAX, false),
  ];
  for (flags, allowed) in cases {
    let stated = flags.to_be_bytes();
    // The set's flags follow its second byte, and so do the record's.
    let mut set = bare_sequence(MAIN_TEN).trailed();
    let mut bytes = record(&[(33, &[unit(33, &set)])], &[]);
    bytes[2..6].copy_from_slice(&stated);
    let by_record = packet(RECORD, &bytes).1;
    set[2..6].copy_from_slice(&stated);
    let by_set = packet(RECORD, &record(&[(33, &[unit(33, &set)])], &[])).1;
    for (mapped, code) in [
      (by_set, "h265.profile_compatibility"),
      (by_record, "h265_configuration.profile_compatibility"),
    ] {
      let warnings: &[&str] = if allowed { &[] } else { &[code] };
      assert_eq!(codes(&mapped), warnings, "{flags:#x}");
      let profile = mapped.video.profile.as_ref().and_then(|profile| profile.name());
      assert_eq!(profile, Some("Main 10"), "{flags:#x}");
      assert!(!mapped.video.declared.contains(DeclaredField::Profile));
    }
  }
}

/// The constraint bits that the syntax reserves beside the compatibility `flags`, read from the table of section 7.3.3.
fn reserved_bits(flags: u32) -> u64 {
  let any = |profiles: &[u32]| profiles.iter().any(|&profile| flags & flag(profile) != 0);
  let run = |places: RangeInclusive<u32>| places.fold(0_u64, |bits, place| bits | 1 << place);
  let after = if any(&[4, 5, 6, 7, 8, 9, 10, 11]) {
    if any(&[5, 9, 10, 11]) { run(1..=33) } else { run(1..=34) }
  } else if any(&[2]) {
    run(37..=43) | run(1..=35)
  } else {
    run(1..=43)
  };
  after | u64::from(!any(&[1, 2, 3, 4, 5, 9, 11]))
}

#[test]
fn a_constraint_bit_that_the_profile_reserves_warns_and_leaves_the_profile() {
  // Each profile alone, and Main beside the flags that change which bits its syntax reserves
  let alone = (1..=11).map(|profile| (profile, flag(profile)));
  let beside = [2, 4, 5, 9, 11].map(|other| (1, flag(1) | flag(other)));
  for (profile, flags) in alone.chain(beside) {
    for place in 0..48 {
      let set = Sequence {
        profile_space: Some(0),
        profile_indication: Some(u8::try_from(profile).unwrap()),
        profile_compatibility_flags: Some(flags),
        constraint_indicator_flags: Some(1 << place),
        ..Sequence::default()
      };
      let mut warnings: Vec<&str> = Vec::new();
      let fields = set_fields(&set, &mut |finding| warnings.push(finding.description().1));
      let reserved = reserved_bits(flags) & (1 << place) != 0;
      let found = warnings.contains(&"h265.reserved_constraint_bits");
      assert_eq!(found, reserved, "{profile} {flags:#x} {place}");
      let named = profile_name(u8::try_from(profile).unwrap(), 1 << place);
      assert_eq!(
        fields.profile.and_then(|(_, name)| name),
        named,
        "{profile} {flags:#x} {place}"
      );
    }
  }
  // The review's case, a bit of general_reserved_zero_35bits of a Main 10 set, and the same in the record
  let constraints = PROGRESSIVE | 1 << 1;
  let by_set = mapped(
    Shape {
      constraints,
      ..MAIN_TEN
    },
    false,
    (TIERS[0], 153),
  );
  let mut bytes = record(&[(33, &[unit(33, &bare_sequence(MAIN_TEN).trailed())])], &[]);
  bytes[11] = 2;
  let by_record = packet(RECORD, &bytes).1;
  for (mapped, code) in [
    (by_set, "h265.reserved_constraint_bits"),
    (by_record, "h265_configuration.reserved_constraint_bits"),
  ] {
    assert_eq!(codes(&mapped), [code]);
    let profile = mapped.video.profile.as_ref().and_then(|profile| profile.name());
    assert_eq!(profile, Some("Main 10"));
    assert!(!mapped.video.declared.contains(DeclaredField::Profile));
  }
}

#[test]
fn a_set_cut_before_its_flags_warns_of_a_reserved_identifier_alone() {
  for (profile, warned) in [(31, true), (4, false), (2, false)] {
    let cut = Sequence {
      profile_space: Some(0),
      tier_flag: Some(true),
      profile_indication: Some(profile),
      ..Sequence::default()
    };
    let mut findings: Vec<CodecFinding> = Vec::new();
    let fields = set_fields(&cut, &mut |finding| findings.push(finding));
    assert_eq!((fields.profile, fields.high_tier), (None, Some(true)), "{profile}");
    assert_eq!(!findings.is_empty(), warned, "{profile}");
  }
}
