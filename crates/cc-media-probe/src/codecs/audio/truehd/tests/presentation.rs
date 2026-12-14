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

//! The Dolby TrueHD high-level bitstream description, sections 4.2 and 4.4, and `dolby-truehd-isobmff` sections 2.5
//! and 3.1: the 8-channel presentation's channels by tables 10 and 11, where the two documents agree; the substreams
//! that `substream_info` names; the warnings of reserved values; a constant rate; and the immersive signaling of a
//! 16-channel presentation (the maintainer's choices at plan Phase 4, task 5, part 5b).

use super::super::super::record::{Fields, Mapped};
use super::super::super::tests::{assemble, fixture, read};
use super::super::{Format, TrueHdHeader};
use super::support::{Unit, codes, details, extra, feeds_and_objects, speakers};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;
use crate::model::ImmersiveKind;
use crate::model::Speaker::{
  FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight, TopFrontLeft, TopFrontRight, TopSideLeft,
  TopSideRight,
};
use crate::{Limits, Rational};

/// No finding.
const NONE: [&str; 0] = [];

/// L/R, C, LFE, Ls/Rs and the pair of bit 4.
const WITH_TOP: u16 = 0x1f;

#[test]
fn the_table_of_the_eight_channel_assignment_follows_where_both_documents_agree() {
  let unit = |flags: u16, eight: u8, assignment: u16| {
    let mut unit = Unit::surround(3, 0x7c).assigned(0, eight, assignment);
    unit.flags = flags;
    unit.read().1
  };
  // Table 10 where neither selects table 11, table 11 where both do.
  let front = unit(0, 0, WITH_TOP);
  assert_eq!(
    speakers(&front),
    [
      FrontLeft,
      FrontRight,
      FrontCenter,
      LowFrequency,
      SideLeft,
      SideRight,
      TopFrontLeft,
      TopFrontRight
    ]
  );
  let side = unit(0x0800, 1, WITH_TOP);
  assert_eq!(
    speakers(&side),
    [
      FrontLeft,
      FrontRight,
      FrontCenter,
      LowFrequency,
      SideLeft,
      SideRight,
      TopSideLeft,
      TopSideRight
    ]
  );
  assert!(codes(&front).is_empty() && codes(&side).is_empty());
  // Where only one selects table 11, bit 4 is a pair either way: the count stays and the layout goes.
  for (flags, eight) in [(0x0800, 0), (0, 1)] {
    let mapped = unit(flags, eight, WITH_TOP);
    assert_eq!(mapped.audio.channel_count, Some(8));
    assert_eq!(mapped.audio.channel_layout, None);
    assert_eq!(codes(&mapped), ["truehd.channel_assignment_table"]);
    // Bits 0 to 3 mean the same in both tables, and bit 11 of `flags` is set only for more than six channels, which
    // its own test covers.
    let shared = unit(0, eight, 0xf);
    assert_eq!(shared.audio.channel_count, Some(6));
    assert_eq!(codes(&shared), NONE);
    // Bit 6, Lb/Rb in table 10, is reserved in table 11: neither the count nor the layout stays.
    let back = unit(flags, eight, 0x4f);
    assert_eq!(back.audio.channel_count, None);
    assert_eq!(codes(&back), ["truehd.channel_assignment_table"]);
  }
  // Table 11 without bit 4 gives the channels that both tables share.
  let plain = unit(0, 1, 0xf);
  assert_eq!(
    speakers(&plain),
    [FrontLeft, FrontRight, FrontCenter, LowFrequency, SideLeft, SideRight]
  );
  let reserved = unit(0x0800, 1, 0x4f);
  assert_eq!(reserved.audio.channel_count, None);
  assert_eq!(codes(&reserved), ["truehd.channel_assignment"]);
  let crowded = unit(0, 0, 0x1fff);
  assert_eq!(crowded.audio.channel_count, None);
  assert_eq!(codes(&crowded), ["truehd.channel_count"]);
  let silent = unit(0, 0, 0);
  assert_eq!(silent.audio.channel_count, None);
  assert_eq!(codes(&silent), ["audio.channel_count_zero"]);
}

