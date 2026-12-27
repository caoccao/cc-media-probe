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

//! The fields of a sequence parameter set through its bit depth, its extensions and its end.

use super::builders::{
  MAIN_TEN, Payload, Shape, bare_sequence, pictures, plain_tools, profile, read, read_bytes, start,
};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};

#[test]
fn keeps_the_fields_that_describe_the_format() {
  let shape = Shape {
    identifier: 3,
    video: 2,
    resampling: Some(true),
    ..MAIN_TEN
  };
  let (set, result) = read(&bare_sequence(shape));
  assert_eq!(result, Ok(()));
  assert_eq!(
    set.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    Some(3)
  );
  assert_eq!(
    set.video_parameter_set_identifier.map(|identifier| identifier.0),
    Some(2)
  );
  assert_eq!(set.maximum_sublayers_minus_one, Some(0));
  assert_eq!(set.chroma_format_indication, Some(1));
  assert_eq!(set.log2_coding_tree_unit_size_minus_five, Some(2));
  assert_eq!(set.profile_and_buffer_parameters_present_flag, Some(true));
  assert_eq!(
    (set.profile_indication, set.tier_flag, set.level_indication),
    (Some(1), Some(false), Some(67))
  );
  assert_eq!(
    (set.frame_only_constraint_flag, set.multilayer_enabled_flag),
    (Some(true), Some(false))
  );
  assert_eq!(set.general_constraints_present_flag, Some(false));
  assert_eq!(
    (set.sublayer_level_present_flags, set.number_of_sub_profiles),
    (None, Some(0))
  );
  assert_eq!(set.reference_picture_resampling_enabled_flag, Some(true));
  assert_eq!(set.resolution_change_allowed_flag, Some(true));
  assert_eq!(set.maximum_picture_width_in_luma_samples, Some(1920));
  assert_eq!(set.maximum_picture_height_in_luma_samples, Some(1088));
  assert_eq!(set.conformance_window_bottom_offset, Some(4));
  assert_eq!(set.subpicture_information_present_flag, Some(false));
  assert_eq!(
    (set.number_of_subpictures_minus_one, set.bit_depth_minus_eight),
    (None, Some(2))
  );
  assert_eq!(set.field_sequence_flag, Some(false));
  assert_eq!(set.extension_flag, Some(false));
}

#[test]
fn a_set_without_its_profile_states_neither_it_nor_a_timing() {
  let shape = Shape {
    video: 1,
    profile: None,
    ..MAIN_TEN
  };
  let (set, result) = read(&bare_sequence(shape));
  assert_eq!(result, Ok(()));
  assert_eq!(set.profile_and_buffer_parameters_present_flag, Some(false));
  assert_eq!(
    (set.profile_indication, set.timing_parameters_present_flag),
    (None, None)
  );
  assert_eq!(set.maximum_picture_width_in_luma_samples, Some(1920));
}

/// The set that the tests start from, whose profile, tier and level `stated` writes, of `sublayers` + 1 sublayers.
fn with_profile(sublayers: u64, stated: impl FnOnce(&mut Payload)) -> Payload {
  let shape = Shape { sublayers, ..MAIN_TEN };
  let mut payload = Payload::default();
  payload
    .bits(4, 0)
    .bits(4, 0)
    .bits(3, sublayers)
    .bits(2, 1)
    .bits(2, 2)
    .flag(true);
  stated(&mut payload);
  payload.flag(false).flag(false);
  pictures(&mut payload, shape);
  plain_tools(&mut payload, shape);
  payload.flag(false).flag(false).flag(false).flag(false);
  payload
}

