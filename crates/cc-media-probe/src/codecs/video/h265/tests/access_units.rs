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

//! The order of the units ahead of the first picture, and their `TemporalId` (ITU-T H.265, sections 7.4.2.2 and
//! 7.4.2.4.4), each of which warns and leaves the header as it is.

use super::builders::{
  REFRESH, SAMPLE, delimiter, layered, picture, sample, segment, sequence, slice, stream, streamed, sub_layered, video,
  video_of,
};
use super::support::{codes, details, packet, unit};
use crate::codecs::Assembled;

/// The findings of a sample of `units`, whose header must be parsed with its primary set.
fn of_sample(units: &[Vec<u8>]) -> Vec<&'static str> {
  let (ending, mapped) = packet(SAMPLE, &sample(units));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  codes(&mapped)
}

/// The findings of a byte stream of `units`, likewise.
fn of_stream(units: &[Vec<u8>]) -> Vec<&'static str> {
  let (ending, mapped) = streamed(&stream(units));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  codes(&mapped)
}

/// `before`, one set of each kind, `between`, and the first slice.
fn around(before: &[Vec<u8>], between: &[Vec<u8>]) -> Vec<Vec<u8>> {
  [
    before.to_vec(),
    vec![video(), sequence(0, 1920), picture(0, 0)],
    between.to_vec(),
    vec![slice(0)],
  ]
  .concat()
}

#[test]
fn a_unit_out_of_its_order_warns() {
  const ORDER: [&str; 1] = ["h265.unit_order"];
  // A delimiter that is not the first unit of its access unit
  let late = around(&[], &[delimiter()]);
  assert_eq!((of_sample(&late), of_stream(&late)), (ORDER.to_vec(), ORDER.to_vec()));
  assert_eq!(of_sample(&around(&[delimiter()], &[delimiter()])), ORDER);
  // The units that follow a picture: the two ends, filler data, a suffix SEI NAL unit, and the reserved and unspecified
  // types beside them
  for kind in [36, 37, 38, 40, 45, 47, 56, 63] {
    let follower = unit(kind, &[0x80]);
    // The end of the bitstream takes the sets before it with it (`bitstreams`).
    if kind != 37 {
      let between = around(&[], std::slice::from_ref(&follower));
      assert_eq!(
        (of_sample(&between), of_stream(&between)),
        (ORDER.to_vec(), ORDER.to_vec()),
        "{kind}"
      );
    }
    // First in a sample, which starts an access unit, and in a byte stream, which may begin within one
    let first = around(std::slice::from_ref(&follower), &[]);
    assert_eq!(
      (of_sample(&first), of_stream(&first)),
      (ORDER.to_vec(), Vec::new()),
      "{kind}"
    );
    // After a picture that decoders remove, they are in their place, and another access unit follows.
    let after = around(&[unit(22, &[0x80]), follower, delimiter()], &[]);
    assert_eq!(
      (of_sample(&after), of_stream(&after)),
      (Vec::new(), Vec::new()),
      "{kind}"
    );
  }
  // The units that come ahead of a picture, in any order
  for kind in [32, 39, 41, 44, 48, 55] {
    let between = around(
      &[],
      &[if kind == 32 {
        video()
      } else {
        unit(kind, &[5, 1, 0xaa, 0x80])
      }],
    );
    assert_eq!(
      (of_sample(&between), of_stream(&between)),
      (Vec::new(), Vec::new()),
      "{kind}"
    );
  }
}

#[test]
fn only_the_end_of_the_bitstream_follows_the_end_of_a_sequence() {
  let picture = unit(22, &[0x80]);
  let [sequence_end, bitstream_end, filler] = [36, 37, 38].map(|kind| unit(kind, &[0x80]));
  for (units, misplaced) in [
    (vec![sequence_end.clone(), bitstream_end.clone()], false),
    (vec![filler.clone(), sequence_end.clone()], false),
    (vec![sequence_end.clone(), filler.clone()], true),
    (vec![sequence_end.clone(), sequence_end], true),
    (vec![bitstream_end.clone(), filler], true),
    (vec![bitstream_end.clone(), bitstream_end], true),
  ] {
    let expected: &[&str] = if misplaced { &["h265.unit_order"] } else { &[] };
    let before = [vec![picture.clone()], units.clone(), vec![delimiter()]].concat();
    assert_eq!(of_sample(&around(&before, &[])), expected, "{units:?}");
  }
}