#[test]
fn the_specific_box_without_flags_gives_no_layout_for_bit_four() {
  let mut bytes = fixture("truehd/specific-box");
  bytes[3] = 0x1f;
  let mapped = read::<TrueHdHeader>(Format::ConfigurationBox, &bytes).1;
  assert_eq!(mapped.audio.channel_count, Some(8));
  assert_eq!(mapped.audio.channel_layout, None);
  assert_eq!(codes(&mapped), ["truehd.channel_assignment_table"]);
  // `8ch_multichannel_type` 1 reads it by table 11 in `dolby-truehd-isobmff`, which the bitstream description's flags
  // may not, so the layout stays withheld.
  bytes[0] |= 0x04;
  let typed = read::<TrueHdHeader>(Format::ConfigurationBox, &bytes).1;
  assert_eq!(typed.audio.channel_layout, None);
  assert_eq!(codes(&typed), ["truehd.channel_assignment_table"]);
  // The box has no `flags`, so its `format_info` settles the table, and a box cut after it keeps the warning.
  let (ending, cut) = read::<TrueHdHeader>(Format::ConfigurationBox, &bytes[..6]);
  assert!(matches!(ending, Assembled::Ended { .. }), "{ending:?}");
  assert_eq!(codes(&cut), ["truehd.channel_assignment_table"]);
}

#[test]
fn bit_eleven_of_flags_needs_more_than_six_channels() {
  // Table 12: bit 11 of `flags` may be set only where the 8-channel presentation has more than six channels. Set for
  // fewer, it warns and withholds the layout, while the count, the same in either table, stays.
  let unit = |flags: u16, eight: u8, assignment: u16| {
    let mut unit = Unit::surround(3, 0x7c).assigned(0, eight, assignment);
    unit.flags = flags;
    unit.read().1
  };
  for assignment in [0x17, 0x0f] {
    let mapped = unit(0x0800, 1, assignment);
    assert_eq!(mapped.audio.channel_count, Some(6), "{assignment:#x}");
    assert_eq!(mapped.audio.channel_layout, None, "{assignment:#x}");
    assert_eq!(codes(&mapped), ["truehd.flags"], "{assignment:#x}");
  }
  // Seven channels, of L/R, C, Ls/Rs and Tsl/Tsr.
  let seven = unit(0x0800, 1, 0x1b);
  assert_eq!(
    speakers(&seven),
    [
      FrontLeft,
      FrontRight,
      FrontCenter,
      SideLeft,
      SideRight,
      TopSideLeft,
      TopSideRight
    ]
  );
  assert_eq!(codes(&seven), NONE);
  // Where the two documents' tables differ too, each warns.
  let both = unit(0x0800, 0, 0x17);
  assert_eq!(both.audio.channel_count, Some(6));
  assert_eq!(codes(&both), ["truehd.channel_assignment_table", "truehd.flags"]);
  // `dmlp` has no `flags`, and `dolby-truehd-isobmff` restricts no `8ch_multichannel_type` so.
  let mut bytes = fixture("truehd/specific-box");
  bytes[0] |= 0x04;
  bytes[3] = 0x17;
  let typed = read::<TrueHdHeader>(Format::ConfigurationBox, &bytes).1;
  assert_eq!(typed.audio.channel_count, Some(6));
  assert_eq!(codes(&typed), ["truehd.channel_assignment_table"]);
}

#[test]
fn copied_presentations_have_channels_that_the_copied_presentation_can_have() {
  let copied = ["truehd.copied_presentation"];
  let read = |unit: Unit| -> Mapped { unit.read().1 };
  // A copy of the 2-channel presentation has one channel or two (section 4.2.9), the same in every copy of it.
  let two = |six: u8, eight: u16| read(Unit::stereo().with_six(six).assigned(0, 0, eight));
  for (six, eight, count) in [(0x1, 0x1, 2), (0x2, 0x2, 1)] {
    let mapped = two(six, eight);
    assert_eq!(mapped.audio.channel_count, Some(count));
    assert_eq!(codes(&mapped), NONE);
  }
  for (six, eight) in [(0x1, WITH_TOP), (0x2, 0x1), (0xf, 0x1)] {
    let mapped = two(six, eight);
    assert_eq!(mapped.audio.channel_count, None, "{six} {eight}");
    assert_eq!(codes(&mapped), copied, "{six} {eight}");
  }
  // A copy of the 6-channel presentation carried in substreams 0 and 1 has its channels, at most six (table 7, note 2).
  let six = |six: u8, eight: u16| read(Unit::surround(2, 0x3c).with_six(six).assigned(0, 0, eight));
  let mapped = six(0xf, 0xf);
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(codes(&mapped), NONE);
  for (six_assignment, eight) in [(0xf, 0x4f), (0x7, 0xf), (0x1f, WITH_TOP)] {
    let mapped = six(six_assignment, eight);
    assert_eq!(mapped.audio.channel_count, None, "{six_assignment} {eight}");
    assert_eq!(codes(&mapped), copied, "{six_assignment} {eight}");
  }
  // A 6-channel copy of more than two channels warns, and an 8-channel presentation carried apart keeps its channels.
  let apart = read(Unit::surround(3, 0x74).with_six(0xf));
  assert_eq!(apart.audio.channel_count, Some(8));
  assert_eq!(codes(&apart), copied);
}

