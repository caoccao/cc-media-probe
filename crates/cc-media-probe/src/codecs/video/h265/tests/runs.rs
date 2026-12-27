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

//! The runs that a sequence parameter set's reader reads past, whose lengths place the fields after them: explicit
//! scaling lists and short-term reference picture sets, stated and predicted.

use super::support::{MAIN_TEN, Payload, coded, sequence_of, sequence_start};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};

/// A set whose short-term reference picture sets are `count`, written by `sets`, then no long-term picture, both flags
/// of the prediction set, no VUI and no extension.
fn with_sets(count: u32, sets: impl FnOnce(&mut Payload)) -> Vec<u8> {
  let mut payload = sequence_start(MAIN_TEN);
  payload.flag(false).flag(true).flag(true).flag(false).unsigned(count);
  sets(&mut payload);
  payload.flag(false).flag(true).flag(true).flag(false).flag(false);
  coded(&payload)
}

/// Asserts that the set of `bytes` is read whole, its last fields where they stand.
fn reads(bytes: &[u8]) {
  let (fields, result) = sequence_of(bytes, Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(fields.long_term_reference_pictures_present_flag, Some(false));
  assert_eq!(fields.temporal_motion_vector_prediction_enabled_flag, Some(true));
  assert_eq!(fields.strong_intra_smoothing_enabled_flag, Some(true));
  assert_eq!(fields.extension_present_flag, Some(false));
}

/// A stated set of the pictures before the picture at `before` and after it at `after`, each a distance less 1.
fn stated(payload: &mut Payload, before: &[u32], after: &[u32]) {
  payload
    .unsigned(u32::try_from(before.len()).unwrap())
    .unsigned(u32::try_from(after.len()).unwrap());
  for &distance in before.iter().chain(after) {
    payload.unsigned(distance).flag(true);
  }
}

#[test]
fn explicit_scaling_lists_take_an_entry_for_each_coefficient() {
  let mut payload = sequence_start(MAIN_TEN);
  payload.flag(true).flag(true);
  for size in 0..4_u32 {
    for matrix in 0..if size == 3 { 2 } else { 6 } {
      if matrix == 1 {
        payload.flag(false).unsigned(1);
        continue;
      }
      payload.flag(true);
      if size > 1 {
        payload.signed(-3);
      }
      for entry in 0..if size == 0 { 16 } else { 64 } {
        payload.signed(entry % 5 - 2);
      }
    }
  }
  payload
    .flag(true)
    .flag(true)
    .flag(false)
    .unsigned(0)
    .flag(false)
    .flag(true)
    .flag(true)
    .flag(false)
    .flag(false);
  let bytes = coded(&payload);
  reads(&bytes);
  assert_eq!(
    sequence_of(&bytes, Ending::Whole)
      .0
      .asymmetric_motion_partitions_enabled_flag,
    Some(true)
  );
}

#[test]
fn a_predicted_set_takes_a_flag_for_each_picture_of_the_one_before_it() {
  // Pictures at -1, -3 and 2, then a set 1 before it that keeps them all, at -2, -4, 1 and -1: a set predicted from
  // that one takes five flags, and one predicted from a set that leaves pictures out as many as it holds.
  let bytes = with_sets(4, |payload| {
    stated(payload, &[0, 1], &[1]);
    // inter_ref_pic_set_prediction_flag, delta_rps_sign, abs_delta_rps_minus1, then four used_by_curr_pic_flag
    payload.flag(true).flag(true).unsigned(0).bits(4, 0b1111);
    // One picture after it: -1, -3, 2, and 0, which is this picture itself and none of its references
    payload.flag(true).flag(false).unsigned(0).bits(5, 0b11111);
    // Four pictures: the first not used but kept, the second left out, the rest used
    payload.flag(true).flag(true).unsigned(3);
    payload.flag(false).flag(true).flag(false).flag(false).bits(3, 0b111);
  });
  reads(&bytes);
}

#[test]
fn a_stated_set_may_follow_a_predicted_one() {
  reads(&with_sets(3, |payload| {
    stated(payload, &[0; 8], &[0; 7]);
    payload.flag(true).flag(true).unsigned(20);
    // Every picture of fifteen left out, and this picture's own kept
    for _ in 0..15 {
      payload.flag(false).flag(false);
    }
    payload.flag(true);
    payload.flag(false);
    stated(payload, &[], &[4]);
  }));
}

#[test]
fn a_set_of_more_pictures_than_a_decoder_holds_is_malformed() {
  let bytes = with_sets(1, |payload| stated(payload, &[0; 17], &[]));
  assert_eq!(sequence_of(&bytes, Ending::Whole).1, Err(Halt::Malformed));
  let bytes = with_sets(2, |payload| {
    stated(payload, &[0; 16], &[]);
    // Each of sixteen pictures and the picture itself, one further back
    payload.flag(true).flag(true).unsigned(0).bits(17, 0x1_ffff);
  });
  assert_eq!(sequence_of(&bytes, Ending::Whole).1, Err(Halt::Malformed));
}
