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

//! The sequence parameter set: its branches, its VUI and its HRD parameters, its extensions, and its cuts.

use super::support::{
  MAIN_TEN, Payload, RECORD, Shape, bare_sequence, coded, codes, details, high_dynamic_range, packet, parsed,
  plain_tools, record, sequence_of, sequence_set, sequence_start,
};
use crate::codecs::Assembled;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};

/// A set of `MAIN_TEN` whose fields after the VUI flag `after` writes, without a VUI.
fn extended(after: impl FnOnce(&mut Payload)) -> Vec<u8> {
  let mut payload = sequence_start(MAIN_TEN);
  plain_tools(&mut payload);
  payload.flag(false);
  after(&mut payload);
  coded(&payload)
}

#[test]
fn every_coding_tool_is_read_or_read_past() {
  let mut payload = sequence_start(Shape { format: 3, ..MAIN_TEN });
  // Scaling lists, all predicted from the default ones
  payload.flag(true).flag(true);
  for _ in 0..20 {
    payload.flag(false).unsigned(0);
  }
  payload.flag(false).flag(true);
  // PCM of 8 bits in blocks of 8 to 32 samples
  payload
    .flag(true)
    .bits(4, 7)
    .bits(4, 7)
    .unsigned(0)
    .unsigned(2)
    .flag(true);
  // No short-term set, and two long-term pictures of 8 bits of picture order count
  payload.unsigned(0).flag(true).unsigned(2);
  payload.bits(8, 0x5a).flag(true).bits(8, 0xa5).flag(false);
  payload.flag(false).flag(true).flag(false).flag(false);
  let (fields, result) = sequence_of(&coded(&payload), Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(
    (fields.chroma_format_indication, fields.separate_color_plane_flag),
    (Some(3), Some(false))
  );
  assert_eq!(
    (fields.scaling_list_enabled_flag, fields.scaling_list_data_present_flag),
    (Some(true), Some(true))
  );
  assert_eq!(fields.pulse_code_modulation_sample_bit_depth_luma_minus_one, Some(7));
  assert_eq!(fields.pulse_code_modulation_loop_filter_disabled_flag, Some(true));
  assert_eq!(fields.number_of_long_term_reference_pictures, Some(2));
  assert_eq!(fields.strong_intra_smoothing_enabled_flag, Some(true));
  assert_eq!(
    (
      fields.video_usability_information_present_flag,
      fields.extension_present_flag
    ),
    (Some(false), Some(false))
  );
}

#[test]
fn the_usability_information_keeps_each_field() {
  let set = sequence_set(MAIN_TEN, |payload| {
    // Samples of 4 by 3, overscan, the video signal type without code points, chroma locations
    payload
      .flag(true)
      .bits(8, 255)
      .bits(16, 4)
      .bits(16, 3)
      .flag(true)
      .flag(false);
    payload
      .flag(true)
      .bits(3, 1)
      .flag(true)
      .flag(false)
      .flag(true)
      .unsigned(2)
      .unsigned(3);
    // Neutral chroma, fields, pic_struct, and a default display window
    payload
      .flag(true)
      .flag(true)
      .flag(true)
      .flag(true)
      .unsigned(1)
      .unsigned(2)
      .unsigned(3)
      .unsigned(4);
    // Timing whose picture order count follows it, without HRD parameters
    payload
      .flag(true)
      .bits(32, 1)
      .bits(32, 50)
      .flag(true)
      .unsigned(0)
      .flag(false);
    payload
      .flag(true)
      .flag(true)
      .flag(false)
      .flag(true)
      .unsigned(5)
      .unsigned(2)
      .unsigned(1)
      .unsigned(15)
      .unsigned(14);
  });
  let (fields, result) = sequence_of(&coded(&set), Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(
    (fields.sample_aspect_ratio_width, fields.sample_aspect_ratio_height),
    (Some(4), Some(3))
  );
  assert_eq!(fields.overscan_appropriate_flag, Some(false));
  assert_eq!(
    (fields.video_format, fields.video_full_range_flag),
    (Some(1), Some(true))
  );
  assert_eq!(fields.chroma_sample_location_type_bottom_field, Some(3));
  assert_eq!(
    (fields.field_sequence_flag, fields.default_display_window_bottom_offset),
    (Some(true), Some(4))
  );
  assert_eq!(
    fields.number_of_ticks_picture_order_count_difference_one_minus_one,
    Some(0)
  );
  assert_eq!(fields.minimum_spatial_segmentation_indication, Some(5));
  assert_eq!(fields.log2_maximum_motion_vector_length_vertical, Some(14));
}

#[test]
fn the_reference_decoder_keeps_each_sub_layer_without_its_buffers() {
  let mut payload = Payload::default();
  // Two sub-layers
  payload.bits(4, 0).bits(3, 1).flag(true);
  super::support::profile(&mut payload, 2, 0, 153);
  payload.flag(false).flag(false).bits(14, 0);
  payload
    .unsigned(0)
    .unsigned(1)
    .unsigned(64)
    .unsigned(64)
    .flag(false)
    .unsigned(0)
    .unsigned(0)
    .unsigned(4);
  payload.flag(true);
  for _ in 0..2 {
    payload.unsigned(1).unsigned(0).unsigned(0);
  }
  payload
    .unsigned(0)
    .unsigned(3)
    .unsigned(0)
    .unsigned(3)
    .unsigned(1)
    .unsigned(1);
  plain_tools(&mut payload);
  payload.flag(true);
  payload
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(false);
  payload.flag(true).bits(32, 1).bits(32, 50).flag(false).flag(true);
  // Both lists of buffers, with decoding units
  payload
    .flag(true)
    .flag(true)
    .flag(true)
    .bits(8, 98)
    .bits(5, 7)
    .flag(true)
    .bits(5, 4);
  payload
    .bits(4, 1)
    .bits(4, 2)
    .bits(4, 3)
    .bits(5, 22)
    .bits(5, 23)
    .bits(5, 24);
  // A sub-layer of a rate that is fixed within the sequence, and two buffers in each list
  payload.flag(false).flag(true).unsigned(1).unsigned(1);
  let buffer = |payload: &mut Payload| {
    payload.unsigned(99).unsigned(98).unsigned(97).unsigned(96).flag(true);
  };
  for _ in 0..4 {
    buffer(&mut payload);
  }
  // One of no fixed rate and a low delay, whose count is 1 without a code
  payload.flag(false).flag(false).flag(true);
  for _ in 0..2 {
    buffer(&mut payload);
  }
  payload.flag(false).flag(false);
  let set = parsed(&payload);
  let decoder = details(&set).sequence_parameter_sets()[0]
    .hypothetical_reference_decoder()
    .unwrap();
  assert_eq!(decoder.tick_divisor_minus_two(), Some(98));
  assert_eq!(
    (
      decoder.bit_rate_scale(),
      decoder.coded_picture_buffer_size_decoding_unit_scale()
    ),
    (Some(1), Some(3))
  );
  assert_eq!(decoder.decoded_picture_buffer_output_delay_length_minus_one(), Some(24));
  let [first, second] = decoder.sub_layers() else {
    panic!("{decoder:?}");
  };
  assert_eq!(first.fixed_picture_rate_within_sequence_flag(), Some(true));
  assert_eq!(
    (first.elemental_duration_in_ticks_minus_one(), first.low_delay_flag()),
    (Some(1), None)
  );
  assert_eq!(first.coded_picture_buffer_count_minus_one(), Some(1));
  assert_eq!(
    (second.low_delay_flag(), second.coded_picture_buffer_count_minus_one()),
    (Some(true), None)
  );
}

#[test]
fn a_count_beyond_its_range_is_malformed_where_it_is_read() {
  // 33 buffers of one sub-layer
  let set = sequence_set(MAIN_TEN, |payload| {
    for _ in 0..8 {
      payload.flag(false);
    }
    payload.flag(true).bits(32, 1).bits(32, 50).flag(false).flag(true);
    payload.flag(false).flag(false).flag(true).unsigned(0).unsigned(32);
    for _ in 0..200 {
      payload.flag(true);
    }
  });
  let (fields, result) = sequence_of(&coded(&set), Ending::Whole);
  assert_eq!(result, Err(Halt::Malformed));
  let decoder = fields.hypothetical_reference_decoder.unwrap();
  assert_eq!(
    decoder.sub_layers.as_slice()[0].coded_picture_buffer_count_minus_one,
    Some(32)
  );
  assert_eq!(fields.bitstream_restriction_flag, None);
  // 13 bits more than the four of a picture order count, and 33 long-term pictures
  let mut orders = Payload::default();
  orders.bits(4, 0).bits(3, 0).flag(true);
  super::support::profile(&mut orders, 2, 0, 153);
  orders
    .unsigned(0)
    .unsigned(1)
    .unsigned(64)
    .unsigned(64)
    .flag(false)
    .unsigned(0)
    .unsigned(0)
    .unsigned(13);
  for _ in 0..80 {
    orders.flag(true);
  }
  assert_eq!(sequence_of(&coded(&orders), Ending::Whole).1, Err(Halt::Malformed));
  let mut pictures = sequence_start(MAIN_TEN);
  pictures
    .flag(false)
    .flag(true)
    .flag(true)
    .flag(false)
    .unsigned(0)
    .flag(true)
    .unsigned(33);
  for _ in 0..400 {
    pictures.flag(true);
  }
  assert_eq!(sequence_of(&coded(&pictures), Ending::Whole).1, Err(Halt::Malformed));
}

#[test]
fn an_extension_that_is_not_read_ends_the_reading() {
  // The range and the multilayer extension, whose bits are read past, end at the trailing bits.
  let both = extended(|payload| {
    payload
      .flag(true)
      .flag(true)
      .flag(true)
      .flag(false)
      .flag(false)
      .bits(4, 0)
      .bits(9, 0x155)
      .flag(true);
  });
  let (fields, result) = sequence_of(&both, Ending::Whole);
  assert_eq!((result, fields.range_extension_flag), (Ok(()), Some(true)));
  let longer = extended(|payload| {
    payload
      .flag(true)
      .flag(true)
      .flag(false)
      .flag(false)
      .flag(false)
      .bits(4, 0)
      .bits(9, 0)
      .bits(3, 1);
  });
  assert_eq!(sequence_of(&longer, Ending::Whole).1, Err(Halt::Malformed));
  // The others are not read, but the first two take the bits that their syntax needs at its fewest: the review's cases,
  // which end at once, and one bit less than each needs.
  for (spatial, screen, reserved, fewest) in [
    (true, false, 0, 16),
    (false, true, 0, 5),
    (true, true, 0, 21),
    (true, false, 1, 16),
    (false, false, 1, 0),
  ] {
    let set = |bits: u32| {
      extended(|payload| {
        payload
          .flag(true)
          .flag(false)
          .flag(false)
          .flag(spatial)
          .flag(screen)
          .bits(4, reserved)
          .bits(bits, 0);
      })
    };
    for (bits, whole) in [
      (0, fewest == 0),
      (fewest.max(1) - 1, fewest <= 1),
      (fewest, true),
      (fewest + 9, true),
    ] {
      let (fields, result) = sequence_of(&set(bits), Ending::Whole);
      let expected = if whole { Ok(()) } else { Err(Halt::Malformed) };
      assert_eq!(result, expected, "{spatial} {screen} {reserved} {bits}");
      // The flags are read before their structures can lack a bit.
      assert_eq!(fields.three_dimensional_extension_flag, Some(spatial));
    }
  }
}

#[test]
fn the_reserved_extension_bits_are_kept_and_warn() {
  // The review's case, 1, and the other values that sps_extension_4bits can have, which section 7.4.3.2.1 reserves
  for reserved in 0..16 {
    let set = extended(|payload| {
      payload.flag(true).bits(4, 0).bits(4, reserved);
    });
    let (ending, mapped) = packet(RECORD, &record(&[(33, &[[&[66, 1], &set[..]].concat()])], &[]));
    assert!(matches!(ending, Assembled::Parsed(_)), "{reserved}");
    let expected: &[&str] = if reserved == 0 {
      &[]
    } else {
      &["h265.reserved_extension_bits"]
    };
    assert_eq!(codes(&mapped), expected, "{reserved}");
    let kept = details(&mapped).sequence_parameter_sets()[0].extension_reserved_bits();
    assert_eq!(kept.map(u64::from), Some(reserved));
  }
}

#[test]
fn a_set_whose_extension_is_not_read_ends_as_a_unit_does() {
  for (screen, reserved) in [(true, 0), (false, 1)] {
    let set = extended(|payload| {
      payload.flag(true).bits(3, 0).flag(screen).bits(4, reserved).bits(5, 9);
    });
    assert_eq!(sequence_of(&set, Ending::Whole).1, Ok(()));
    // A zero byte at its end, and bytes that no NAL unit holds (section 7.4.2)
    for after in [&[0][..], &[0, 0, 1], &[0, 0, 0, 1]] {
      let longer = [&set, after].concat();
      let (fields, result) = sequence_of(&longer, Ending::Whole);
      assert_eq!(result, Err(Halt::Malformed), "{after:?}");
      assert_eq!(fields.picture_width_in_luma_samples, Some(3840));
    }
    assert_eq!(sequence_of(&set, Ending::Spoiled).1, Err(Halt::Malformed));
  }
}

#[test]
fn every_cut_keeps_the_fields_before_it_and_every_short_unit_is_malformed() {
  let whole = coded(&sequence_set(MAIN_TEN, high_dynamic_range));
  let (all, result) = sequence_of(&whole, Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(
    all.hypothetical_reference_decoder.unwrap().sub_layers.as_slice().len(),
    1
  );
  let mut last = 0;
  for length in 0..whole.len() {
    let (fields, result) = sequence_of(&whole[..length], Ending::Cut);
    assert_eq!(result, Err(Halt::Ended), "{length}");
    let fewest = super::super::sequence::fewest(&fields);
    // The fields read leave ever fewer bits of the set to come.
    assert!(last == 0 || fewest <= last.max(fewest), "{length}");
    last = fewest;
    assert_eq!(
      sequence_of(&whole[..length], Ending::Whole).1,
      Err(Halt::Malformed),
      "{length}"
    );
  }
  let bare = coded(&bare_sequence(MAIN_TEN));
  assert_eq!(sequence_of(&bare, Ending::Whole).1, Ok(()));
}
