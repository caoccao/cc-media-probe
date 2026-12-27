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

//! The timing of a sequence parameter set and the frame rate that it gives.

use super::super::normalized::set_fields;
use super::builders::{MAIN_TEN, Payload, Shape, read, sequence_set};
use crate::codecs::video::parameter_sets::rbsp::Halt;
use crate::model::Rational;

/// The set of `sublayers` + 1 sublayers whose timing `stated` writes after its clock of 60000/1001 ticks a second, and
/// whose pictures are fields where `fields` says so.
fn timed(sublayers: u64, fields: bool, stated: impl FnOnce(&mut Payload)) -> Payload {
  let shape = Shape { sublayers, ..MAIN_TEN };
  sequence_set(shape, |payload| {
    payload.flag(true).bits(32, 1001).bits(32, 60_000);
    stated(payload);
    payload.flag(fields).flag(false);
  })
}

/// The frame rate of a set that reads to its end.
fn rate(set: &Payload) -> Option<Rational> {
  let (fields, result) = read(set);
  assert_eq!(result, Ok(()));
  set_fields(&fields, &mut |_| {}).video.frame_rate
}

#[test]
fn a_rate_fixed_within_the_sequence_gives_the_frame_rate() {
  let half = Rational::new(30_000, 1001);
  let general = timed(0, false, |payload| {
    payload.bits(2, 0).flag(true).unsigned(1);
  });
  assert_eq!(rate(&general), half);
  let within = timed(0, false, |payload| {
    payload.bits(2, 0).flag(false).flag(true).unsigned(0);
  });
  assert_eq!(rate(&within), Rational::new(60_000, 1001));
  let open = timed(0, false, |payload| {
    payload.bits(2, 0).flag(false).flag(false);
  });
  assert_eq!(rate(&open), None);
  let fields = timed(0, true, |payload| {
    payload.bits(2, 0).flag(true).unsigned(1);
  });
  assert_eq!(rate(&fields), None);
}

#[test]
fn the_highest_sublayer_gives_the_rate() {
  let alone = timed(2, false, |payload| {
    payload.bits(2, 0).flag(false).flag(true).unsigned(1);
  });
  let every = timed(2, false, |payload| {
    payload.bits(2, 0).flag(true);
    payload
      .flag(true)
      .unsigned(7)
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(true)
      .unsigned(1);
  });
  for set in [alone, every] {
    assert_eq!(rate(&set), Rational::new(30_000, 1001));
    assert_eq!(read(&set).0.elemental_duration_in_ticks_minus_one, Some(1));
  }
}

/// The common fields of the buffers, in `lists` lists of `count` + 1 buffers, for decoding units where `units`.
fn common(payload: &mut Payload, lists: u64, units: bool, count: u32) {
  payload.bits(2, lists).flag(false).flag(units);
  if units {
    payload.bits(8, 98);
  }
  payload.bits(8, 0x11);
  if units {
    payload.bits(4, 1);
  }
  payload.unsigned(count);
}

/// `buffers` buffers of a sublayer.
fn buffers(payload: &mut Payload, buffers: u32, units: bool) {
  for _ in 0..buffers {
    for _ in 0..if units { 4 } else { 2 } {
      payload.unsigned(9_999);
    }
    payload.flag(true);
  }
}

#[test]
fn passes_the_buffers_which_leave_no_frame_rate() {
  for (lists, count) in [(0b10, 1), (0b01, 1), (0b11, 2)] {
    for units in [false, true] {
      let set = timed(0, false, |payload| {
        common(payload, lists, units, 1);
        payload.flag(true).unsigned(1);
        buffers(payload, 2 * count, units);
      });
      let (fields, result) = read(&set);
      assert_eq!(result, Ok(()), "{lists} {units}");
      assert_eq!(fields.elemental_duration_in_ticks_minus_one, Some(1));
      assert_eq!(set_fields(&fields, &mut |_| {}).video.frame_rate, None);
    }
  }
}

#[test]
fn a_single_buffer_of_a_sublayer_without_a_fixed_rate_states_its_delay() {
  let set = timed(1, false, |payload| {
    common(payload, 0b10, false, 0);
    // Both sublayers, each with its low_delay_hrd_flag and its buffer
    payload.flag(true);
    for _ in 0..2 {
      payload.flag(false).flag(false).flag(true);
      buffers(payload, 1, false);
    }
  });
  let (fields, result) = read(&set);
  assert_eq!(result, Ok(()));
  assert_eq!(fields.fixed_picture_rate_within_sequence_flag, Some(false));
  assert_eq!(fields.elemental_duration_in_ticks_minus_one, None);
}

#[test]
fn a_sublayer_has_at_most_thirty_two_buffers() {
  let of = |count| {
    timed(0, false, |payload| {
      common(payload, 0b10, false, count);
      payload.flag(true).unsigned(0);
      buffers(payload, count + 1, false);
    })
  };
  assert_eq!(read(&of(31)).1, Ok(()));
  assert_eq!(read(&of(32)).1, Err(Halt::Malformed));
}