#[test]
fn passes_the_constraints_the_sublayer_levels_and_the_sub_profiles() {
  // The 71 constraint bits, then a count of additional bits with as many, and the alignment.
  for (additional, alignment) in [(0_u32, 6), (6, 0), (9, 5)] {
    let set = with_profile(2, |payload| {
      payload
        .bits(7, 33)
        .flag(true)
        .bits(8, 80)
        .flag(false)
        .flag(true)
        .flag(true);
      payload
        .bits(35, 0x5_5555_5555)
        .bits(36, 0xa_aaaa_aaaa)
        .bits(8, additional.into());
      payload.bits(additional, 1).bits(alignment, 0);
      // The levels of the sublayers 1 and 0, of which the higher comes first, and two sub-profiles
      payload
        .bits(2, 0b01)
        .bits(6, 0)
        .bits(8, 51)
        .bits(8, 2)
        .bits(32, 7)
        .bits(32, 8);
    });
    let (fields, result) = read(&set);
    assert_eq!(result, Ok(()), "{additional}");
    assert_eq!((fields.profile_indication, fields.tier_flag), (Some(33), Some(true)));
    assert_eq!(fields.general_constraints_present_flag, Some(true));
    assert_eq!(fields.sublayer_level_present_flags, Some(1));
    assert_eq!(fields.number_of_sub_profiles, Some(2));
    assert_eq!(fields.bit_depth_minus_eight, Some(2));
  }
}

#[test]
fn a_bit_of_alignment_that_is_not_zero_is_malformed_after_the_constraints_alone() {
  let constrained = with_profile(1, |payload| {
    payload
      .bits(7, 1)
      .flag(false)
      .bits(8, 67)
      .bits(2, 0)
      .flag(false)
      .bits(5, 1);
    payload.bits(16, 0);
  });
  assert_eq!(read(&constrained).1, Err(Halt::Malformed));
  // ptl_reserved_zero_bit, which decoders ignore
  let reserved = with_profile(1, |payload| {
    payload
      .bits(7, 1)
      .flag(false)
      .bits(8, 67)
      .bits(2, 0)
      .flag(false)
      .bits(5, 0);
    payload.bits(1, 0).bits(7, 0x7f).bits(8, 0);
  });
  assert_eq!(read(&reserved).1, Ok(()));
}

#[test]
fn more_than_seven_sublayers_are_malformed() {
  let mut payload = Payload::default();
  payload
    .bits(4, 0)
    .bits(4, 0)
    .bits(3, 7)
    .bits(64, 0)
    .bits(64, 0)
    .bits(64, 0);
  let (set, result) = read(&payload);
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(set.maximum_sublayers_minus_one, Some(7));
  assert_eq!(set.chroma_format_indication, None);
}

/// The set that the tests start from, of pictures of `size`, whose subpictures `described` writes.
fn with_subpictures(size: (u32, u32), described: impl FnOnce(&mut Payload)) -> Payload {
  let mut payload = start(MAIN_TEN);
  payload.unsigned(size.0).unsigned(size.1).flag(false).flag(true);
  described(&mut payload);
  payload.unsigned(2);
  plain_tools(&mut payload, MAIN_TEN);
  payload.flag(false).flag(false).flag(false).flag(false);
  payload
}

#[test]
fn passes_the_places_and_the_identifiers_of_the_subpictures() {
  // 1920 by 1088 in units of 128 is 15 by 9 of them, places of 4 bits each.
  let places = with_subpictures((1920, 1088), |payload| {
    payload.unsigned(2).flag(false).flag(false);
    // The first has no corner and the last no extent; each has its two flags.
    payload.bits(8, 0x44).bits(2, 3);
    payload.bits(16, 0x5044).bits(2, 0);
    payload.bits(8, 0x05).bits(2, 1);
    // Identifiers of 3 bits, stated in the set
    payload.unsigned(2).flag(true).flag(true).bits(9, 0b001_010_011);
  });
  let alike = with_subpictures((1920, 1088), |payload| {
    payload
      .unsigned(14)
      .flag(true)
      .flag(true)
      .bits(8, 0x28)
      .unsigned(3)
      .flag(false);
  });
  // A picture that one unit covers has no place to state, however many subpictures the count says.
  let covered = with_subpictures((128, 128), |payload| {
    payload
      .unsigned(1_000_000)
      .flag(true)
      .flag(false)
      .unsigned(0)
      .flag(true)
      .flag(false);
  });
  for (set, count) in [(places, 2), (alike, 14), (covered, 1_000_000)] {
    let (fields, result) = read(&set);
    assert_eq!(result, Ok(()), "{count}");
    assert_eq!(fields.number_of_subpictures_minus_one, Some(count));
    assert_eq!(fields.bit_depth_minus_eight, Some(2), "{count}");
  }
}