#[test]
fn the_units_of_other_layers_have_no_order_but_that_a_picture_ends_what_is_ahead() {
  let delimiter_above = layered(35, 1, 0, &[0x50]);
  let message_above = layered(39, 1, 0, &[0x80]);
  assert_eq!(
    of_sample(&around(&[], &[message_above, delimiter_above])),
    Vec::<&str>::new()
  );
  // A coded slice of another layer ends the access unit ahead of a picture, so that a delimiter after it starts one.
  let slice_above = layered(REFRESH, 1, 0, &[0x80]);
  assert_eq!(of_sample(&around(&[], &[slice_above, delimiter()])), Vec::<&str>::new());
}

#[test]
fn a_temporal_identifier_that_a_type_forbids_warns() {
  const TEMPORAL: [&str; 1] = ["h265.temporal_identifier"];
  let sets = [video_of(6, false), sub_layered(false), picture(0, 0)];
  // The first slice: 0 of an IRAP picture, and not 0 of a TSA or an STSA picture; beside a sequence parameter set its
  // access unit's is 0, so that the sets stand in an access unit of their own here.
  let gap = unit(22, &[0x80]);
  for (kind, temporal, forbidden) in [
    (0, 0, false),
    (1, 1, false),
    (2, 0, true),
    (3, 1, false),
    (4, 0, true),
    (5, 2, false),
    (9, 0, false),
    (16, 0, false),
    (19, 1, true),
    (21, 1, true),
  ] {
    let expected: &[&str] = if forbidden { &TEMPORAL } else { &[] };
    let units = [sets.to_vec(), vec![gap.clone(), segment((kind, temporal), true, 0)]].concat();
    assert_eq!(
      (of_sample(&units), of_stream(&units)),
      (expected.to_vec(), expected.to_vec()),
      "{kind} {temporal}"
    );
  }
  // The sets, the ends, and a picture of a reserved type that is an IRAP picture's
  for unit in [
    layered(36, 0, 1, &[]),
    layered(37, 0, 1, &[]),
    layered(23, 0, 1, &[0x80]),
  ] {
    let units = [vec![gap.clone(), unit], sets.to_vec(), vec![slice(0)]].concat();
    assert_eq!(of_sample(&units), TEMPORAL);
  }
}

#[test]
fn a_temporal_identifier_that_the_access_unit_forbids_warns() {
  const TEMPORAL: [&str; 1] = ["h265.temporal_identifier"];
  let sets = [video_of(6, false), sub_layered(false), picture(0, 0)];
  let gap = unit(22, &[0x80]);
  let message = |temporal| layered(39, 0, temporal, &[5, 1, 0xaa, 0x80]);
  let mark = |temporal| layered(35, 0, temporal, &[0x50]);
  for (ahead, temporal, forbidden) in [
    // A sequence parameter set stands in an access unit of TemporalId 0 alone.
    (vec![sub_layered(false)], 1, true),
    (vec![sub_layered(false)], 0, false),
    // A delimiter has its access unit's, and any other unit one that is no less.
    (vec![mark(1)], 1, false),
    (vec![mark(1)], 2, true),
    (vec![mark(2)], 1, true),
    (vec![message(1)], 1, false),
    (vec![message(2)], 1, false),
    (vec![message(0)], 1, true),
    (vec![message(2), message(0), message(2)], 1, true),
    (vec![mark(1), message(1), picture(3, 0)], 1, true),
  ] {
    let expected: &[&str] = if forbidden { &TEMPORAL } else { &[] };
    let slice = segment((1, temporal), true, 0);
    let units = [sets.to_vec(), vec![gap.clone()], ahead.clone(), vec![slice]].concat();
    assert_eq!(
      (of_sample(&units), of_stream(&units)),
      (expected.to_vec(), expected.to_vec()),
      "{ahead:?} {temporal}"
    );
  }
}

const TEMPORAL: &str = "h265.temporal_identifier";
const ORDER: &str = "h265.unit_order";

/// A unit of a coded picture of `TemporalId` `temporal` and of a reserved type, which the walk passes over.
fn passed(temporal: u8) -> Vec<u8> {
  layered(10, 0, temporal, &[0x80])
}

