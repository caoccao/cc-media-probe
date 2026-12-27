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

//! The parameter sets' syntax: the branches of a sequence parameter set, its VUI and HRD, a picture parameter set's
//! tail and slice groups, the malformed cases, and the names of profiles and levels with the codecs parameter.

use super::super::Binding;
use super::super::names::{level_name, profile_name};
use super::super::string::codec_string;
use super::support::{
  Payload, baseline_picture, codes, configuration, high_sequence, packet, picture_of, record, sequence_of, unit,
};
use crate::codecs::Assembled;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};
use crate::model::{Rational, Size};

/// The payload of a Main profile set of 720 by 576 frames coded as fields, with picture order count type 1 and the
/// given VUI tail after `vui_parameters_present_flag`.
fn field_sequence(vui: Option<&dyn Fn(&mut Payload)>) -> Payload {
  let mut payload = Payload::default();
  payload
    .bits(8, 77)
    .bits(6, 0x40 >> 2)
    .bits(2, 0)
    .bits(8, 30)
    .unsigned(0);
  // log2_max_frame_num_minus4 0, pic_order_cnt_type 1 with two reference frames in the cycle
  payload
    .unsigned(0)
    .unsigned(1)
    .flag(false)
    .signed(-2)
    .signed(1)
    .unsigned(2)
    .signed(5)
    .signed(-5);
  // 45 by 18 macroblock pairs of fields, adaptive frame and field coding, no cropping
  payload
    .unsigned(2)
    .flag(false)
    .unsigned(44)
    .unsigned(17)
    .flag(false)
    .flag(true)
    .flag(true)
    .flag(false);
  payload.flag(vui.is_some());
  if let Some(tail) = vui {
    tail(&mut payload);
  }
  payload
}