#[test]
fn substream_information_must_name_substreams_of_the_stream() {
  let warned = |unit: Unit| {
    let mapped = unit.read().1;
    (mapped.audio.channel_count, codes(&mapped))
  };
  let information = ["truehd.substream_information"];
  // The codes 00 and 000 are illegal (tables 14 and 15).
  for code in [0x10, 0x04] {
    let mut unit = Unit::stereo();
    unit.information = code;
    assert_eq!(warned(unit), (None, information.to_vec()));
  }
  // A copy of the 6-channel presentation carried in substream 1, where the 6-channel one copies the 2-channel one.
  let mut copy = Unit::stereo();
  copy.information = 0x24;
  assert_eq!(warned(copy), (None, information.to_vec()));
  // The 8-channel presentation in substream 2 of a stream of two.
  assert_eq!(warned(Unit::surround(2, 0x7c)), (None, information.to_vec()));
  assert_eq!(warned(Unit::surround(3, 0x7c)), (Some(8), Vec::new()));
  // Beyond three substreams, table 16 allows 0x7c beside `extended_substream_info` 0 and not beside 1.
  assert_eq!(warned(Unit::surround(4, 0x7c)), (Some(8), Vec::new()));
  let mut extended = Unit::surround(4, 0x7c);
  extended.substreams = 0x41;
  assert_eq!(warned(extended), (None, information.to_vec()));
  // A 16-channel presentation needs substream 3; the other presentations keep their channels.
  let unit = Unit::surround(3, 0xfc).with_extra(&feeds_and_objects(5, 1, 0x3f));
  let mapped = unit.read().1;
  assert_eq!(mapped.audio.channel_count, Some(8));
  assert_eq!(mapped.audio.immersive, None);
  assert_eq!(codes(&mapped), information);
}

#[test]
fn reserved_values_warn_and_withhold_what_they_give() {
  let mut low = Unit::stereo();
  low.information = 0x15;
  let mapped = low.read().1;
  assert_eq!(codes(&mapped), ["truehd.reserved"]);
  assert_eq!(mapped.audio.channel_count, Some(2));
  let mut rate = Unit::stereo();
  rate.format[0] = 0x30;
  let mapped = rate.read().1;
  assert_eq!(codes(&mapped), ["truehd.sample_rate_code"]);
  assert_eq!(mapped.audio.sample_rate, None);
  assert_eq!(mapped.audio.bit_rate, None);
  let typed = Unit::stereo().assigned(1, 0, 1).read().1;
  assert_eq!(codes(&typed), ["truehd.multichannel_type"]);
  // The marker before `16ch_channel_assignment` is set to 1, and bit 4 of `16ch_channel_count` to 0.
  let marker = Unit::surround(4, 0xfc)
    .with_extra(&feeds_and_objects(5, 0, 0x3f))
    .read()
    .1;
  assert_eq!(codes(&marker), ["truehd.reserved"]);
  let count = Unit::surround(4, 0xfc)
    .with_extra(&extra(&[(5, 0), (6, 0), (5, 0x1f), (1, 1), (1, 0)]))
    .read()
    .1;
  assert_eq!(codes(&count), ["truehd.reserved"]);
}

#[test]
fn a_constant_rate_at_44_1_kilohertz_is_rounded_down_to_whole_bits() {
  let mut unit = Unit::stereo();
  unit.format[0] = 0x80;
  unit.rate = 1023;
  let mapped = unit.read().1;
  assert_eq!(mapped.audio.sample_rate, Rational::new(44_100, 1));
  // 1023 × 44,100 / 16 = 2,819,643.75.
  assert_eq!(mapped.audio.bit_rate, Some(2_819_643));
}