#[test]
fn an_identifier_of_a_subpicture_takes_at_most_sixteen_bits() {
  let set = |width| {
    with_subpictures((1920, 1088), |payload| {
      payload.unsigned(0).unsigned(width).flag(false);
    })
  };
  assert_eq!(read(&set(15)).1, Ok(()));
  assert_eq!(read(&set(16)).1, Err(Halt::Malformed));
}

/// The set that the tests start from with the extension flags `range` and `reserved` and the bits after them.
fn extended(range: bool, reserved: u64, rest: impl FnOnce(&mut Payload)) -> Payload {
  let mut payload = start(MAIN_TEN);
  pictures(&mut payload, MAIN_TEN);
  plain_tools(&mut payload, MAIN_TEN);
  payload.flag(false).flag(false).flag(false).flag(true);
  payload.flag(range).bits(7, reserved);
  rest(&mut payload);
  payload
}

#[test]
fn reads_the_range_extension_and_leaves_the_reserved_ones() {
  let (set, result) = read(&extended(true, 0, |payload| {
    payload.bits(4, 0b1010);
  }));
  assert_eq!(result, Ok(()));
  assert_eq!(
    (set.range_extension_flag, set.extension_reserved_bits),
    (Some(true), Some(0))
  );
  let (set, result) = read(&extended(false, 1, |payload| {
    payload.bits(40, 0x12_3456_789a);
  }));
  assert_eq!(result, Ok(()));
  assert_eq!(set.extension_reserved_bits, Some(1));
  // Bits after the last field of a set without a reserved extension.
  for rest in [3_u32, 5] {
    let set = extended(true, 0, |payload| {
      payload.bits(rest, 0);
    });
    assert_eq!(read(&set).1, Err(Halt::Malformed), "{rest}");
  }
}

#[test]
fn a_cut_keeps_the_fields_before_it_and_a_whole_set_too_short_is_malformed() {
  let bytes = bare_sequence(MAIN_TEN).trailed();
  let (whole, result) = read_bytes(&bytes, Ending::Whole);
  assert_eq!(result, Ok(()));
  let mut kept = 0;
  for length in 0..bytes.len() {
    let part = &bytes[..length];
    let (cut, result) = read_bytes(part, Ending::Cut);
    assert_eq!(result, Err(Halt::Ended), "{length}");
    assert!(cut.level_indication.is_none() || cut.level_indication == whole.level_indication);
    let fields = [
      cut.sequence_parameter_set_identifier.is_some(),
      cut.profile_indication.is_some(),
      cut.maximum_picture_width_in_luma_samples.is_some(),
      cut.bit_depth_minus_eight.is_some(),
      cut.field_sequence_flag.is_some(),
    ];
    let count = fields.iter().filter(|kept| **kept).count();
    assert!(count >= kept, "{length}");
    kept = count;
    assert_eq!(read_bytes(part, Ending::Whole).1, Err(Halt::Malformed), "{length}");
  }
  assert_eq!(kept, 4);
}

#[test]
fn a_profile_beside_every_sublayer_count_reads_on() {
  for sublayers in 0..=6 {
    let shape = Shape { sublayers, ..MAIN_TEN };
    let (set, result) = read(&bare_sequence(shape));
    assert_eq!(result, Ok(()), "{sublayers}");
    assert_eq!(set.sublayer_level_present_flags, (sublayers > 0).then_some(0));
    let mut stated = Payload::default();
    profile(&mut stated, (1, false, 67), sublayers);
    assert_eq!(set.level_indication, Some(67));
  }
}