#[test]
fn a_field_coded_set_doubles_its_map_units_and_keeps_its_cycle_count() {
  let set = unit(1, 7, &field_sequence(None).trailed());
  let (fields, result) = sequence_of(&set, Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(fields.picture_order_count_type, Some(1));
  assert_eq!(fields.offset_for_non_reference_picture, Some(-2));
  assert_eq!(fields.number_of_reference_frames_in_picture_order_count_cycle, Some(2));
  assert_eq!(fields.macroblock_adaptive_frame_field_flag, Some(true));
  assert_eq!(fields.constraint_set_flags, Some(0x40));
  let bytes = record(77, 0x40, 30, (&[&set], &[]), &[]);
  let (_, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert_eq!(mapped.video.coded_size, Size::new(720, 576));
  assert_eq!(mapped.video.profile.unwrap().name(), Some("Main"));
}

#[test]
fn the_hypothetical_reference_decoders_keep_every_buffer() {
  let tail = |payload: &mut Payload| {
    payload.flag(false).flag(false).flag(false).flag(false).flag(false);
    // nal_hrd_parameters_present_flag, cpb_cnt_minus1 1, scales, two buffers, four lengths
    payload.flag(true).unsigned(1).bits(4, 2).bits(4, 3);
    payload
      .unsigned(999)
      .unsigned(1999)
      .flag(true)
      .unsigned(4999)
      .unsigned(5999)
      .flag(false);
    payload.bits(5, 23).bits(5, 23).bits(5, 23).bits(5, 24);
    // no VCL HRD, low_delay_hrd_flag, pic_struct_present_flag, no restriction
    payload.flag(false).flag(false).flag(true).flag(false);
  };
  let set = unit(1, 7, &field_sequence(Some(&tail)).trailed());
  let (fields, result) = sequence_of(&set, Ending::Whole);
  assert_eq!(result, Ok(()));
  let decoder = fields.network_abstraction_layer_hypothetical_reference_decoder.unwrap();
  assert_eq!(decoder.bit_rate_values_minus_one.as_slice(), [999, 4999]);
  assert_eq!(
    decoder.coded_picture_buffer_size_values_minus_one.as_slice(),
    [1999, 5999]
  );
  assert_eq!(decoder.constant_bit_rate_flags.as_slice(), [true, false]);
  assert_eq!(decoder.time_offset_length, Some(24));
  assert_eq!(fields.picture_structure_present_flag, Some(true));
}

#[test]
fn a_buffer_count_beyond_31_is_malformed_at_the_count() {
  let tail = |payload: &mut Payload| {
    payload
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(true)
      .unsigned(32);
    payload.bits(32, 0).bits(32, 0);
  };
  let set = unit(1, 7, &field_sequence(Some(&tail)).trailed());
  let (fields, result) = sequence_of(&set, Ending::Whole);
  assert_eq!(result, Err(Halt::Malformed));
  let decoder = fields.network_abstraction_layer_hypothetical_reference_decoder.unwrap();
  assert_eq!(decoder.coded_picture_buffer_count_minus_one, Some(32));
  assert_eq!(decoder.bit_rate_scale, None);
}

#[test]
fn scaling_lists_are_passed_over_with_their_flags_kept() {
  let mut payload = Payload::default();
  payload
    .bits(8, 100)
    .bits(8, 0)
    .bits(8, 40)
    .unsigned(0)
    .unsigned(1)
    .unsigned(0)
    .unsigned(0)
    .flag(false);
  payload.flag(true);
  // list 0 present: deltas 0, then −8, which makes nextScale 0; lists 1 to 7 absent
  payload.flag(true).signed(0).signed(-8);
  for _ in 1..8 {
    payload.flag(false);
  }
  payload
    .unsigned(0)
    .unsigned(2)
    .unsigned(1)
    .flag(false)
    .unsigned(10)
    .unsigned(10)
    .flag(true)
    .flag(true);
  payload.flag(false).flag(false);
  let (fields, result) = sequence_of(&unit(1, 7, &payload.trailed()), Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(fields.sequence_scaling_list_present_flags, Some(1));
  assert_eq!(fields.picture_width_in_macroblocks_minus_one, Some(10));
}

#[test]
fn a_code_of_more_than_31_leading_zeros_and_extra_bits_are_malformed() {
  let mut payload = Payload::default();
  payload.bits(8, 66).bits(8, 0).bits(8, 30).bits(32, 0).bits(33, 1);
  let (fields, result) = sequence_of(&unit(1, 7, &payload.trailed()), Ending::Whole);
  assert_eq!(result, Err(Halt::Malformed));
  assert_eq!(fields.level_indication, Some(30));
  let mut extra = high_sequence(0);
  extra.flag(true);
  let (_, result) = sequence_of(&unit(1, 7, &extra.trailed()), Ending::Whole);
  assert_eq!(result, Err(Halt::Malformed));
  // The end of a stream cuts the set: no stop bit is looked for, and the fields read stay.
  let (fields, result) = sequence_of(&unit(1, 7, &high_sequence(0).bare()[..6]), Ending::Cut);
  assert_eq!(result, Err(Halt::Ended));
  assert_eq!(
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    Some(0)
  );
}

#[test]
fn the_tail_of_a_picture_parameter_set_depends_on_its_sequence_parameter_set() {
  let mut tail = baseline_picture(0, 0);
  // transform_8x8_mode_flag, pic_scaling_matrix_present_flag, six absent 4x4 lists, then 8x8 lists
  tail.flag(true).flag(true);
  for _ in 0..6 {
    tail.flag(false);
  }
  let mut four_two_zero = tail.clone();
  four_two_zero.flag(false).flag(false).signed(3);
  let (fields, result) = picture_of(&unit(1, 8, &four_two_zero.trailed()), Ending::Whole, |_| Some(false));
  assert_eq!(result, Ok(()));
  assert_eq!(fields.second_chroma_quantization_parameter_index_offset, Some(3));
  let mut four_four_four = tail;
  for _ in 0..6 {
    four_four_four.flag(false);
  }
  four_four_four.signed(-3);
  let (fields, result) = picture_of(&unit(1, 8, &four_four_four.trailed()), Ending::Whole, |_| Some(true));
  assert_eq!(result, Ok(()));
  assert_eq!(fields.second_chroma_quantization_parameter_index_offset, Some(-3));
  // Without the fields that `more_rbsp_data()` announces, the set ends after `redundant_pic_cnt_present_flag`.
  let (fields, result) = picture_of(&unit(1, 8, &baseline_picture(2, 0).trailed()), Ending::Whole, |_| None);
  assert_eq!(result, Ok(()));
  assert_eq!(fields.transform_8_by_8_mode_flag, None);
}

#[test]
fn the_slice_group_maps_are_passed_over_with_their_fields_kept() {
  for (map, bits) in [(0_u32, 0), (2, 0), (3, 0), (6, 0)] {
    let mut payload = Payload::default();
    payload
      .unsigned(0)
      .unsigned(0)
      .flag(false)
      .flag(false)
      .unsigned(1)
      .unsigned(map);
    match map {
      0 => {
        payload.unsigned(5).unsigned(5);
      }
      2 => {
        payload.unsigned(0).unsigned(10);
      }
      3 => {
        payload.flag(true).unsigned(4);
      }
      _ => {
        payload.unsigned(3).bits(4, bits);
      }
    }
    payload
      .unsigned(0)
      .unsigned(0)
      .flag(false)
      .bits(2, 0)
      .signed(0)
      .signed(0)
      .signed(0);
    payload.flag(true).flag(false).flag(false);
    let (fields, result) = picture_of(&unit(1, 8, &payload.trailed()), Ending::Whole, |_| None);
    assert_eq!(result, Ok(()), "map {map}");
    assert_eq!(fields.slice_group_map_type, Some(map));
    assert_eq!(fields.deblocking_filter_control_present_flag, Some(true), "map {map}");
  }
}

#[test]
fn the_mapping_warns_of_forbidden_values_and_withholds_their_fields() {
  let mut payload = Payload::default();
  payload
    .bits(8, 100)
    .bits(8, 0)
    .bits(8, 99)
    .unsigned(40)
    .unsigned(7)
    .unsigned(7)
    .unsigned(0)
    .flag(false);
  payload
    .flag(false)
    .unsigned(0)
    .unsigned(2)
    .unsigned(0)
    .flag(false)
    .unsigned(0)
    .unsigned(0)
    .flag(true)
    .flag(true);
  payload.flag(true).unsigned(20).unsigned(0).unsigned(0).unsigned(0);
  payload
    .flag(true)
    .flag(true)
    .bits(8, 100)
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(true)
    .bits(32, 0)
    .bits(32, 1);
  payload.flag(false).flag(false).flag(false).flag(false).flag(false);
  let set = unit(0, 7, &payload.trailed());
  let bytes = record(100, 0, 99, (&[&set], &[]), &[]);
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(
    codes(&mapped),
    [
      "h264_configuration.level",
      "h264.reference_indication",
      "h264.identifier",
      "h264.level",
      "h264.chroma_format",
      "h264.aspect_ratio",
      "h264.bit_depth",
      "h264.timing",
    ]
  );
  let video = &mapped.video;
  assert!(video.chroma_format.is_none() && video.visible_size.is_none() && video.bit_depth.is_none());
  assert!(video.pixel_aspect_ratio.is_none() && video.frame_rate.is_none());
  // A level that names no level of the profile, and a chroma format beyond 3, give no level and no visible size.
  assert!(video.level.is_none() && video.coded_size.is_some());
}

#[test]
fn a_ratio_not_in_its_lowest_terms_and_a_matrix_that_the_samples_rule_out_are_withheld() {
  // Main reads no chroma format or bit depth, so that its samples are 4:2:0 of 8 bits, beside which the identity matrix
  // cannot stand and YCgCo can.
  for (ratio, matrix, given, warned) in [
    ((4, 3), 1, (Rational::new(4, 3), true), &[][..]),
    (
      (8, 6),
      0,
      (None, false),
      &["h264.aspect_ratio", "h264.matrix_coefficients"][..],
    ),
    ((0, 2), 8, (None, true), &[][..]),
  ] {
    let set = field_sequence(Some(&|payload: &mut Payload| {
      payload.flag(true).bits(8, 255).bits(16, ratio.0).bits(16, ratio.1);
      payload.flag(false);
      payload.flag(true).bits(3, 5).flag(false).flag(true);
      payload.bits(8, 1).bits(8, 1).bits(8, matrix);
      // No chroma location, timing, HRD parameters, picture structures or restriction
      for _ in 0..6 {
        payload.flag(false);
      }
    }));
    let bytes = record(77, 0x40, 30, (&[&unit(3, 7, &set.trailed())], &[]), &[]);
    let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)));
    let color = mapped.video.color.as_ref().unwrap();
    assert!(color.primaries().is_some());
    assert_eq!(
      (mapped.video.pixel_aspect_ratio, color.matrix_coefficients().is_some()),
      given
    );
    assert_eq!(codes(&mapped), warned);
  }
}