#[test]
fn the_sixteen_channel_meaning_gives_the_immersive_signaling() {
  let kinds = |meaning: &[u8]| {
    let mapped = Unit::surround(4, 0xfc).with_extra(meaning).read().1;
    (
      mapped
        .audio
        .immersive
        .as_ref()
        .map_or_else(Vec::new, |immersive| immersive.kinds().to_vec()),
      codes(&mapped),
    )
  };
  // Dynamic objects alone, with an LFE channel or without.
  let only = extra(&[(5, 0), (6, 0), (5, 3), (1, 1), (1, 1)]);
  assert_eq!(kinds(&only), (vec![ImmersiveKind::Objects], Vec::new()));
  // An intermediate spatial format, BH7.3.0.0.
  let format = extra(&[(5, 0), (6, 0), (5, 9), (1, 0), (4, 2), (3, 2)]);
  assert_eq!(
    kinds(&format),
    (vec![ImmersiveKind::IntermediateSpatialFormat], Vec::new())
  );
  // Loudspeaker feeds alone without a top pair, eight of L/R, C, LFE, Ls/Rs and Lb/Rb, or only an LFE channel, are not
  // immersive.
  let flat = extra(&[(5, 0), (6, 0), (5, 7), (1, 0), (4, 1), (3, 0), (1, 1), (10, 0x1f)]);
  assert_eq!(kinds(&flat), (Vec::new(), Vec::new()));
  let lfe = extra(&[(5, 0), (6, 0), (5, 10), (1, 0), (4, 3), (1, 0), (1, 0), (1, 1), (3, 2)]);
  assert_eq!(
    kinds(&lfe),
    (vec![ImmersiveKind::IntermediateSpatialFormat], Vec::new())
  );
  // A reserved content description, and a 16-channel presentation whose meaning is missing.
  assert_eq!(
    kinds(&feeds_and_objects(4, 1, 0x3f)),
    (Vec::new(), vec!["truehd.sixteen_channel_meaning"])
  );
  let (ending, mapped) = Unit::surround(4, 0xfc).read();
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["truehd.sixteen_channel_meaning"]);
  // A reserved intermediate spatial format, BH7.3.0.0's place taken by 101.
  let reserved = extra(&[(5, 0), (6, 0), (5, 9), (1, 0), (4, 2), (3, 5)]);
  assert_eq!(kinds(&reserved), (Vec::new(), vec!["truehd.sixteen_channel_meaning"]));
  // An extra channel meaning without a 16-channel presentation is reserved.
  let plain = Unit::surround(4, 0x7c)
    .with_extra(&feeds_and_objects(5, 1, 0x3f))
    .read()
    .1;
  assert_eq!(plain.audio.immersive, None);
  assert_eq!(codes(&plain), NONE);
}

#[test]
fn the_parts_of_the_sixteen_channel_presentation_add_up_to_its_channel_count() {
  // Section 4.4.6: the loudspeaker feeds, the intermediate spatial format's channels and the dynamic objects are the
  // channels that `16ch_channel_count` states. Where they are not, the details keep the fields and the signaling goes.
  let immersive = |meaning: &[u8]| {
    let mapped = Unit::surround(4, 0xfc).with_extra(meaning).read().1;
    let kinds = mapped
      .audio
      .immersive
      .as_ref()
      .map_or_else(Vec::new, |immersive| immersive.kinds().to_vec());
    (kinds, codes(&mapped))
  };
  let counted = |count: u32| {
    extra(&[
      (5, 31),
      (6, 0),
      (5, count),
      (1, 0),
      (4, 5),
      (3, 0),
      (1, 1),
      (10, 0x3f),
      (5, 5),
    ])
  };
  let height_and_objects = vec![ImmersiveKind::HeightChannels, ImmersiveKind::Objects];
  assert_eq!(immersive(&counted(15)), (height_and_objects, Vec::new()));
  for count in [0, 14] {
    let (kinds, warned) = immersive(&counted(count));
    assert_eq!(kinds, [] as [ImmersiveKind; 0], "{count}");
    assert_eq!(warned, ["truehd.sixteen_channel_count"], "{count}");
  }
  let mapped = Unit::surround(4, 0xfc).with_extra(&counted(0)).read().1;
  let fields = details(&mapped);
  assert_eq!(fields.sixteen_channel_count_minus_one(), Some(0));
  assert_eq!(fields.sixteen_channel_assignment(), Some(0x3f));
  // An LFE channel and BH7.5.3.0 are 16 channels; with five objects they are 21, which the reserved bit 4 of the count
  // states but no 16-channel presentation can have.
  let lfe_and_format = extra(&[(5, 0), (6, 0), (5, 15), (1, 0), (4, 3), (1, 0), (1, 0), (1, 1), (3, 4)]);
  assert_eq!(
    immersive(&lfe_and_format),
    (vec![ImmersiveKind::IntermediateSpatialFormat], Vec::new())
  );
  let crowded = extra(&[
    (5, 0),
    (6, 0),
    (5, 20),
    (1, 0),
    (4, 7),
    (1, 0),
    (1, 0),
    (1, 1),
    (3, 4),
    (5, 4),
  ]);
  assert_eq!(immersive(&crowded), (Vec::new(), vec!["truehd.reserved"]));
  // Objects alone are all the channels but the LFE channel, so a presentation of only the LFE channel shows none.
  let lone = extra(&[(5, 0), (6, 0), (5, 0), (1, 1), (1, 1)]);
  assert_eq!(immersive(&lone), (Vec::new(), Vec::new()));
}

