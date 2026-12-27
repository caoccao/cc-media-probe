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

//! The video parameter set: its timing, the parts that are not read, its bounds and its warnings.

use super::super::constants::{EXTERNAL_BASE_LAYER, TEMPORAL_NESTING};
use super::super::normalized::{set_fields, video_findings};
use super::super::sequence::Sequence;
use super::super::video::{Video, fewest, video};
use super::support::{
  MAIN_TEN, PROGRESSIVE, Payload, RECORD, bare_sequence, coded, codes, details, packet, plain_tools, profile, record,
  unit, video_set,
};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
use crate::codecs::{Assembled, CodecFinding};

/// The fields read of a video parameter set's payload `bytes`, which end as `ending` says, and how the reading ended.
fn video_of(bytes: &[u8], ending: Ending) -> (Video, Result<(), Halt>) {
  let mut fields = Video::default();
  let result = video(&mut Rbsp::new(bytes, ending), &mut fields);
  (fields, result)
}

/// A set with the timing of 60000/1001 ticks a second, one picture each two ticks, and `decoders` HRD structures.
fn timed(decoders: u32) -> Payload {
  let mut set = video_set();
  set
    .flag(true)
    .bits(32, 1001)
    .bits(32, 60_000)
    .flag(true)
    .unsigned(1)
    .unsigned(decoders);
  set
}