#[test]
fn profiles_and_levels_are_named_by_their_constraint_flags() {
  assert_eq!(profile_name(66, 0x40), Some("Constrained Baseline"));
  assert_eq!(profile_name(100, 0x0c), Some("Constrained High"));
  assert_eq!(profile_name(110, 0x10), Some("High 10 Intra"));
  assert_eq!(profile_name(86, 0x10), Some("Scalable High Intra"));
  assert_eq!(profile_name(1, 0), None);
  assert_eq!(level_name(66, 0x10, 11), Some("1b"));
  assert_eq!(level_name(66, 0, 11), Some("1.1"));
  assert_eq!(level_name(100, 0, 9), Some("1b"));
  assert_eq!(level_name(77, 0, 9), None);
  assert_eq!(level_name(1, 0, 9), None);
  assert_eq!(level_name(1, 0, 40), Some("4"));
}

#[test]
fn the_codecs_parameter_takes_the_three_bytes_of_the_set() {
  let mut fields = super::super::sequence::Sequence::default();
  (
    fields.profile_indication,
    fields.constraint_set_flags,
    fields.reserved_zero_bits,
  ) = (Some(0x42), Some(0xe0), Some(0));
  fields.level_indication = Some(0x1e);
  assert_eq!(codec_string("avc1", &fields).as_deref(), Some("avc1.42E01E"));
  assert_eq!(codec_string("avc3", &fields).as_deref(), Some("avc3.42E01E"));
  assert_eq!(codec_string("hvc1", &fields), None);
  fields.level_indication = None;
  assert_eq!(codec_string("avc1", &fields), None);
}