#[test]
fn loudspeaker_feeds_besides_an_lfe_channel_are_assigned() {
  // Section 4.4.7: `lfe_only` 0 states loudspeaker feeds other than an LFE channel, which `16ch_channel_assignment`
  // then assigns (section 4.4.8). An assignment of none, or of LFE channels alone, warns and gives no signaling where
  // the parts add up, and beside the warning of a count that they do not.
  let immersive = |assignment: u32, count: u32| {
    let meaning = extra(&[
      (5, 31),
      (6, 0),
      (5, count),
      (1, 0),
      (4, 5),
      (3, 0),
      (1, 1),
      (10, assignment),
      (5, 5),
    ]);
    let mapped = Unit::surround(4, 0xfc).with_extra(&meaning).read().1;
    let kinds = mapped
      .audio
      .immersive
      .as_ref()
      .map_or_else(Vec::new, |immersive| immersive.kinds().to_vec());
    (kinds, codes(&mapped))
  };
  for (assignment, count) in [(0, 5), (0x004, 6), (0x200, 6), (0x204, 7)] {
    assert_eq!(
      immersive(assignment, count),
      (Vec::new(), vec!["truehd.sixteen_channel_assignment"]),
      "{assignment:#x}"
    );
  }
  // A center channel beside six objects.
  assert_eq!(immersive(0x002, 6), (vec![ImmersiveKind::Objects], Vec::new()));
  assert_eq!(
    immersive(0, 9),
    (
      Vec::new(),
      vec!["truehd.sixteen_channel_assignment", "truehd.sixteen_channel_count"]
    )
  );
}

#[test]
fn a_reserved_format_after_an_assignment_of_none_keeps_its_warning() {
  // The third review of part 5b: once read, the assignment of none warns whatever the later fields show, a reserved
  // `16ch_intermediate_spatial_format` among them, at every work allowance.
  let meaning = extra(&[
    (5, 31),
    (6, 0),
    (5, 15),
    (1, 0),
    (4, 7),
    (3, 0),
    (1, 1),
    (10, 0),
    (3, 0),
    (5, 5),
  ]);
  let unit = Unit::surround(4, 0xfc).with_extra(&meaning);
  let assignment = "truehd.sixteen_channel_assignment";
  assert_eq!(codes(&unit.read().1), [assignment, "truehd.sixteen_channel_meaning"]);
  let bytes = unit.bytes();
  let mut warned = false;
  for work in 0..=u64::try_from(bytes.len()).unwrap() {
    let limits = Limits::new().with_work_units(work);
    let (ending, header) = assemble::<TrueHdHeader>(Format::AccessUnits, Framing::Packet, &bytes, &[&bytes], &limits);
    let mapped = header.mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0);
    let warns = codes(&mapped.unwrap()).contains(&assignment);
    assert!(warns || !warned, "{work}");
    warned = warns;
  }
  assert!(warned);
}

#[test]
fn a_missing_sixteen_channel_meaning_stays_established_after_a_later_error() {
  // `extra_channel_meaning_present` of 0 shows the absence, before the check nibble shows the unit malformed (plan
  // section 7.4).
  let unit = Unit::surround(4, 0xfc);
  let mut bytes = unit.bytes();
  bytes[0] ^= 0x10;
  let (ending, mapped) = read::<TrueHdHeader>(Format::AccessUnits, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["truehd.sixteen_channel_meaning"]);
  // A stream that ends after that bit, the last of byte 30, keeps the warning, and one that ends before it has not shown
  // the absence.
  let whole = unit.bytes();
  for (end, warned) in [(29, false), (30, true)] {
    let cut = &whole[..end];
    let limits = Limits::new();
    let (ending, header) = assemble::<TrueHdHeader>(Format::AccessUnits, Framing::Stream, cut, &[cut], &limits);
    assert_eq!(ending, Assembled::Malformed, "{end}");
    let mapped = header.mapped(&ending, cut, &mut Budget::new(&limits), 0).unwrap();
    let expected: &[&str] = if warned {
      &["truehd.sixteen_channel_meaning"]
    } else {
      &[]
    };
    assert_eq!(codes(&mapped), expected, "{end}");
  }
}
