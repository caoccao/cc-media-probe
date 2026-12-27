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

//! The frame rate of a sequence parameter set, the durations and the flags that rule one out, and their warnings.

use super::super::normalized::set_fields;
use super::super::sequence::Sequence;
use super::support::{MAIN_TEN, Payload, Shape, bare_sequence, codes, fixed_rate, parsed, sequence_set};
use crate::details::h265::{H265HypotheticalReferenceDecoderValues, H265SubLayerValues};
use crate::model::Rational;

/// A sequence parameter set of `shape` whose VUI holds `field_seq_flag` and `frame_field_info_present_flag`, and what
/// `timing` writes from `vui_timing_info_present_flag` on.
fn timed(shape: Shape, (field, structures): (bool, bool), timing: impl FnOnce(&mut Payload)) -> Payload {
  sequence_set(shape, |payload| {
    payload
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(false)
      .flag(field)
      .flag(structures)
      .flag(false);
    timing(payload);
    payload.flag(false);
  })
}

#[test]
fn flags_that_contradict_the_picture_structures_give_no_rate_and_warn() {
  // The source scan flags, progressive the higher, and general_frame_only_constraint_flag
  for sources in 0..4_u64 {
    for only in [false, true] {
      for (field, structures) in [(false, false), (false, true), (true, false), (true, true)] {
        let shape = Shape {
          constraints: sources << 46 | u64::from(only) << 44,
          ..MAIN_TEN
        };
        let mapped = parsed(&timed(shape, (field, structures), |payload| fixed_rate(payload, 0)));
        let case = format!("{sources:02b} {only} {field} {structures}");
        // The review's case is both source flags beside frame_field_info_present_flag 0.
        let forbidden = (!structures && (field || sources == 3)) || (field && only);
        let warnings: &[&str] = if forbidden {
          &["h265.frame_field_information"]
        } else {
          &[]
        };
        assert_eq!(codes(&mapped), warnings, "{case}");
        let rate = Rational::new(60_000, 1001).filter(|_| !forbidden && !field && !structures);
        assert_eq!(mapped.video.frame_rate, rate, "{case}");
        // The size follows field_seq_flag alone.
        assert_eq!(mapped.video.coded_size.is_none(), field, "{case}");
      }
    }
  }
  // Without a VUI the second flag is inferred, so that nothing contradicts the source flags.
  let both = Shape {
    constraints: 0b11 << 46,
    ..MAIN_TEN
  };
  assert_eq!(codes(&parsed(&bare_sequence(both))), [""; 0]);
}

#[test]
fn every_duration_is_judged_whether_or_not_it_gives_a_rate() {
  let layer = |duration: Option<u32>| H265SubLayerValues {
    fixed_picture_rate_general_flag: Some(duration.is_some()),
    elemental_duration_in_ticks_minus_one: duration,
    ..H265SubLayerValues::default()
  };
  let set = |durations: &[Option<u32>], structures: bool| {
    let mut decoder = H265HypotheticalReferenceDecoderValues::default();
    for &duration in durations {
      decoder.sub_layers.push(layer(duration));
    }
    let set = Sequence {
      maximum_sub_layers_minus_one: u8::try_from(durations.len() - 1).ok(),
      field_sequence_flag: Some(false),
      frame_field_information_present_flag: Some(structures),
      number_of_units_in_tick: Some(1),
      time_scale: Some(50),
      hypothetical_reference_decoder: Some(decoder),
      ..Sequence::default()
    };
    let mut warnings = Vec::new();
    let fields = set_fields(&set, &mut |finding| warnings.push(finding.description().1));
    (fields.video.frame_rate, warnings)
  };
  let (none, warned) = (Vec::<&str>::new(), vec!["h265.timing"]);
  let fifty = Rational::new(50, 1);
  assert_eq!(set(&[Some(0)], false), (fifty, none.clone()));
  assert_eq!(set(&[Some(2047)], false), (Rational::new(50, 2048), none.clone()));
  assert_eq!(set(&[Some(2048)], false), (None, warned.clone()));
  // The review's cases: beside picture structures, which rule a rate out, and in a sub-layer below the highest, whose
  // own duration gives the rate all the same.
  assert_eq!(set(&[Some(2048)], true), (None, warned.clone()));
  assert_eq!(set(&[Some(2048), Some(0)], false), (fifty, warned.clone()));
  assert_eq!(set(&[Some(2048), None, Some(u32::MAX), None], true), (None, warned));
  assert_eq!(set(&[Some(1), None, Some(0)], false), (fifty, none));
}

#[test]
fn a_rate_is_fixed_only_by_the_reference_decoder_of_frames() {
  let set = |field: bool, structures: bool, timing: fn(&mut Payload)| {
    let mapped = parsed(&timed(MAIN_TEN, (field, structures), timing));
    let codes = codes(&mapped);
    (mapped.video, codes)
  };
  let (video, _) = set(false, false, |payload| fixed_rate(payload, 1));
  assert_eq!(video.frame_rate, Rational::new(30_000, 1001));
  // Each picture a field, whose size is not the frame's either, beside a flag that says that none is
  let (video, codes) = set(true, true, |payload| fixed_rate(payload, 0));
  assert_eq!(
    (video.frame_rate, video.coded_size, video.visible_size),
    (None, None, None)
  );
  assert_eq!(codes, ["h265.frame_field_information"]);
  // Picture timing messages may repeat a picture.
  assert_eq!(set(false, true, |payload| fixed_rate(payload, 0)).0.frame_rate, None);
  // A clock tick alone is no picture rate.
  let (video, codes) = set(false, false, |payload| {
    payload
      .flag(true)
      .bits(32, 1001)
      .bits(32, 60_000)
      .flag(false)
      .flag(false);
  });
  assert_eq!((video.frame_rate, codes.as_slice()), (None, &[][..]));
  let (video, codes) = set(false, false, |payload| {
    payload.flag(true).bits(32, 0).bits(32, 60_000).flag(false).flag(false);
  });
  assert_eq!((video.frame_rate, codes.as_slice()), (None, &["h265.timing"][..]));
  let (video, codes) = set(false, false, |payload| fixed_rate(payload, 2048));
  assert_eq!((video.frame_rate, codes.as_slice()), (None, &["h265.timing"][..]));
}