#[test]
fn the_units_after_a_picture_passed_over_have_its_temporal_identifier() {
  let after = |kind, temporal| layered(kind, 0, temporal, &[0x80]);
  let above = layered(10, 1, 0, &[0x80]);
  for (units, expected) in [
    // The review's case: filler data has the picture's, whatever that is.
    (vec![passed(0), after(38, 1)], vec![TEMPORAL]),
    (vec![passed(0), after(38, 0)], vec![]),
    (vec![passed(1), after(38, 0)], vec![TEMPORAL]),
    (vec![passed(1), after(38, 1)], vec![]),
    // A suffix SEI NAL unit, and the reserved and unspecified types beside it, have one that is no less.
    (vec![passed(1), after(40, 0)], vec![TEMPORAL]),
    (vec![passed(1), after(45, 0)], vec![TEMPORAL]),
    (vec![passed(1), after(56, 0)], vec![TEMPORAL]),
    (vec![passed(1), after(40, 1), after(47, 2), after(63, 3)], vec![]),
    (vec![passed(0), after(40, 1)], vec![]),
    // The ends have 0 beside any picture, and what follows them is of the picture's access unit still.
    (vec![passed(1), after(36, 0), after(37, 0)], vec![]),
    (vec![passed(1), after(36, 0), after(38, 0)], vec![TEMPORAL, ORDER]),
    // After the end of the bitstream a unit is of the next access unit, here the delimiter's.
    (vec![passed(1), after(37, 0), after(38, 1)], vec![TEMPORAL, ORDER]),
    (vec![passed(1), after(37, 0), after(38, 0)], vec![ORDER]),
    (vec![passed(1), after(37, 0), after(40, 1)], vec![ORDER]),
    // The last picture counts, and a VCL NAL unit of another layer after one is no other picture.
    (vec![passed(1), passed(0), after(38, 0)], vec![]),
    (vec![passed(0), above.clone(), after(38, 1)], vec![TEMPORAL]),
    (vec![passed(0), after(36, 0), above.clone(), after(38, 0)], vec![ORDER]),
    // An access unit whose picture of the base layer is missing has one all the same, which its units agree on.
    (vec![delimiter(), above.clone(), after(38, 1)], vec![TEMPORAL]),
    (vec![delimiter(), above, after(38, 0)], vec![]),
  ] {
    let units = around(&[units, vec![delimiter()]].concat(), &[]);
    assert_eq!(
      (of_sample(&units), of_stream(&units)),
      (expected.clone(), expected),
      "{units:02x?}"
    );
  }
}

#[test]
fn the_units_ahead_of_a_picture_passed_over_allow_its_temporal_identifier() {
  let mark = |temporal| layered(35, 0, temporal, &[0x50]);
  for (units, forbidden) in [
    (vec![mark(1), passed(1)], false),
    (vec![mark(1), passed(0)], true),
    (vec![mark(0), passed(1)], true),
    (vec![sub_layered(false), passed(1)], true),
    (vec![sub_layered(false), passed(0)], false),
    // Nothing ahead of the second unit of a picture bounds it.
    (vec![mark(1), passed(1), passed(1)], false),
  ] {
    let expected: &[&str] = if forbidden { &[TEMPORAL] } else { &[] };
    let units = around(&[units, vec![delimiter()]].concat(), &[]);
    assert_eq!(
      (of_sample(&units), of_stream(&units)),
      (expected.to_vec(), expected.to_vec()),
      "{units:02x?}"
    );
  }
  // A slice that a byte stream passes over before its first sequence parameter set is a picture too.
  let filler = layered(38, 0, 1, &[0x80]);
  let units = around(&[slice(0), filler, delimiter()], &[]);
  assert_eq!(of_stream(&units), [TEMPORAL, "h265.slices_passed_over"]);
}

#[test]
fn a_unit_out_of_its_order_bounds_its_picture_all_the_same() {
  let sets = [video_of(6, false), sub_layered(false), picture(0, 0)];
  let gap = unit(22, &[0x80]);
  let early = |kind, temporal| layered(kind, 0, temporal, &[0x80]);
  let mark = |temporal| layered(35, 0, temporal, &[0x50]);
  for (ahead, temporal, forbidden) in [
    (vec![mark(0), early(38, 1)], 0, true),
    (vec![mark(0), early(38, 0)], 0, false),
    (vec![mark(1), early(38, 0)], 1, true),
    (vec![mark(1), early(40, 0)], 1, true),
    (vec![mark(0), early(40, 1)], 0, false),
    // The end of a sequence starts no access unit: the delimiter before it bounds the picture after it.
    (vec![mark(1), early(36, 0), picture(3, 0)], 0, true),
    (vec![mark(0), early(36, 0)], 0, false),
  ] {
    let expected: &[&str] = if forbidden { &[TEMPORAL, ORDER] } else { &[ORDER] };
    let units = [
      sets.to_vec(),
      vec![gap.clone()],
      ahead,
      vec![segment((1, temporal), true, 0)],
    ]
    .concat();
    assert_eq!(
      (of_sample(&units), of_stream(&units)),
      (expected.to_vec(), expected.to_vec()),
      "{units:02x?}"
    );
  }
  // First in a sample, it is of the access unit that the sample holds; a byte stream may begin after its picture.
  let units = around(&[early(38, 1)], &[]);
  assert_eq!((of_sample(&units), of_stream(&units)), (vec![TEMPORAL, ORDER], vec![]));
}

