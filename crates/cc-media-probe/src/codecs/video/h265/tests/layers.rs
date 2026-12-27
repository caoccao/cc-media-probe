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

//! The units of other layers than the base layer beside its own (ITU-T H.265, sections 7.4.2.2, 7.4.2.4.4, F.7.4.2.2 and
//! F.7.4.2.4.4): decoders remove them, and the rules of the access unit hold for them all the same.

use super::builders::{SAMPLE, delimiter, layered, picture, sample, sequence, slice, stream, streamed, video};
use super::support::{codes, packet};
use crate::codecs::Assembled;

const TEMPORAL: &str = "h265.temporal_identifier";
const ORDER: &str = "h265.unit_order";

/// A unit of `kind` in layer 1.
fn above(kind: u8, temporal: u8) -> Vec<u8> {
  layered(kind, 1, temporal, &[0x80])
}

/// A unit of a coded picture of the base layer and of a reserved type, which the walk passes over.
fn passed(temporal: u8) -> Vec<u8> {
  layered(10, 0, temporal, &[0x80])
}

/// An access unit delimiter of the base layer.
fn mark(temporal: u8) -> Vec<u8> {
  layered(35, 0, temporal, &[0x50])
}

/// The findings of a sample and of a byte stream of `units`, then an access unit of one set of each kind and a slice.
fn of(units: &[Vec<u8>]) -> [Vec<&'static str>; 2] {
  let last = vec![delimiter(), video(), sequence(0, 1920), picture(0, 0), slice(0)];
  let units = [units.to_vec(), last].concat();
  let read = [packet(SAMPLE, &sample(&units)), streamed(&stream(&units))];
  read.map(|(ending, mapped)| {
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert!(mapped.video.coded_size.is_some());
    codes(&mapped)
  })
}

/// No finding, of a sample or of a byte stream.
fn none() -> [Vec<&'static str>; 2] {
  [Vec::new(), Vec::new()]
}

#[test]
fn a_unit_of_any_layer_that_follows_a_picture_does_not_precede_it() {
  // The review's cases, filler data and a suffix SEI NAL unit, and every other type of the rule, the ends among them:
  // that of the bitstream is the last unit of its access unit whatever its layer, and that of a sequence the last of
  // its layer, a picture of which lies in the access unit (sections 7.4.2.4.4, F.7.4.2.2 and F.7.4.2.4.4).
  for kind in [36, 37, 38, 40, 45, 47, 56, 63] {
    let units = [mark(0), above(kind, 0), passed(0)];
    assert_eq!(of(&units), [vec![ORDER], vec![ORDER]], "{kind}");
    // First in a sample, and in a byte stream, which may begin after the picture.
    assert_eq!(of(&[above(kind, 0), passed(0)]), [vec![ORDER], vec![]], "{kind}");
    // In their place, after a picture of either layer
    assert_eq!(of(&[mark(0), passed(0), above(kind, 0)]), none(), "{kind}");
    assert_eq!(of(&[mark(0), above(1, 0), above(kind, 0)]), none(), "{kind}");
  }
  // The units that come ahead of a picture have no order among them but the base layer's delimiter.
  for kind in [32, 33, 34, 35, 39, 41, 48] {
    assert_eq!(of(&[mark(0), above(kind, 0), passed(0)]), none(), "{kind}");
  }
  // The end of the bitstream of another layer, which the specification gives none, ends no bitstream.
  let units = [vec![video(), sequence(3, 640)], vec![above(37, 0), passed(0)]].concat();
  assert_eq!(of(&units), [vec![ORDER], vec![ORDER]]);
}

#[test]
fn a_picture_of_another_layer_has_the_temporal_identifier_of_its_access_unit() {
  let end = layered(36, 0, 0, &[]);
  for (units, forbidden) in [
    // The review's case, beside a picture of the base layer
    (vec![passed(0), above(1, 1)], true),
    (vec![passed(0), above(1, 0)], false),
    (vec![passed(1), above(1, 1)], false),
    (vec![passed(1), above(1, 0)], true),
    (vec![passed(0), above(1, 0), above(1, 1)], true),
    (vec![passed(0), layered(1, 7, 2, &[0x80])], true),
    // The end of the base layer's sequence, and units of the layer, come between them in the access unit.
    (vec![passed(0), end, above(1, 1)], true),
    (vec![passed(0), above(39, 1), above(1, 1)], true),
    // After units that come ahead of a picture, whose access unit is another
    (vec![passed(0), mark(1), above(1, 1)], false),
    (vec![passed(0), mark(0), above(1, 1)], true),
    // Without a picture of the base layer, two of another may be of two access units.
    (vec![mark(0), above(1, 0), above(1, 1)], false),
    (vec![mark(0), above(1, 0), above(38, 1)], true),
    // A picture of the base layer after one of another starts an access unit of its own.
    (vec![passed(0), above(1, 0), passed(1), above(1, 1)], false),
    // Everything after a nuh_layer_id of 63 is ignored.
    (vec![passed(1), vec![1 << 1 | 1, 0xf9, 0x80]], false),
  ] {
    let expected = if forbidden { vec![TEMPORAL] } else { vec![] };
    assert_eq!(of(&units), [expected.clone(), expected], "{units:02x?}");
  }
}

#[test]
fn the_other_units_of_another_layer_bound_the_temporal_identifier_too() {
  for (units, expected) in [
    // Filler data and a delimiter have the access unit's, a parameter set stands in one of 0, others have no less.
    (vec![passed(0), above(38, 1)], vec![TEMPORAL]),
    (vec![passed(1), above(40, 0)], vec![TEMPORAL]),
    (vec![passed(1), above(40, 1), above(40, 2)], vec![]),
    (vec![mark(1), above(35, 0), passed(1)], vec![TEMPORAL]),
    (vec![mark(1), above(33, 0), passed(1)], vec![TEMPORAL]),
    (vec![mark(1), above(34, 0), passed(1)], vec![TEMPORAL]),
    (vec![mark(1), above(34, 1), above(39, 2), passed(1)], vec![]),
    // One that may start the next access unit is not held to the picture before it.
    (vec![passed(1), above(34, 0)], vec![]),
    (vec![passed(1), above(33, 0)], vec![]),
  ] {
    assert_eq!(of(&units), [expected.clone(), expected], "{units:02x?}");
  }
}

#[test]
fn a_type_forbids_a_temporal_identifier_in_every_layer() {
  let pictures = |kind, temporal| [passed(temporal), above(kind, temporal)];
  for (units, forbidden) in [
    (pictures(16, 1), true),
    (pictures(21, 1), true),
    (pictures(21, 0), false),
    (pictures(2, 0), true),
    (pictures(3, 1), false),
    // An STSA picture of the base layer alone has none of 0.
    (pictures(4, 0), false),
    (pictures(5, 0), false),
    ([above(32, 1), passed(0)], true),
    ([above(33, 1), passed(0)], true),
    ([passed(0), above(36, 1)], true),
    ([passed(0), above(37, 1)], true),
    // An IRAP and a TSA picture of layer 63, whose TemporalId means nothing
    ([passed(1), vec![21 << 1 | 1, 0xfa, 0x80]], false),
    ([passed(0), vec![2 << 1 | 1, 0xf9, 0x80]], false),
  ] {
    let expected = if forbidden { vec![TEMPORAL] } else { vec![] };
    assert_eq!(of(&units), [expected.clone(), expected], "{units:02x?}");
  }
}