#[test]
fn a_set_is_read_through_its_timing() {
  let mut plain = timed(0);
  plain.flag(false);
  let (fields, result) = video_of(&coded(&plain), Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(
    (fields.number_of_units_in_tick, fields.time_scale),
    (Some(1001), Some(60_000))
  );
  assert_eq!(
    fields.number_of_ticks_picture_order_count_difference_one_minus_one,
    Some(1)
  );
  assert_eq!(
    (
      fields.number_of_hypothetical_reference_decoder_parameters,
      fields.extension_flag
    ),
    (Some(0), Some(false))
  );
  // HRD structures, and an extension, are not read, whatever they hold.
  let mut decoders = timed(1);
  decoders.bits(9, 0x155);
  let (fields, result) = video_of(&coded(&decoders), Ending::Whole);
  assert_eq!((result, fields.extension_flag), (Ok(()), None));
  let mut extended = timed(0);
  extended.flag(true).bits(9, 0x155);
  assert_eq!(video_of(&coded(&extended), Ending::Whole).1, Ok(()));
  // Bits after a set without either are none of its syntax.
  let mut longer = timed(0);
  longer.flag(false).bits(3, 1);
  assert_eq!(video_of(&coded(&longer), Ending::Whole).1, Err(Halt::Malformed));
}

#[test]
fn reference_decoders_take_the_bits_of_their_syntax_at_its_fewest() {
  // hrd_layer_set_idx 0 and no buffers, then a sub-layer of a fixed rate; a later structure takes the common fields of
  // the one before it.
  let layer = |set: &mut Payload| {
    set.flag(true).unsigned(0).unsigned(0);
  };
  let mut one = timed(1);
  one.unsigned(0).flag(false).flag(false);
  layer(&mut one);
  let mut two = timed(2);
  two.unsigned(0).flag(false).flag(false);
  layer(&mut two);
  two.unsigned(0).flag(false);
  layer(&mut two);
  for (count, bits, mut whole) in [(1, 7_u32, one), (2, 12, two)] {
    // vps_extension_flag
    whole.flag(false);
    let written = timed(count);
    assert_eq!(video_of(&coded(&whole), Ending::Whole).1, Ok(()));
    for length in 0..=bits {
      let mut set = written.clone();
      set.bits(length, 0);
      let (fields, result) = video_of(&coded(&set), Ending::Whole);
      let expected = if length == bits { Ok(()) } else { Err(Halt::Malformed) };
      assert_eq!(result, expected, "{count} {length}");
      assert_eq!(fields.number_of_hypothetical_reference_decoder_parameters, Some(count));
    }
  }
  // Each sub-layer takes its own, and more structures than any set holds take more bits than any set has.
  let of = |decoders: u32, sub_layers: u8| {
    fewest(&Video {
      maximum_sub_layers_minus_one: Some(sub_layers),
      timing_information_present_flag: Some(true),
      number_of_hypothetical_reference_decoder_parameters: Some(decoders),
      extension_flag: None,
      ..Video::default()
    })
  };
  assert_eq!((of(2, 1) - of(1, 1), of(3, 6) - of(2, 6)), (1 + 1 + 6, 1 + 1 + 21));
  assert!(of(u32::MAX - 1, 6) > 1 << 32);
}

#[test]
fn a_set_whose_last_fields_are_not_read_ends_as_a_unit_does() {
  let mut decoders = timed(1);
  decoders.bits(9, 0x155);
  let mut extended = timed(0);
  extended.flag(true).bits(9, 0x155);
  for set in [coded(&decoders), coded(&extended)] {
    assert_eq!(video_of(&set, Ending::Whole).1, Ok(()));
    for after in [&[0][..], &[0, 0, 1]] {
      let longer = [&set, after].concat();
      assert_eq!(video_of(&longer, Ending::Whole).1, Err(Halt::Malformed), "{after:?}");
    }
  }
}

#[test]
fn every_cut_keeps_the_fields_before_it() {
  let mut set = timed(0);
  set.flag(false);
  let whole = coded(&set);
  let mut read = 0;
  for length in 0..whole.len() {
    let (fields, result) = video_of(&whole[..length], Ending::Cut);
    assert_eq!(result, Err(Halt::Ended), "{length}");
    let present = [
      fields.video_parameter_set_identifier.is_some(),
      fields.reserved_ones.is_some(),
      fields.level_indication.is_some(),
      fields.time_scale.is_some(),
    ];
    let count = present.iter().filter(|present| **present).count();
    assert!(
      count >= read && present.iter().skip(count).all(|present| !present),
      "{length}"
    );
    read = count;
    // The same bytes as a whole unit have too few bits for the set.
    assert_eq!(
      video_of(&whole[..length], Ending::Whole).1,
      Err(Halt::Malformed),
      "{length}"
    );
  }
  assert_eq!(read, 4);
}

#[test]
fn a_set_beyond_seven_sub_layers_is_malformed_there() {
  let mut set = Payload::default();
  set.bits(4, 0).flag(true).flag(true).bits(6, 0).bits(3, 7);
  for _ in 0..40 {
    set.bits(8, 0xff);
  }
  let (fields, result) = video_of(&coded(&set), Ending::Whole);
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(
    (
      fields.maximum_sub_layers_minus_one,
      fields.temporal_identifier_nesting_flag
    ),
    (Some(7), None)
  );
}

#[test]
fn a_set_gives_the_warnings_of_its_fields() {
  let mut set = Payload::default();
  set
    .bits(4, 0)
    .flag(true)
    .flag(true)
    .bits(6, 0)
    .bits(3, 0)
    .flag(true)
    .bits(16, 0xfffe);
  profile(&mut set, 2, 0, 153);
  set
    .flag(true)
    .unsigned(0)
    .unsigned(0)
    .unsigned(0)
    .bits(6, 0)
    .unsigned(0);
  set
    .flag(true)
    .bits(32, 0)
    .bits(32, 1)
    .flag(false)
    .unsigned(0)
    .flag(false);
  let sequence = [unit(33, &bare_sequence(MAIN_TEN).trailed())];
  let bytes = record(&[(32, &[unit(32, &set.trailed())]), (33, &sequence)], &[]);
  let (ending, mapped) = packet(RECORD, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["h265.reserved_ones", "h265.timing"]);
  assert_eq!(details(&mapped).video_parameter_sets()[0].reserved_ones(), Some(0xfffe));
}

#[test]
fn a_set_warns_of_its_profile_its_tier_and_its_level_as_a_sequence_set_does() {
  // The set's fields from vps_max_sub_layers_minus1 on, whose general_profile_space follows its first four bytes
  let warnings = |internal: bool, nesting: bool, bytes: &[(usize, u8)]| {
    let mut set = Payload::default();
    set.bits(4, 0).flag(internal).flag(true).bits(6, 0).bits(3, 0);
    set.flag(nesting).bits(16, 0xffff);
    profile(&mut set, 2, PROGRESSIVE, 153);
    set.flag(true).unsigned(0).unsigned(0).unsigned(0);
    set.bits(6, 0).unsigned(0).flag(false).flag(false);
    let mut set = set.trailed();
    for &(place, value) in bytes {
      set[place] = value;
    }
    let sequence = [unit(33, &bare_sequence(MAIN_TEN).trailed())];
    let bytes = record(&[(32, &[unit(32, &set)]), (33, &sequence)], &[]);
    let (ending, mapped) = packet(RECORD, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    // Nothing that the set states gives or changes a field.
    assert_eq!(mapped.video.level.as_ref().and_then(|level| level.name()), Some("5.1"));
    assert!(mapped.video.profile.is_some() && mapped.video.tier.is_some());
    codes(&mapped)
  };
  // The profile's first byte is the fifth, its flags the next four, the constraint bits six and the level the last.
  let cases = [
    (&[(4, 0x42)][..], &["h265.profile_space"][..]),
    // The set of one layer has its own flag too, which Annex A does not specify.
    (
      &[(4, 0x0c), (5, 0), (6, 0x08)],
      &["h265.profile", "h265.profile_compatibility"],
    ),
    (&[(5, 0)], &["h265.profile_compatibility"]),
    (&[(14, 1 << 1)], &["h265.reserved_constraint_bits"]),
    (&[(15, 100)], &["h265.level"]),
    (&[(4, 0x22), (15, 93)], &["h265.tier"]),
  ];
  assert_eq!(warnings(true, true, &[]), [""; 0]);
  for (bytes, expected) in cases {
    assert_eq!(warnings(true, true, bytes), expected, "{bytes:?}");
    // Decoders ignore the structure of a set whose base layer the bitstream does not hold, whose bits are all 0
    // (section F.7.4.4).
    assert_eq!(warnings(false, true, bytes), ["h265.external_base_layer"], "{bytes:?}");
  }
  assert_eq!(warnings(true, false, &[]), ["h265.temporal_nesting"]);
}

#[test]
fn a_set_whose_base_layer_is_external_states_no_bit_of_its_profile() {
  // A set of two layers, the base layer outside the bitstream, and two temporal sub-layers, every bit of whose
  // profile_tier_level( ) is 0, as is vps_sub_layer_ordering_info_present_flag, and the same with one other value
  let external = Video {
    base_layer_internal_flag: Some(false),
    base_layer_available_flag: Some(true),
    maximum_layers_minus_one: Some(1),
    maximum_sub_layers_minus_one: Some(1),
    temporal_identifier_nesting_flag: Some(true),
    reserved_ones: Some(0xffff),
    profile_space: Some(0),
    tier_flag: Some(false),
    profile_indication: Some(0),
    profile_compatibility_flags: Some(0),
    constraint_indicator_flags: Some(0),
    level_indication: Some(0),
    sub_layer_profile_present_flags: Some(0),
    sub_layer_level_present_flags: Some(0),
    sub_layer_reserved_bits: Some(0),
    sub_layer_ordering_information_present_flag: Some(false),
    ..Video::default()
  };
  let findings = |set: &Video| {
    let mut findings = Vec::new();
    video_findings(set, &mut |finding| findings.push(finding));
    findings
  };
  assert_eq!(findings(&external), []);
  let changes: [fn(&mut Video); 11] = [
    |set| set.profile_space = Some(1),
    |set| set.tier_flag = Some(true),
    |set| set.profile_indication = Some(2),
    |set| set.profile_compatibility_flags = Some(1),
    |set| set.constraint_indicator_flags = Some(1),
    |set| set.level_indication = Some(1),
    |set| set.sub_layer_profile_present_flags = Some(1),
    |set| set.sub_layer_level_present_flags = Some(1),
    |set| set.sub_layer_reserved_bits = Some(1),
    |set| set.sub_layer_ordering_information_present_flag = Some(true),
    |set| set.maximum_layers_minus_one = Some(0),
  ];
  for (index, change) in changes.iter().enumerate() {
    let mut set = external;
    change(&mut set);
    assert_eq!(findings(&set), [EXTERNAL_BASE_LAYER], "{index}");
    // A set cut before it says where its base layer is says nothing of this.
    set.base_layer_internal_flag = None;
    assert_eq!(findings(&set), [], "{index}");
  }
}

#[test]
fn the_reserved_bits_of_the_sub_layers_that_a_set_lacks_are_kept_and_warn() {
  // The review's case, two temporal sub-layers, the lower without a profile or a level of its own, then every number of
  // them, the reserved bits after the lowest place's and before the highest's set in turn
  for sub_layers in 1..=6_u32 {
    let width = (8 - sub_layers) * 2;
    for reserved in [0, 1, 1 << (width - 1)] {
      let places = |set: &mut Payload| {
        set.bits(sub_layers * 2, 0).bits(width, reserved);
      };
      let mut video = Payload::default();
      video.bits(4, 0).flag(true).flag(true).bits(6, 0);
      video.bits(3, u64::from(sub_layers)).flag(true).bits(16, 0xffff);
      profile(&mut video, 2, PROGRESSIVE, 153);
      places(&mut video);
      video.flag(false).unsigned(0).unsigned(0).unsigned(0);
      video.bits(6, 0).unsigned(0).flag(false).flag(false);
      let mut sequence = Payload::default();
      sequence.bits(4, 0).bits(3, u64::from(sub_layers)).flag(true);
      profile(&mut sequence, 2, PROGRESSIVE, 153);
      places(&mut sequence);
      sequence.unsigned(0).unsigned(1).unsigned(64).unsigned(64).flag(false);
      sequence.unsigned(2).unsigned(2).unsigned(4);
      sequence.flag(false).unsigned(4).unsigned(2).unsigned(0);
      for code in [0, 3, 0, 3, 1, 1] {
        sequence.unsigned(code);
      }
      plain_tools(&mut sequence);
      sequence.flag(false).flag(false);
      let plain = bare_sequence(MAIN_TEN);
      for (second, several) in [(&plain, false), (&sequence, true)] {
        let units = [[unit(32, &video.trailed())], [unit(33, &second.trailed())]];
        let (ending, mapped) = packet(RECORD, &record(&[(32, &units[0]), (33, &units[1])], &[]));
        assert!(matches!(ending, Assembled::Parsed(_)), "{sub_layers} {reserved:#x}");
        let expected: &[&str] = if reserved == 0 {
          &[]
        } else {
          &["h265.reserved_sub_layer_bits"]
        };
        assert_eq!(codes(&mapped), expected, "{sub_layers} {reserved:#x}");
        let kept = Some(u16::try_from(reserved).unwrap());
        assert_eq!(
          details(&mapped).video_parameter_sets()[0].sub_layer_reserved_bits(),
          kept
        );
        let of_sequence = details(&mapped).sequence_parameter_sets()[0].sub_layer_reserved_bits();
        assert_eq!(of_sequence, kept.filter(|_| several));
        // Neither the profile nor the level depends on them.
        assert!(mapped.video.profile.is_some() && mapped.video.level.is_some());
      }
      // A sequence parameter set's bits warn without those of a video parameter set.
      let alone = record(&[(33, &[unit(33, &sequence.trailed())])], &[]);
      assert_eq!(codes(&packet(RECORD, &alone).1).len(), usize::from(reserved != 0));
    }
  }
}

#[test]
fn a_nesting_flag_of_0_is_allowed_beside_several_sub_layers_alone() {
  for (sub_layers, nesting, warned) in [
    (Some(0), Some(false), true),
    (Some(0), Some(true), false),
    (Some(1), Some(false), false),
    (Some(6), Some(false), false),
    // A set cut before its flag
    (Some(0), None, false),
  ] {
    let video = Video {
      maximum_sub_layers_minus_one: sub_layers,
      temporal_identifier_nesting_flag: nesting,
      ..Video::default()
    };
    let sequence = Sequence {
      maximum_sub_layers_minus_one: sub_layers,
      temporal_identifier_nesting_flag: nesting,
      ..Sequence::default()
    };
    let (mut of_video, mut of_sequence) = (Vec::new(), Vec::new());
    video_findings(&video, &mut |finding| of_video.push(finding));
    set_fields(&sequence, &mut |finding| of_sequence.push(finding));
    let expected: &[CodecFinding] = if warned { &[TEMPORAL_NESTING] } else { &[] };
    assert_eq!((of_video.as_slice(), of_sequence.as_slice()), (expected, expected));
  }
}

#[test]
fn a_set_with_layer_sets_and_sub_layers_reads_past_them() {
  let mut set = Payload::default();
  // Two sub-layers, the lower with a profile and a level of its own
  set
    .bits(4, 0)
    .flag(true)
    .flag(true)
    .bits(6, 1)
    .bits(3, 1)
    .flag(true)
    .bits(16, 0xffff);
  profile(&mut set, 2, 0, 153);
  set
    .flag(true)
    .flag(true)
    .bits(14, 0)
    .bits(48, 0x0123_4567_89ab)
    .bits(40, 0x01)
    .bits(8, 120);
  // The picture buffering of the highest sub-layer alone, two layers and three layer sets
  set
    .flag(false)
    .unsigned(4)
    .unsigned(2)
    .unsigned(0)
    .bits(6, 1)
    .unsigned(2)
    .bits(4, 0b0110);
  set.flag(false).flag(false);
  let (fields, result) = video_of(&coded(&set), Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(
    (
      fields.sub_layer_profile_present_flags,
      fields.sub_layer_level_present_flags
    ),
    (Some(1), Some(1))
  );
  assert_eq!(
    (fields.maximum_layer_identifier, fields.number_of_layer_sets_minus_one),
    (Some(1), Some(2))
  );
  assert_eq!(
    (fields.timing_information_present_flag, fields.extension_flag),
    (Some(false), Some(false))
  );
}