/// The findings of a sample and of a byte stream of `units`, which hold no slice that the walk could end at.
fn without_picture(units: &[Vec<u8>]) -> [Vec<&'static str>; 2] {
  let read = [packet(SAMPLE, &sample(units)), streamed(&stream(units))];
  read.map(|(ending, mapped)| {
    assert!(matches!(ending, Assembled::Ended { .. }), "{ending:?}");
    codes(&mapped)
  })
}

#[test]
fn units_that_allow_their_access_unit_no_temporal_identifier_warn_before_its_picture() {
  let mark = |temporal| layered(35, 0, temporal, &[0x50]);
  let message = |temporal| layered(39, 0, temporal, &[5, 1, 0xaa, 0x80]);
  let filler = |temporal| layered(38, 0, temporal, &[0x80]);
  for (units, expected) in [
    // The review's case: a delimiter states the access unit's, which is 0 beside a parameter set.
    (vec![mark(1), video()], vec![TEMPORAL]),
    (vec![mark(1), sub_layered(false)], vec![TEMPORAL]),
    (vec![mark(0), video(), sub_layered(false)], vec![]),
    (vec![mark(1), picture(0, 0)], vec![TEMPORAL]),
    (vec![mark(1), message(0)], vec![TEMPORAL]),
    (vec![mark(1), message(1), message(2)], vec![]),
    // Units that bound it from above alone leave it one.
    (vec![message(2), video(), message(0)], vec![]),
    (vec![mark(1), mark(2)], vec![TEMPORAL, ORDER]),
    (vec![mark(0), filler(1)], vec![TEMPORAL, ORDER]),
    // The next access unit starts anew.
    (vec![mark(1), passed(1), video()], vec![]),
  ] {
    // A set in an access unit of its own gives the header a field, without which it has no findings.
    let read = without_picture(&[vec![picture(0, 0), passed(0)], units.clone()].concat());
    assert_eq!(read, [expected.clone(), expected], "{units:02x?}");
  }
  // A byte stream that began after a picture shows it by the units that follow that one, before another access unit.
  for (units, expected) in [
    (vec![filler(1), filler(0)], vec![TEMPORAL]),
    (vec![filler(1), filler(1)], vec![]),
    (vec![layered(40, 0, 0, &[0x80]), filler(1)], vec![TEMPORAL]),
    (vec![filler(1), mark(0)], vec![]),
    (vec![filler(1), passed(0)], vec![]),
  ] {
    let units = [units, vec![passed(0), picture(0, 0)]].concat();
    assert_eq!(without_picture(&units)[1], expected, "{units:02x?}");
  }
}

#[test]
fn nothing_of_an_access_unit_follows_the_end_of_the_bitstream() {
  let end = unit(37, &[]);
  let above = |kind| layered(kind, 1, 0, &[0x80]);
  for (after, expected) in [
    // The review's case, a VCL NAL unit of another layer, and the units that follow a picture, which start nothing.
    (vec![above(REFRESH)], vec![ORDER]),
    (vec![above(1), above(40)], vec![ORDER]),
    (vec![above(36)], vec![ORDER]),
    (vec![above(37)], vec![ORDER]),
    (vec![above(38)], vec![ORDER]),
    (vec![above(40)], vec![ORDER]),
    (vec![above(47)], vec![ORDER]),
    (vec![above(63)], vec![ORDER]),
    // Another may be the first unit of another bitstream, whose access unit then starts with no delimiter.
    (vec![above(34)], vec![]),
    (vec![above(39), video()], vec![]),
    (vec![above(39), delimiter()], vec![ORDER]),
    (vec![delimiter()], vec![]),
  ] {
    let units = [vec![passed(0), end.clone()], after].concat();
    let whole = around(&units, &[]);
    assert_eq!(
      (of_sample(&whole), of_stream(&whole)),
      (expected.clone(), expected),
      "{units:02x?}"
    );
  }
  // The end of a sequence is the last of the base layer's units alone.
  let units = around(&[passed(0), unit(36, &[]), above(REFRESH), above(40), delimiter()], &[]);
  assert_eq!((of_sample(&units), of_stream(&units)), (vec![], vec![]));
}

#[test]
fn a_delimiter_after_a_unit_of_another_layer_is_not_the_first() {
  // A sample starts an access unit with its first unit, whatever its layer, and a byte stream may begin within one.
  let units = around(&[layered(39, 1, 0, &[5, 1, 0xaa, 0x80]), delimiter()], &[]);
  assert_eq!((of_sample(&units), of_stream(&units)), (vec![ORDER], vec![]));
  // One that follows a picture belongs to its access unit, before the delimiter's.
  let units = around(&[passed(0), layered(40, 1, 0, &[0x80]), delimiter()], &[]);
  assert_eq!((of_sample(&units), of_stream(&units)), (vec![], vec![]));
}
